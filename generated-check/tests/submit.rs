//! Updates, submissions and reading their results back from a transaction,
//! with hand-built transactions shaped like the ledger's (ledger-effects
//! shape: one root event per command, two for a create-and-exercise).

use daml_codegen_runtime::{daml_type_rep, ledger_api};
use daml_codegen_runtime::{
    ContractId, HasTypeId, Interface, ResultError, Submission, Template, Update,
};
use daml_type_rep::built_in_types::*;
use daml_type_rep::lapi_access::{LapiAccess, ToCreateArguments};
use generated_check::splice_dummy_holding::ghc_stdlib_da_internal_template::da::internal::template::Archive;
use generated_check::splice_dummy_holding::splice_api_token_holding_v1::splice::api::token::holdingv1::Holding;
use generated_check::splice_dummy_holding::splice_token_test_dummy_holding::splice::api::token::test::dummyholding::DummyHolding;
use ledger_api::v2::command::Command as Cmd;
use ledger_api::v2::event::Event as Ev;
use ledger_api::v2::{Command, CreatedEvent, Event, ExercisedEvent, Transaction, Value};

fn holding(owner: &str) -> DummyHolding {
    DummyHolding {
        owner: DamlParty::new(owner),
        issuer: DamlParty::new("bank"),
        amount: DamlDecimal::new(10.0),
    }
}

fn created(node_id: i32, cid: &str, h: &DummyHolding) -> Event {
    Event {
        event: Some(Ev::Created(CreatedEvent {
            node_id,
            contract_id: cid.to_string(),
            template_id: Some(DummyHolding::TYPE_ID.identifier_with_package_id()),
            package_name: DummyHolding::TYPE_ID.package_name.to_string(),
            create_arguments: Some(h.to_create_arguments()),
            ..Default::default()
        })),
    }
}

fn exercised(node_id: i32, last: i32, cid: &str, choice: &str, result: Value) -> Event {
    Event {
        event: Some(Ev::Exercised(ExercisedEvent {
            node_id,
            last_descendant_node_id: last,
            contract_id: cid.to_string(),
            template_id: Some(DummyHolding::TYPE_ID.identifier_with_package_id()),
            package_name: DummyHolding::TYPE_ID.package_name.to_string(),
            choice: choice.to_string(),
            consuming: choice == "Archive",
            exercise_result: Some(result),
            ..Default::default()
        })),
    }
}

fn tx(events: Vec<Event>) -> Transaction {
    Transaction {
        events,
        ..Default::default()
    }
}

fn unit() -> Value {
    DamlUnit::new().to_lapi_value()
}

#[test]
fn a_create_returns_the_typed_contract_id() {
    let update: Update<ContractId<DummyHolding>> = holding("alice").create();
    assert!(matches!(update.command().command, Some(Cmd::Create(_))));
    let tx = tx(vec![created(0, "00new", &holding("alice"))]);
    assert_eq!(update.result(&tx), Ok(ContractId::new("00new")));
    assert_eq!(DummyHolding::created_in(&tx)[0].data, holding("alice"));
}

#[test]
fn an_exercise_returns_the_choice_result() {
    let cid: ContractId<DummyHolding> = ContractId::new("00abc");
    let update: Update<DamlUnit> = cid.exercise(&DummyHolding::CHOICE_Archive, &Archive {});
    // A consuming exercise containing a nested event: only the root counts.
    let tx = tx(vec![
        exercised(0, 1, "00abc", "Archive", unit()),
        created(1, "00nested", &holding("bob")),
    ]);
    assert_eq!(update.result(&tx), Ok(DamlUnit::new()));
    assert_eq!(DummyHolding::archived_in(&tx), [cid]);
}

#[test]
fn an_interface_exercise_matches_the_template_event() {
    let cid: ContractId<Holding> = ContractId::<DummyHolding>::new("00abc").to_interface();
    let update = cid.exercise(&Holding::CHOICE_Archive, &Archive {});
    if let Some(Cmd::Exercise(e)) = &update.command().command {
        assert_eq!(e.template_id, Some(Holding::TYPE_ID.identifier()));
    } else {
        panic!("not an exercise: {update:?}");
    }
    let tx = tx(vec![exercised(0, 0, "00abc", "Archive", unit())]);
    assert_eq!(update.result(&tx), Ok(DamlUnit::new()));
}

#[test]
fn a_create_and_exercise_reads_the_second_root() {
    let update = holding("alice").create_and_exercise(&DummyHolding::CHOICE_Archive, &Archive {});
    let tx = tx(vec![
        created(0, "00new", &holding("alice")),
        exercised(1, 1, "00new", "Archive", unit()),
    ]);
    assert_eq!(update.result(&tx), Ok(DamlUnit::new()));
}

#[test]
fn a_submission_finds_each_result_by_position() {
    let mut s = Submission::new("app").act_as("alice");
    let first = s.add(holding("alice").create());
    // A create-and-exercise leaves two roots; a hand-built command one.
    s.add_command(holding("x").create_and_exercise(&DummyHolding::CHOICE_Archive, &Archive {}));
    s.add_command(Command {
        command: Some(Cmd::Create(holding("y").create_command())),
    });
    let second = s.add(holding("bob").create());
    let archive = s.add(
        ContractId::<DummyHolding>::new("00old")
            .exercise(&DummyHolding::CHOICE_Archive, &Archive {}),
    );
    assert_eq!(s.commands().commands.len(), 5);
    assert_eq!(s.commands().act_as, ["alice"]);

    let tx = tx(vec![
        created(0, "00a", &holding("alice")),
        created(1, "00x", &holding("x")),
        // The exercise contains node 3, which is not a root.
        exercised(2, 3, "00x", "Archive", unit()),
        created(3, "00x-child", &holding("x")),
        created(4, "00y", &holding("y")),
        created(5, "00b", &holding("bob")),
        exercised(6, 6, "00old", "Archive", unit()),
    ]);
    assert_eq!(first.result(&tx), Ok(ContractId::new("00a")));
    assert_eq!(second.result(&tx), Ok(ContractId::new("00b")));
    assert_eq!(archive.result(&tx), Ok(DamlUnit::new()));
}

#[test]
fn a_mismatched_transaction_says_what_it_expected() {
    let cid: ContractId<DummyHolding> = ContractId::new("00abc");
    let update = cid.exercise(&DummyHolding::CHOICE_Archive, &Archive {});

    let other = tx(vec![exercised(0, 0, "00other", "Archive", unit())]);
    let Err(ResultError::UnexpectedRoot {
        expected, found, ..
    }) = update.result(&other)
    else {
        panic!("expected UnexpectedRoot");
    };
    assert!(expected.contains("00abc"), "{expected}");
    assert!(found.contains("00other"), "{found}");

    assert_eq!(
        update.result(&tx(vec![])),
        Err(ResultError::MissingRoot {
            position: 0,
            roots: 0
        })
    );

    let wrong_type = tx(vec![exercised(
        0,
        0,
        "00abc",
        "Archive",
        DamlInt::new(1).to_lapi_value(),
    )]);
    assert!(matches!(
        update.result(&wrong_type),
        Err(ResultError::Undecodable { .. })
    ));
}

#[test]
fn the_request_asks_for_every_root_event() {
    let s = Submission::new("app")
        .act_as("alice")
        .filter(Holding::cumulative_filter(true, false));
    let request = s.request();
    assert_eq!(request.commands.as_ref().unwrap().user_id, "app");
    let format = request.transaction_format.unwrap();
    let alice = &format.event_format.unwrap().filters_by_party["alice"];
    // The wildcard and the interface filter.
    assert_eq!(alice.cumulative.len(), 2);
}
