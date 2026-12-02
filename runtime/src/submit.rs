//! Submitting commands and reading their results.
//!
//! An [`Update<R>`] is a command together with what it expects to find in the
//! transaction that answers it, so its result decodes as `R` without
//! searching the events by hand. A [`Submission`] collects updates into
//! `Commands` and remembers where each one's result will be.

use crate::{DecodeError, TypeId};
use daml_type_rep::lapi_access::LapiAccess;
use ledger_api::v2::command::Command as Cmd;
use ledger_api::v2::commands::DeduplicationPeriod;
use ledger_api::v2::cumulative_filter::IdentifierFilter;
use ledger_api::v2::event::Event as Ev;
use ledger_api::v2::value::Sum;
use ledger_api::v2::{
    Command, Commands, CreatedEvent, CumulativeFilter, DisclosedContract, EventFormat,
    ExercisedEvent, Filters, Identifier, SubmitAndWaitForTransactionRequest, Transaction,
    TransactionFormat, TransactionShape, Value, WildcardFilter,
};
use std::collections::HashMap;
use std::fmt;
use std::marker::PhantomData;

/// What a command leaves at the root of its transaction.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Expect {
    /// A created event of this template.
    Create { type_id: TypeId },
    /// An exercised event of this choice on this contract.
    Exercise {
        contract_id: String,
        choice: &'static str,
    },
    /// A created event of this template, then an exercised event of this
    /// choice on the contract it created.
    CreateAndExercise {
        type_id: TypeId,
        choice: &'static str,
    },
}

impl fmt::Display for Expect {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Expect::Create { type_id } => write!(
                f,
                "a created {}:{}",
                type_id.module_name, type_id.entity_name
            ),
            Expect::Exercise {
                contract_id,
                choice,
            } => write!(f, "an exercise of {choice} on {contract_id}"),
            Expect::CreateAndExercise { type_id, choice } => write!(
                f,
                "a created {}:{} and an exercise of {choice} on it",
                type_id.module_name, type_id.entity_name
            ),
        }
    }
}

/// The number of root events a command leaves in a ledger-effects
/// transaction: a create-and-exercise leaves a create and an exercise.
fn root_count(command: &Command) -> usize {
    match &command.command {
        Some(Cmd::CreateAndExercise(_)) => 2,
        _ => 1,
    }
}

/// A command whose result decodes as `R`: the new contract's ID for a create,
/// the choice's result for an exercise or a create-and-exercise.
///
/// Built by [`Template::create`](crate::Template::create),
/// [`Template::create_and_exercise`](crate::Template::create_and_exercise)
/// and [`ContractId::exercise`](crate::ContractId::exercise). Submit it alone
/// and read the result with [`Update::result`], or add several to a
/// [`Submission`] and read each through the [`Pending`] it returns.
pub struct Update<R> {
    command: Command,
    expect: Expect,
    _result: PhantomData<fn() -> R>,
}

impl<R> Update<R> {
    pub(crate) fn new(command: Cmd, expect: Expect) -> Self {
        Update {
            command: Command {
                command: Some(command),
            },
            expect,
            _result: PhantomData,
        }
    }

    pub fn command(&self) -> &Command {
        &self.command
    }

    pub fn into_command(self) -> Command {
        self.command
    }

    /// Decodes the result from a transaction that holds this update's command
    /// alone, in the ledger-effects shape, with every root event visible (as
    /// [`Submission::transaction_format`] asks for).
    pub fn result(&self, tx: &Transaction) -> Result<R, ResultError>
    where
        R: LapiAccess,
    {
        decode(&self.expect, tx, 0)
    }
}

impl<R> From<Update<R>> for Command {
    fn from(update: Update<R>) -> Command {
        update.command
    }
}

// Manual impls: derives would require R to implement the traits too.
impl<R> Clone for Update<R> {
    fn clone(&self) -> Self {
        Update {
            command: self.command.clone(),
            expect: self.expect.clone(),
            _result: PhantomData,
        }
    }
}
impl<R> fmt::Debug for Update<R> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Update")
            .field("command", &self.command)
            .field("expect", &self.expect)
            .finish()
    }
}

/// An update added to a [`Submission`]: where its result will be in the
/// transaction.
pub struct Pending<R> {
    expect: Expect,
    root: usize,
    _result: PhantomData<fn() -> R>,
}

impl<R: LapiAccess> Pending<R> {
    /// Decodes this update's result from the submission's transaction.
    pub fn result(&self, tx: &Transaction) -> Result<R, ResultError> {
        decode(&self.expect, tx, self.root)
    }
}

impl<R> fmt::Debug for Pending<R> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Pending")
            .field("expect", &self.expect)
            .field("root", &self.root)
            .finish()
    }
}

/// Why an update's result could not be read from a transaction.
#[derive(Debug, Clone, PartialEq)]
pub enum ResultError {
    /// The transaction has fewer root events than the submission's commands
    /// leave. Either it isn't this submission's transaction, or its filter
    /// hid some root events: use [`Submission::transaction_format`].
    MissingRoot { position: usize, roots: usize },
    /// The root event at this position isn't the one the command leaves.
    UnexpectedRoot {
        position: usize,
        expected: String,
        found: String,
    },
    /// The exercised event has no result. The ledger only sends results in
    /// the ledger-effects transaction shape.
    NoExerciseResult { choice: String },
    /// The result doesn't decode as the choice's result type.
    Undecodable { expected: String, value: Box<Value> },
}

impl fmt::Display for ResultError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ResultError::MissingRoot { position, roots } => write!(
                f,
                "the transaction has {roots} root events, so none at position {position}; \
                 was it filtered by template, or is it another submission's?"
            ),
            ResultError::UnexpectedRoot {
                position,
                expected,
                found,
            } => write!(
                f,
                "expected {expected} at root position {position}, found {found}"
            ),
            ResultError::NoExerciseResult { choice } => write!(
                f,
                "the exercise of {choice} has no result; ask for the ledger-effects shape"
            ),
            ResultError::Undecodable { expected, value } => write!(
                f,
                "the result of {expected} doesn't decode as its result type: {value:?}"
            ),
        }
    }
}

impl std::error::Error for ResultError {}

fn node_id(event: &Ev) -> i32 {
    match event {
        Ev::Created(e) => e.node_id,
        Ev::Archived(e) => e.node_id,
        Ev::Exercised(e) => e.node_id,
    }
}

/// The root events of a transaction: those no exercise in it contains. In
/// the ledger-effects shape, each command leaves one root event, or two for a
/// create-and-exercise, in command order.
pub fn root_events(tx: &Transaction) -> Vec<&Ev> {
    let mut events: Vec<&Ev> = tx.events.iter().filter_map(|e| e.event.as_ref()).collect();
    events.sort_by_key(|e| node_id(e));
    let mut covered_until = i32::MIN;
    let mut roots = Vec::new();
    for event in events {
        if node_id(event) > covered_until {
            roots.push(event);
        }
        if let Ev::Exercised(x) = event {
            covered_until = covered_until.max(x.last_descendant_node_id);
        }
    }
    roots
}

fn describe(event: &Ev) -> String {
    let name = |id: &Option<Identifier>| {
        id.as_ref()
            .map(|i| format!("{}:{}", i.module_name, i.entity_name))
            .unwrap_or_else(|| "?".to_string())
    };
    match event {
        Ev::Created(c) => format!("a created {} ({})", name(&c.template_id), c.contract_id),
        Ev::Archived(a) => format!("an archived {} ({})", name(&a.template_id), a.contract_id),
        Ev::Exercised(x) => format!(
            "an exercise of {} on {} ({})",
            x.choice,
            name(&x.template_id),
            x.contract_id
        ),
    }
}

fn decode<R: LapiAccess>(expect: &Expect, tx: &Transaction, root: usize) -> Result<R, ResultError> {
    let roots = root_events(tx);
    let at = |position: usize| {
        roots
            .get(position)
            .copied()
            .ok_or(ResultError::MissingRoot {
                position,
                roots: roots.len(),
            })
    };
    let unexpected = |position: usize, found: &Ev| ResultError::UnexpectedRoot {
        position,
        expected: expect.to_string(),
        found: describe(found),
    };
    let created = |position: usize, type_id: &TypeId| match at(position)? {
        Ev::Created(c)
            if c.template_id
                .as_ref()
                .is_some_and(|id| type_id.matches(id, Some(&c.package_name))) =>
        {
            Ok(c)
        }
        other => Err(unexpected(position, other)),
    };
    let exercised = |position: usize, contract_id: &str, choice: &str| match at(position)? {
        Ev::Exercised(x) if x.contract_id == contract_id && x.choice == choice => Ok(x),
        other => Err(unexpected(position, other)),
    };
    match expect {
        Expect::Create { type_id } => {
            let c = created(root, type_id)?;
            decode_value(
                expect,
                Value {
                    sum: Some(Sum::ContractId(c.contract_id.clone())),
                },
            )
        }
        Expect::Exercise {
            contract_id,
            choice,
        } => exercise_result(expect, exercised(root, contract_id, choice)?),
        Expect::CreateAndExercise { type_id, choice } => {
            let c = created(root, type_id)?;
            exercise_result(expect, exercised(root + 1, &c.contract_id, choice)?)
        }
    }
}

fn exercise_result<R: LapiAccess>(expect: &Expect, x: &ExercisedEvent) -> Result<R, ResultError> {
    let value = x
        .exercise_result
        .clone()
        .ok_or_else(|| ResultError::NoExerciseResult {
            choice: x.choice.clone(),
        })?;
    decode_value(expect, value)
}

fn decode_value<R: LapiAccess>(expect: &Expect, value: Value) -> Result<R, ResultError> {
    R::from_lapi_value(&value).ok_or_else(|| ResultError::Undecodable {
        expected: expect.to_string(),
        value: Box::new(value),
    })
}

/// The created events in a transaction, in event order.
pub fn created_events(tx: &Transaction) -> impl Iterator<Item = &CreatedEvent> {
    tx.events.iter().filter_map(|e| match &e.event {
        Some(Ev::Created(c)) => Some(c),
        _ => None,
    })
}

/// The contracts a transaction archived, as (template ID, package name,
/// contract ID): its archived events in the ACS-delta shape, and its
/// consuming exercises in the ledger-effects shape.
pub fn archived_contracts(tx: &Transaction) -> impl Iterator<Item = (&Identifier, &str, &str)> {
    tx.events.iter().filter_map(|e| match &e.event {
        Some(Ev::Archived(a)) => a
            .template_id
            .as_ref()
            .map(|id| (id, a.package_name.as_str(), a.contract_id.as_str())),
        Some(Ev::Exercised(x)) if x.consuming => x
            .template_id
            .as_ref()
            .map(|id| (id, x.package_name.as_str(), x.contract_id.as_str())),
        _ => None,
    })
}

/// A contract to disclose to a submission (for example a Splice transfer
/// factory the submitter can't see), from its created event. The event must
/// come from a filter with `include_created_event_blob` set.
pub fn disclosed_contract(event: &CreatedEvent) -> Result<DisclosedContract, DecodeError> {
    if event.created_event_blob.is_empty() {
        return Err(DecodeError::MissingCreatedEventBlob);
    }
    Ok(DisclosedContract {
        template_id: event.template_id.clone(),
        contract_id: event.contract_id.clone(),
        created_event_blob: event.created_event_blob.clone(),
        synchronizer_id: String::new(),
    })
}

/// A set of commands to submit together, and the parties and options to
/// submit them with.
///
/// ```ignore
/// let mut submission = Submission::new("my-app").act_as(&alice);
/// let created = submission.add(iou.create());
/// let transferred = submission.add(old.exercise(&Iou::CHOICE_Transfer, &arg));
/// let tx = client.submit(&submission).await?;
/// let new_iou: ContractId<Iou> = created.result(&tx)?;
/// ```
#[derive(Debug, Clone)]
pub struct Submission {
    commands: Commands,
    filters: Vec<CumulativeFilter>,
    roots: usize,
}

impl Submission {
    /// A submission for this user (the `user_id` of the Ledger API, which
    /// with authentication must match the token's user), with a fresh
    /// random command ID.
    pub fn new(user_id: impl Into<String>) -> Self {
        Submission {
            commands: Commands {
                user_id: user_id.into(),
                command_id: uuid::Uuid::new_v4().to_string(),
                ..Default::default()
            },
            filters: Vec::new(),
            roots: 0,
        }
    }

    pub fn act_as(mut self, party: impl Into<String>) -> Self {
        self.commands.act_as.push(party.into());
        self
    }

    pub fn read_as(mut self, party: impl Into<String>) -> Self {
        self.commands.read_as.push(party.into());
        self
    }

    /// Replaces the random command ID, e.g. to make a retry deduplicate.
    pub fn command_id(mut self, command_id: impl Into<String>) -> Self {
        self.commands.command_id = command_id.into();
        self
    }

    pub fn workflow_id(mut self, workflow_id: impl Into<String>) -> Self {
        self.commands.workflow_id = workflow_id.into();
        self
    }

    pub fn submission_id(mut self, submission_id: impl Into<String>) -> Self {
        self.commands.submission_id = submission_id.into();
        self
    }

    /// The synchronizer to submit to, when the participant is connected to
    /// several.
    pub fn synchronizer_id(mut self, synchronizer_id: impl Into<String>) -> Self {
        self.commands.synchronizer_id = synchronizer_id.into();
        self
    }

    /// Discloses a contract the submitters can't see, so the commands can use
    /// it. See [`disclosed_contract`].
    pub fn disclose(mut self, contract: DisclosedContract) -> Self {
        self.commands.disclosed_contracts.push(contract);
        self
    }

    /// Prefers this package ID when the ledger picks among vetted versions
    /// of a package referenced by name.
    pub fn prefer_package(mut self, package_id: impl Into<String>) -> Self {
        self.commands
            .package_id_selection_preference
            .push(package_id.into());
        self
    }

    pub fn deduplication_duration(mut self, duration: std::time::Duration) -> Self {
        self.commands.deduplication_period = Some(DeduplicationPeriod::DeduplicationDuration(
            prost_types::Duration {
                seconds: duration.as_secs() as i64,
                nanos: duration.subsec_nanos() as i32,
            },
        ));
        self
    }

    /// Also returns the events this filter selects, for every submitting and
    /// reading party, e.g. an interface filter with views so that
    /// [`Interface::created_in`](crate::Interface::created_in) works on the
    /// transaction.
    pub fn filter(mut self, filter: CumulativeFilter) -> Self {
        self.filters.push(filter);
        self
    }

    /// Adds an update. Its result is read through the returned [`Pending`].
    pub fn add<R>(&mut self, update: Update<R>) -> Pending<R> {
        let pending = Pending {
            expect: update.expect.clone(),
            root: self.roots,
            _result: PhantomData,
        };
        self.add_command(update.command);
        pending
    }

    /// Adds a command built by hand. Results of updates added after it are
    /// still found.
    pub fn add_command(&mut self, command: impl Into<Command>) {
        let command = command.into();
        self.roots += root_count(&command);
        self.commands.commands.push(command);
    }

    pub fn commands(&self) -> &Commands {
        &self.commands
    }

    pub fn into_commands(self) -> Commands {
        self.commands
    }

    /// A transaction format that lets every [`Pending`] find its result: the
    /// ledger-effects shape, with all events for the submitting and reading
    /// parties (every root event has a submitter as an informee), plus the
    /// extra filters from [`Submission::filter`].
    pub fn transaction_format(&self) -> TransactionFormat {
        let mut cumulative = vec![CumulativeFilter {
            identifier_filter: Some(IdentifierFilter::WildcardFilter(WildcardFilter {
                include_created_event_blob: false,
            })),
        }];
        cumulative.extend(self.filters.iter().cloned());
        let filters_by_party: HashMap<String, Filters> = self
            .commands
            .act_as
            .iter()
            .chain(&self.commands.read_as)
            .map(|party| {
                (
                    party.clone(),
                    Filters {
                        cumulative: cumulative.clone(),
                    },
                )
            })
            .collect();
        TransactionFormat {
            event_format: Some(EventFormat {
                filters_by_party,
                filters_for_any_party: None,
                verbose: true,
            }),
            transaction_shape: TransactionShape::LedgerEffects as i32,
        }
    }

    /// The request for `CommandService.SubmitAndWaitForTransaction`.
    pub fn request(&self) -> SubmitAndWaitForTransactionRequest {
        SubmitAndWaitForTransactionRequest {
            commands: Some(self.commands.clone()),
            transaction_format: Some(self.transaction_format()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ledger_api::v2::{ArchivedEvent, Event};

    fn created(node_id: i32, cid: &str) -> Event {
        Event {
            event: Some(Ev::Created(CreatedEvent {
                node_id,
                contract_id: cid.to_string(),
                ..Default::default()
            })),
        }
    }

    fn exercised(node_id: i32, last: i32, cid: &str, choice: &str) -> Event {
        Event {
            event: Some(Ev::Exercised(ExercisedEvent {
                node_id,
                last_descendant_node_id: last,
                contract_id: cid.to_string(),
                choice: choice.to_string(),
                ..Default::default()
            })),
        }
    }

    fn cids(roots: Vec<&Ev>) -> Vec<String> {
        roots
            .iter()
            .map(|e| match e {
                Ev::Created(c) => c.contract_id.clone(),
                Ev::Archived(a) => a.contract_id.clone(),
                Ev::Exercised(x) => x.contract_id.clone(),
            })
            .collect()
    }

    #[test]
    fn roots_skip_the_events_an_exercise_contains() {
        // 0: create a; 1: exercise on b, containing 2 and 3 (3 contains 4);
        // 5: create c; 6: exercise on d with no children.
        let tx = Transaction {
            events: vec![
                created(0, "a"),
                exercised(1, 4, "b", "Split"),
                created(2, "b1"),
                exercised(3, 4, "b2", "Archive"),
                created(4, "b3"),
                created(5, "c"),
                exercised(6, 6, "d", "Inspect"),
            ],
            ..Default::default()
        };
        assert_eq!(cids(root_events(&tx)), ["a", "b", "c", "d"]);
    }

    #[test]
    fn roots_do_not_depend_on_event_order() {
        let tx = Transaction {
            events: vec![
                created(2, "inner"),
                exercised(1, 2, "outer", "Split"),
                created(3, "after"),
            ],
            ..Default::default()
        };
        assert_eq!(cids(root_events(&tx)), ["outer", "after"]);
    }

    #[test]
    fn archived_events_and_consuming_exercises_are_archives() {
        let id = Identifier {
            package_id: "p".to_string(),
            module_name: "M".to_string(),
            entity_name: "T".to_string(),
        };
        let mut consuming = exercised(0, 0, "x", "Archive");
        let mut nonconsuming = exercised(1, 1, "y", "Inspect");
        for e in [&mut consuming, &mut nonconsuming] {
            if let Some(Ev::Exercised(x)) = &mut e.event {
                x.template_id = Some(id.clone());
                x.consuming = x.choice == "Archive";
            }
        }
        let archived = Event {
            event: Some(Ev::Archived(ArchivedEvent {
                node_id: 2,
                contract_id: "z".to_string(),
                template_id: Some(id.clone()),
                ..Default::default()
            })),
        };
        let tx = Transaction {
            events: vec![consuming, nonconsuming, archived],
            ..Default::default()
        };
        let ids: Vec<&str> = archived_contracts(&tx).map(|(_, _, cid)| cid).collect();
        assert_eq!(ids, ["x", "z"]);
    }

    #[test]
    fn a_missing_blob_cannot_be_disclosed() {
        let mut event = CreatedEvent {
            contract_id: "c".to_string(),
            ..Default::default()
        };
        assert_eq!(
            disclosed_contract(&event),
            Err(DecodeError::MissingCreatedEventBlob)
        );
        event.created_event_blob = vec![1, 2, 3];
        let d = disclosed_contract(&event).unwrap();
        assert_eq!(d.contract_id, "c");
        assert_eq!(d.created_event_blob, [1, 2, 3]);
    }

    #[test]
    fn the_transaction_format_covers_submitters_and_readers() {
        let s = Submission::new("app")
            .act_as("alice")
            .read_as("bob")
            .filter(CumulativeFilter::default());
        let format = s.transaction_format();
        assert_eq!(
            format.transaction_shape,
            TransactionShape::LedgerEffects as i32
        );
        let parties = &format.event_format.as_ref().unwrap().filters_by_party;
        assert_eq!(parties.len(), 2);
        assert_eq!(parties["alice"].cumulative.len(), 2);
        assert!(!s.commands().command_id.is_empty());
        assert_ne!(
            s.commands().command_id,
            Submission::new("app").commands().command_id
        );
    }
}
