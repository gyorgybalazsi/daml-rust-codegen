//! Runs the code generated from `_daml/daml-e2e` against a live ledger
//! (`_daml/daml-e2e/test/daml/Test.daml` is the same scenario in Daml Script):
//! creates contracts, exercises template and interface choices, and decodes
//! created events, interface views and choice results.
//!
//! `just e2e` runs it: it builds the DAR, starts `dpm sandbox`, runs this
//! test against it with `DAML_LEDGER_URL` set, and stops the sandbox. Without
//! `DAML_LEDGER_URL` the test does nothing, so `cargo test --workspace` passes
//! on machines without the Daml SDK.

use daml_codegen_runtime::{Choice, ContractId, DecodeError, HasTypeId, Interface, Template};
use daml_type_rep::built_in_types::*;
use daml_type_rep::lapi_access::LapiAccess;
use e2e::Ledger;
use e2e::generated::daml_e2e::main::{
    Collectible, Detail, Freeze, Inspect, Range, Split, Status, Token,
};
use e2e::generated::daml_e2e_interfaces::asset::{Asset, AssetView, Describe, Kind, Relabel};
use e2e::generated::ghc_stdlib_da_internal_template::da::internal::template::Archive;
use e2e::setup;
use ledger_api::v2::command::Command as Cmd;
use ledger_api::v2::event::Event;
use ledger_api::v2::{Command, CreatedEvent, CumulativeFilter, ExercisedEvent, Transaction, Value};
use std::collections::BTreeMap;
use std::time::Duration;

/// Checks the generated code against the DAR, connects to the ledger in
/// `DAML_LEDGER_URL` and uploads the DAR. Returns `None`, and the test passes
/// without doing anything, when the variable isn't set.
async fn ledger() -> Option<Ledger> {
    let Ok(url) = std::env::var("DAML_LEDGER_URL") else {
        eprintln!("DAML_LEDGER_URL is not set; skipping the end-to-end test (run `just e2e`)");
        return None;
    };
    let dar = setup::dar_path();
    setup::check_generated_package_id(&dar, "daml-e2e-1.0.0", Token::TYPE_ID.package_id)
        .expect("the generated code is current");
    setup::check_generated_package_id(&dar, "daml-e2e-interfaces-1.0.0", Asset::TYPE_ID.package_id)
        .expect("the generated code is current");
    let ledger = Ledger::connect(&url, Duration::from_secs(120))
        .await
        .expect("connects to the ledger");
    ledger
        .upload_dar(dar.to_str().expect("a UTF-8 path"))
        .await
        .expect("uploads the DAR");
    Some(ledger)
}

/// Template and interface filters that select tokens and collectibles with
/// their create arguments and `Asset` views.
fn filters() -> Vec<CumulativeFilter> {
    vec![
        Token::cumulative_filter(false),
        Collectible::cumulative_filter(false),
        Asset::cumulative_filter(true, false),
    ]
}

fn cmd(command: Cmd) -> Command {
    Command {
        command: Some(command),
    }
}

fn created(tx: &Transaction) -> Vec<&CreatedEvent> {
    tx.events
        .iter()
        .filter_map(|e| match &e.event {
            Some(Event::Created(c)) => Some(c),
            _ => None,
        })
        .collect()
}

fn exercised<'a>(tx: &'a Transaction, choice: &str) -> &'a ExercisedEvent {
    tx.events
        .iter()
        .find_map(|e| match &e.event {
            Some(Event::Exercised(x)) if x.choice == choice => Some(x),
            _ => None,
        })
        .unwrap_or_else(|| panic!("no {choice} exercise in {tx:#?}"))
}

/// Decodes a choice's result with the result type the generated code gives
/// the choice.
fn result<T: ?Sized, A, R: LapiAccess>(_choice: &Choice<T, A, R>, value: Option<&Value>) -> R {
    let value = value.expect("the exercise has a result");
    R::from_lapi_value(value)
        .unwrap_or_else(|| panic!("the result doesn't decode as the choice's type: {value:?}"))
}

fn text(s: &str) -> DamlText {
    DamlText::new(s)
}

fn decimal(s: &str) -> DamlDecimal {
    s.parse().expect("a valid decimal")
}

fn token(issuer: &str, owner: &str) -> Token {
    Token {
        issuer: DamlParty::new(issuer),
        owner: DamlParty::new(owner),
        label: text("gold"),
        // More digits than an f64 holds exactly.
        quantity: decimal("1234567890.0123456789"),
        price: decimal("12.34"),
        tags: DamlList::new(vec![text("shiny"), text("heavy")]),
        note: DamlOptional::new(Some(text("handle with care"))),
        status: Status::Active,
        detail: Detail::Range(Range {
            low: DamlInt::new(-5),
            high: DamlInt::new(i64::MAX),
        }),
        count: DamlInt::new(42),
        flag: DamlBool::new(true),
        issued_at: DamlTimestamp::new(
            chrono::DateTime::from_timestamp_micros(1_700_000_000_123_456).unwrap(),
        ),
        due: DamlDate::new(chrono::NaiveDate::from_ymd_opt(2027, 1, 31).unwrap()),
        attributes: DamlTextMap::new(BTreeMap::from([
            ("colour".to_string(), text("yellow")),
            ("origin".to_string(), text("Ural")),
        ])),
        scores: DamlMap::new(BTreeMap::from([
            (text("a"), DamlInt::new(1)),
            (text("b"), DamlInt::new(-2)),
        ])),
    }
}

/// The `Asset` view the `Token` interface instance computes.
fn token_view(t: &Token) -> AssetView {
    AssetView {
        owner: t.owner.clone(),
        label: t.label.clone(),
        quantity: t.quantity.clone(),
        kind: Kind::Fungible,
        tags: t.tags.clone(),
        note: t.note.clone(),
    }
}

#[tokio::test]
async fn generated_code_works_against_a_live_ledger() {
    let Some(ledger) = ledger().await else {
        return;
    };
    let issuer = ledger.allocate_party("issuer").await.unwrap();
    let owner = ledger.allocate_party("owner").await.unwrap();
    let original = token(&issuer, &owner);

    // Create: the created event decodes back to the same template value, and
    // its interface view to the view the Daml code computes.
    let tx = ledger
        .submit(
            &issuer,
            vec![cmd(Cmd::Create(original.create_command()))],
            filters(),
        )
        .await
        .expect("creates a token");
    let [event] = created(&tx)[..] else {
        panic!("expected one created event: {tx:#?}")
    };
    // The package IDs the code was generated with are the ones on the ledger.
    assert_eq!(
        event.template_id.as_ref().unwrap().package_id,
        Token::TYPE_ID.package_id
    );
    assert_eq!(
        event.interface_views[0]
            .interface_id
            .as_ref()
            .unwrap()
            .package_id,
        Asset::TYPE_ID.package_id
    );
    let contract = Token::try_from_created_event(event).expect("the token decodes");
    assert_eq!(contract.data, original);
    let token_id: ContractId<Token> = contract.id;
    let as_asset = Asset::try_from_created_event(event).expect("the Asset view decodes");
    assert_eq!(as_asset.view, token_view(&original));
    assert_eq!(as_asset.id, token_id.to_interface::<Asset>());
    assert!(matches!(
        Collectible::try_from_created_event(event),
        Err(DecodeError::OtherTemplate(_))
    ));

    // The same from the active contract set, as the owner (an observer).
    let acs = ledger.active_contracts(&owner, filters()).await.unwrap();
    let event = acs
        .iter()
        .find(|e| e.contract_id == token_id.as_str())
        .expect("the owner sees the token");
    assert_eq!(Token::from_created_event(event).unwrap().data, original);
    assert_eq!(
        Asset::from_created_event(event).unwrap().view,
        token_view(&original)
    );

    // With only an interface filter, Canton still sends the create
    // arguments, so the template decodes too.
    let acs = ledger
        .active_contracts(&owner, vec![Asset::cumulative_filter(true, false)])
        .await
        .unwrap();
    let event = acs
        .iter()
        .find(|e| e.contract_id == token_id.as_str())
        .expect("the owner sees the token through the interface");
    assert_eq!(
        Asset::from_created_event(event).unwrap().view,
        token_view(&original)
    );
    assert_eq!(Token::from_created_event(event).unwrap().data, original);

    // A nonconsuming template choice with a variant result.
    let tx = ledger
        .submit(
            &owner,
            vec![cmd(Cmd::Exercise(token_id.exercise(
                &Token::CHOICE_Inspect,
                &Inspect {
                    verbose: DamlBool::new(true),
                },
            )))],
            filters(),
        )
        .await
        .expect("exercises Inspect");
    let x = exercised(&tx, "Inspect");
    assert!(!x.consuming);
    assert_eq!(
        result(&Token::CHOICE_Inspect, x.exercise_result.as_ref()),
        original.detail
    );

    // A nonconsuming interface choice, exercised through the interface ID.
    let tx = ledger
        .submit(
            &owner,
            vec![cmd(Cmd::Exercise(
                token_id.to_interface::<Asset>().exercise(
                    &Asset::CHOICE_Describe,
                    &Describe {
                        prefix: text("this is "),
                    },
                ),
            ))],
            filters(),
        )
        .await
        .expect("exercises Describe");
    let x = exercised(&tx, "Describe");
    assert_eq!(
        result(&Asset::CHOICE_Describe, x.exercise_result.as_ref()),
        text("this is gold")
    );

    // A consuming template choice that returns a tuple of contract IDs.
    let tx = ledger
        .submit(
            &owner,
            vec![cmd(Cmd::Exercise(token_id.exercise(
                &Token::CHOICE_Split,
                &Split {
                    split_quantity: decimal("0.0000000001"),
                },
            )))],
            filters(),
        )
        .await
        .expect("exercises Split");
    let parts: Vec<_> = created(&tx)
        .into_iter()
        .map(|e| Token::try_from_created_event(e).expect("a split token decodes"))
        .collect();
    let quantities: Vec<_> = parts.iter().map(|p| p.data.quantity.clone()).collect();
    assert_eq!(
        quantities,
        [decimal("0.0000000001"), decimal("1234567890.0123456788")]
    );
    let x = exercised(&tx, "Split");
    assert!(x.consuming);
    let ids = result(&Token::CHOICE_Split, x.exercise_result.as_ref());
    let ids = format!("{ids:?}");
    for part in &parts {
        assert!(ids.contains(part.id.as_str()), "{ids} names {}", part.id);
    }

    // A consuming interface choice that returns an interface contract ID.
    let small = parts[0].id.clone();
    let tx = ledger
        .submit(
            &owner,
            vec![cmd(Cmd::Exercise(small.to_interface::<Asset>().exercise(
                &Asset::CHOICE_Relabel,
                &Relabel {
                    new_label: text("silver"),
                },
            )))],
            filters(),
        )
        .await
        .expect("exercises Relabel");
    let [event] = created(&tx)[..] else {
        panic!("expected one created event: {tx:#?}")
    };
    let relabelled = Token::try_from_created_event(event).unwrap();
    assert_eq!(relabelled.data.label, text("silver"));
    assert_eq!(relabelled.data.quantity, decimal("0.0000000001"));
    let new_id: ContractId<Asset> = result(
        &Asset::CHOICE_Relabel,
        exercised(&tx, "Relabel").exercise_result.as_ref(),
    );
    assert_eq!(new_id, relabelled.id.to_interface::<Asset>());

    // A choice without arguments, by the issuer.
    let tx = ledger
        .submit(
            &issuer,
            vec![cmd(Cmd::Exercise(
                relabelled.id.exercise(&Token::CHOICE_Freeze, &Freeze {}),
            ))],
            filters(),
        )
        .await
        .expect("exercises Freeze");
    let [event] = created(&tx)[..] else {
        panic!("expected one created event: {tx:#?}")
    };
    let frozen = Token::try_from_created_event(event).unwrap();
    assert_eq!(frozen.data.status, Status::Frozen);
    let frozen_id: ContractId<Token> = result(
        &Token::CHOICE_Freeze,
        exercised(&tx, "Freeze").exercise_result.as_ref(),
    );
    assert_eq!(frozen_id, frozen.id);

    // Create-and-exercise, with other variant constructors.
    let memo = Token {
        detail: Detail::Memo(text("a memo")),
        note: DamlOptional::new(None),
        tags: DamlList::new(vec![]),
        attributes: DamlTextMap::new(BTreeMap::new()),
        scores: DamlMap::new(BTreeMap::new()),
        ..original.clone()
    };
    let tx = ledger
        .submit(
            &owner,
            vec![cmd(Cmd::CreateAndExercise(memo.create_and_exercise(
                &Token::CHOICE_Inspect,
                &Inspect {
                    verbose: DamlBool::new(false),
                },
            )))],
            filters(),
        )
        .await;
    // The owner alone can't create a token (the issuer signs it).
    assert!(tx.is_err(), "the owner created a token without the issuer");
    let tx = ledger
        .submit(
            &issuer,
            vec![cmd(Cmd::CreateAndExercise(
                memo.create_and_exercise(&Token::CHOICE_Archive, &Archive {}),
            ))],
            filters(),
        )
        .await
        .expect("creates and archives a token");
    let [event] = created(&tx)[..] else {
        panic!("expected one created event: {tx:#?}")
    };
    assert_eq!(Token::from_created_event(event).unwrap().data, memo);

    // A second template implementing the interface, archived through it.
    let collectible = Collectible {
        owner: DamlParty::new(owner.as_str()),
        name: text("stamp"),
    };
    let tx = ledger
        .submit(
            &owner,
            vec![cmd(Cmd::Create(collectible.create_command()))],
            filters(),
        )
        .await
        .expect("creates a collectible");
    let [event] = created(&tx)[..] else {
        panic!("expected one created event: {tx:#?}")
    };
    let c = Collectible::from_created_event(event).unwrap();
    assert_eq!(c.data, collectible);
    assert!(Token::from_created_event(event).is_none());
    let view = Asset::from_created_event(event).unwrap().view;
    assert_eq!(view.kind, Kind::Unique);
    assert_eq!(view.quantity, decimal("1"));
    assert_eq!(view.note, DamlOptional::new(None));

    ledger
        .submit(
            &owner,
            vec![cmd(Cmd::Exercise(
                c.id.to_interface::<Asset>()
                    .exercise(&Asset::CHOICE_Archive, &Archive {}),
            ))],
            filters(),
        )
        .await
        .expect("archives the collectible through the interface");

    // What's left: the frozen token. The split remainder is still there too.
    let acs = ledger.active_contracts(&owner, filters()).await.unwrap();
    let mut assets: Vec<(String, AssetView)> = acs
        .iter()
        .map(|e| {
            let a = Asset::from_created_event(e).expect("every contract has a view");
            (a.id.contract_id, a.view)
        })
        .collect();
    assets.sort_by(|a, b| a.1.label.cmp(&b.1.label));
    let labels: Vec<_> = assets.iter().map(|(_, v)| v.label.value()).collect();
    assert_eq!(labels, ["gold", "silver"]);
    assert_eq!(assets[1].0, frozen.id.as_str());
}
