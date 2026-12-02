//! A small Ledger API client, behind the `client` feature: enough to submit
//! [`Submission`]s, read active contracts, upload DARs and allocate parties.
//!
//! It is a thin layer over the `ledger-api` crate's tonic clients. For
//! anything it doesn't cover, use those with [`LedgerClient::channel`] and
//! [`LedgerClient::request`], which adds the access token.

use crate::{ResultError, Submission, Update};
use daml_type_rep::lapi_access::LapiAccess;
use ledger_api::v2::admin::package_management_service_client::PackageManagementServiceClient;
use ledger_api::v2::admin::party_management_service_client::PartyManagementServiceClient;
use ledger_api::v2::admin::{AllocatePartyRequest, UploadDarFileRequest};
use ledger_api::v2::command_service_client::CommandServiceClient;
use ledger_api::v2::get_active_contracts_response::ContractEntry;
use ledger_api::v2::state_service_client::StateServiceClient;
use ledger_api::v2::{
    CreatedEvent, CumulativeFilter, EventFormat, Filters, GetActiveContractsRequest,
    GetLedgerEndRequest, Transaction,
};
use std::collections::HashMap;
use std::fmt;
use tonic::metadata::MetadataValue;
use tonic::transport::{Channel, ClientTlsConfig, Endpoint};

/// A connection to a participant's gRPC Ledger API, with an optional access
/// token sent as `Authorization: Bearer <token>` on every call.
#[derive(Clone)]
pub struct LedgerClient {
    channel: Channel,
    token: Option<String>,
}

impl fmt::Debug for LedgerClient {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("LedgerClient")
            .field("token", &self.token.as_ref().map(|_| "<redacted>"))
            .finish_non_exhaustive()
    }
}

/// Why a [`LedgerClient`] call failed.
#[derive(Debug)]
pub enum ClientError {
    /// The URL is invalid or the connection failed.
    Transport(tonic::transport::Error),
    /// The ledger rejected the call.
    Status(tonic::Status),
    /// The access token can't be sent as an HTTP header value.
    InvalidToken,
    /// The ledger's response lacks a field it should have.
    MissingField(&'static str),
    /// The transaction came back, but the update's result couldn't be read.
    Result(ResultError),
}

impl fmt::Display for ClientError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ClientError::Transport(e) => write!(f, "connection failed: {e}"),
            ClientError::Status(s) => write!(f, "the ledger refused the call: {s}"),
            ClientError::InvalidToken => f.write_str("the access token isn't a valid header value"),
            ClientError::MissingField(field) => {
                write!(f, "the ledger's response has no {field}")
            }
            ClientError::Result(e) => write!(f, "{e}"),
        }
    }
}

impl std::error::Error for ClientError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            ClientError::Transport(e) => Some(e),
            ClientError::Status(s) => Some(s),
            ClientError::Result(e) => Some(e),
            _ => None,
        }
    }
}

impl From<tonic::transport::Error> for ClientError {
    fn from(e: tonic::transport::Error) -> Self {
        ClientError::Transport(e)
    }
}
impl From<tonic::Status> for ClientError {
    fn from(s: tonic::Status) -> Self {
        ClientError::Status(s)
    }
}
impl From<ResultError> for ClientError {
    fn from(e: ResultError) -> Self {
        ClientError::Result(e)
    }
}

impl LedgerClient {
    /// Connects to `url`, such as `http://localhost:6865`. An `https` URL
    /// uses TLS with the system's root certificates.
    pub async fn connect(url: impl Into<String>) -> Result<Self, ClientError> {
        let url = url.into();
        let mut endpoint = Endpoint::from_shared(url.clone())?;
        if url.starts_with("https://") {
            endpoint = endpoint.tls_config(ClientTlsConfig::new().with_native_roots())?;
        }
        Ok(LedgerClient::from_channel(endpoint.connect().await?))
    }

    /// Wraps a channel you configured yourself.
    pub fn from_channel(channel: Channel) -> Self {
        LedgerClient {
            channel,
            token: None,
        }
    }

    /// Sends this access token (a JWT, without `Bearer `) with every call.
    pub fn with_token(mut self, token: impl Into<String>) -> Self {
        self.token = Some(token.into());
        self
    }

    pub fn channel(&self) -> Channel {
        self.channel.clone()
    }

    /// Wraps a message in a request carrying the access token.
    pub fn request<T>(&self, message: T) -> Result<tonic::Request<T>, ClientError> {
        let mut request = tonic::Request::new(message);
        if let Some(token) = &self.token {
            let value: MetadataValue<_> = format!("Bearer {token}")
                .parse()
                .map_err(|_| ClientError::InvalidToken)?;
            request.metadata_mut().insert("authorization", value);
        }
        Ok(request)
    }

    /// Submits the commands and waits for their transaction, in the format
    /// [`Submission::transaction_format`] describes, so every
    /// [`Pending`](crate::Pending) of the submission can read its result.
    pub async fn submit(&self, submission: &Submission) -> Result<Transaction, ClientError> {
        let response = CommandServiceClient::new(self.channel())
            .submit_and_wait_for_transaction(self.request(submission.request())?)
            .await?
            .into_inner();
        response
            .transaction
            .ok_or(ClientError::MissingField("transaction"))
    }

    /// Submits one update with the submission's parties and options, and
    /// returns its result with the transaction.
    pub async fn submit_update<R: LapiAccess>(
        &self,
        mut submission: Submission,
        update: Update<R>,
    ) -> Result<(R, Transaction), ClientError> {
        let pending = submission.add(update);
        let tx = self.submit(&submission).await?;
        Ok((pending.result(&tx)?, tx))
    }

    /// The contracts `party` sees through `filters`, active at the ledger end.
    pub async fn active_contracts(
        &self,
        party: &str,
        filters: Vec<CumulativeFilter>,
    ) -> Result<Vec<CreatedEvent>, ClientError> {
        let mut state = StateServiceClient::new(self.channel());
        let offset = state
            .get_ledger_end(self.request(GetLedgerEndRequest::default())?)
            .await?
            .into_inner()
            .offset;
        let request = GetActiveContractsRequest {
            active_at_offset: offset,
            event_format: Some(EventFormat {
                filters_by_party: HashMap::from([(
                    party.to_string(),
                    Filters {
                        cumulative: filters,
                    },
                )]),
                filters_for_any_party: None,
                verbose: true,
            }),
            ..Default::default()
        };
        let mut stream = state
            .get_active_contracts(self.request(request)?)
            .await?
            .into_inner();
        let mut events = Vec::new();
        while let Some(response) = stream.message().await? {
            if let Some(ContractEntry::ActiveContract(active)) = response.contract_entry {
                events.extend(active.created_event);
            }
        }
        Ok(events)
    }

    /// Uploads and vets a DAR. Uploading the same DAR again is a no-op.
    pub async fn upload_dar(&self, dar: Vec<u8>) -> Result<(), ClientError> {
        PackageManagementServiceClient::new(self.channel())
            .upload_dar_file(self.request(UploadDarFileRequest {
                dar_file: dar,
                submission_id: uuid::Uuid::new_v4().to_string(),
                ..Default::default()
            })?)
            .await?;
        Ok(())
    }

    /// Allocates a party with this hint and returns its full party ID.
    pub async fn allocate_party(&self, hint: &str) -> Result<String, ClientError> {
        let response = PartyManagementServiceClient::new(self.channel())
            .allocate_party(self.request(AllocatePartyRequest {
                party_id_hint: hint.to_string(),
                ..Default::default()
            })?)
            .await?
            .into_inner();
        response
            .party_details
            .map(|d| d.party)
            .ok_or(ClientError::MissingField("party_details"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn the_token_goes_in_the_authorization_header() {
        let channel = Endpoint::from_static("http://localhost:1").connect_lazy();
        let client = LedgerClient::from_channel(channel.clone()).with_token("abc.def");
        let request = client.request(()).unwrap();
        assert_eq!(
            request.metadata().get("authorization").unwrap(),
            "Bearer abc.def"
        );
        let anonymous = LedgerClient::from_channel(channel);
        assert!(anonymous.request(()).unwrap().metadata().is_empty());
        let bad = anonymous.with_token("line\nbreak");
        assert!(matches!(bad.request(()), Err(ClientError::InvalidToken)));
        assert!(!format!("{bad:?}").contains("line"));
    }
}
