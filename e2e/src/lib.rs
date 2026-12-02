//! End-to-end test support for the code generated from `_daml/daml-e2e`.
//!
//! [`generated`] is `generated/e2e_structs.rs`, [`setup`] finds the DAR and
//! checks the generated code against it, and [`Ledger`] is a small Ledger API
//! client: just enough to upload a DAR, allocate parties, submit commands and
//! read active contracts. The test itself is in `tests/sandbox.rs`, and
//! `just e2e` runs it against a `dpm sandbox` it starts and stops.

use anyhow::{Context, Result, bail};
use ledger_api::v2::admin::package_management_service_client::PackageManagementServiceClient;
use ledger_api::v2::admin::party_management_service_client::PartyManagementServiceClient;
use ledger_api::v2::admin::{AllocatePartyRequest, UploadDarFileRequest};
use ledger_api::v2::command_service_client::CommandServiceClient;
use ledger_api::v2::get_active_contracts_response::ContractEntry;
use ledger_api::v2::state_service_client::StateServiceClient;
use ledger_api::v2::{
    Command, Commands, CreatedEvent, CumulativeFilter, EventFormat, Filters,
    GetActiveContractsRequest, GetLedgerEndRequest, SubmitAndWaitForTransactionRequest,
    Transaction, TransactionFormat, TransactionShape,
};
use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use tonic::transport::{Channel, Endpoint};

pub mod setup;

#[allow(clippy::all)]
pub mod generated {
    include!("../../generated/e2e_structs.rs");
}

/// A connection to a ledger's gRPC Ledger API, without authentication (as
/// `dpm sandbox` runs).
#[derive(Clone)]
pub struct Ledger {
    channel: Channel,
}

/// A suffix that keeps party hints and command IDs unique across test runs
/// against the same ledger.
pub fn unique(prefix: &str) -> String {
    static COUNTER: AtomicU64 = AtomicU64::new(0);
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or_default();
    format!(
        "{prefix}-{nanos}-{}",
        COUNTER.fetch_add(1, Ordering::Relaxed)
    )
}

impl Ledger {
    /// Connects to `url` (such as `http://localhost:6865`), retrying for up
    /// to `timeout` while the ledger starts.
    pub async fn connect(url: &str, timeout: Duration) -> Result<Self> {
        let endpoint = Endpoint::from_shared(url.to_string())?;
        let deadline = tokio::time::Instant::now() + timeout;
        loop {
            match endpoint.connect().await {
                Ok(channel) => return Ok(Ledger { channel }),
                Err(e) if tokio::time::Instant::now() < deadline => {
                    eprintln!("waiting for the ledger at {url}: {e}");
                    tokio::time::sleep(Duration::from_secs(2)).await;
                }
                Err(e) => return Err(e).context(format!("connecting to {url}")),
            }
        }
    }

    /// Uploads and vets a DAR. Uploading the same DAR again is a no-op.
    pub async fn upload_dar(&self, path: &str) -> Result<()> {
        let dar_file = std::fs::read(path).with_context(|| format!("reading {path}"))?;
        PackageManagementServiceClient::new(self.channel.clone())
            .upload_dar_file(UploadDarFileRequest {
                dar_file,
                submission_id: unique("upload"),
                ..Default::default()
            })
            .await
            .with_context(|| format!("uploading {path}"))?;
        Ok(())
    }

    /// Allocates a new party and returns its full party ID.
    pub async fn allocate_party(&self, hint: &str) -> Result<String> {
        let response = PartyManagementServiceClient::new(self.channel.clone())
            .allocate_party(AllocatePartyRequest {
                party_id_hint: unique(hint),
                ..Default::default()
            })
            .await
            .context("allocating a party")?
            .into_inner();
        match response.party_details {
            Some(details) => Ok(details.party),
            None => bail!("the ledger allocated a party but returned no details"),
        }
    }

    /// Submits `commands` as `act_as` and waits for the transaction. The
    /// returned transaction has the ledger-effects shape (created, exercised
    /// and archived events), with the events `act_as` sees through `filters`.
    pub async fn submit(
        &self,
        act_as: &str,
        commands: Vec<Command>,
        filters: Vec<CumulativeFilter>,
    ) -> Result<Transaction> {
        let request = SubmitAndWaitForTransactionRequest {
            commands: Some(Commands {
                user_id: "daml-rust-codegen-e2e".to_string(),
                command_id: unique("command"),
                act_as: vec![act_as.to_string()],
                commands,
                ..Default::default()
            }),
            transaction_format: Some(TransactionFormat {
                event_format: Some(event_format(act_as, filters)),
                transaction_shape: TransactionShape::LedgerEffects as i32,
            }),
        };
        let response = CommandServiceClient::new(self.channel.clone())
            .submit_and_wait_for_transaction(request)
            .await
            .context("submitting commands")?
            .into_inner();
        response
            .transaction
            .context("the ledger returned no transaction")
    }

    /// The contracts `party` sees through `filters`, active at the ledger end.
    pub async fn active_contracts(
        &self,
        party: &str,
        filters: Vec<CumulativeFilter>,
    ) -> Result<Vec<CreatedEvent>> {
        let mut state = StateServiceClient::new(self.channel.clone());
        let offset = state
            .get_ledger_end(GetLedgerEndRequest::default())
            .await
            .context("reading the ledger end")?
            .into_inner()
            .offset;
        let mut stream = state
            .get_active_contracts(GetActiveContractsRequest {
                active_at_offset: offset,
                event_format: Some(event_format(party, filters)),
                ..Default::default()
            })
            .await
            .context("reading active contracts")?
            .into_inner();
        let mut events = Vec::new();
        while let Some(response) = stream.message().await? {
            if let Some(ContractEntry::ActiveContract(active)) = response.contract_entry {
                events.extend(active.created_event);
            }
        }
        Ok(events)
    }
}

fn event_format(party: &str, filters: Vec<CumulativeFilter>) -> EventFormat {
    EventFormat {
        filters_by_party: HashMap::from([(
            party.to_string(),
            Filters {
                cumulative: filters,
            },
        )]),
        filters_for_any_party: None,
        verbose: true,
    }
}
