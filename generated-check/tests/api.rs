//! The template and interface API: IDs, commands, choices, interface
//! conversions and decoding from `CreatedEvent`s.

use daml_codegen_runtime::{daml_type_rep, ledger_api};
use daml_codegen_runtime::{ContractId, DecodeError, HasTypeId, Interface, Template};
use daml_type_rep::built_in_types::*;
use daml_type_rep::lapi_access::{LapiAccess, ToCreateArguments};
use generated_check::splice_dummy_holding::splice_api_token_holding_v1::splice::api::token::holdingv1::{
    Holding, HoldingView, InstrumentId,
};
use generated_check::splice_dummy_holding::splice_api_token_metadata_v1::splice::api::token::metadatav1::Metadata;
use generated_check::splice_dummy_holding::splice_token_test_dummy_holding::splice::api::token::test::dummyholding::DummyHolding;
use ledger_api::v2::{CreatedEvent, Identifier, InterfaceView};
use std::collections::BTreeMap;

fn holding() -> DummyHolding {
    DummyHolding {
        owner: DamlParty::new("alice"),
        issuer: DamlParty::new("bank"),
        amount: DamlDecimal::new(10.0),
    }
}

#[test]
fn template_and_interface_ids() {
    let t = DummyHolding::TYPE_ID;
    assert_eq!(t.package_name, "splice-token-test-dummy-holding");
    assert_eq!(t.package_version, "0.0.6");
    assert_eq!(t.module_name, "Splice.Api.Token.Test.DummyHolding");
    assert_eq!(t.entity_name, "DummyHolding");
    assert_eq!(
        t.identifier().package_id,
        "#splice-token-test-dummy-holding"
    );
    assert_eq!(t.package_id.len(), 64);

    let i = Holding::TYPE_ID;
    assert_eq!(i.package_name, "splice-api-token-holding-v1");
    assert_eq!(i.module_name, "Splice.Api.Token.HoldingV1");
    assert_eq!(i.entity_name, "Holding");
}

#[test]
fn create_and_exercise_commands() {
    let create = holding().create_command();
    assert_eq!(create.template_id, Some(DummyHolding::TYPE_ID.identifier()));
    assert_eq!(
        create.create_arguments,
        Some(holding().to_create_arguments())
    );

    let cid: ContractId<DummyHolding> = ContractId::new("00abc");
    let archive = generated_check::splice_dummy_holding::ghc_stdlib_da_internal_template::da::internal::template::Archive {};
    let cmd = cid.exercise_command(&DummyHolding::CHOICE_Archive, &archive);
    assert_eq!(cmd.choice, "Archive");
    assert_eq!(cmd.contract_id, "00abc");
    assert!(DummyHolding::CHOICE_Archive.consuming);
}

#[test]
fn interface_conversions_and_choices() {
    let cid: ContractId<DummyHolding> = ContractId::new("00abc");
    // Compiles only because DummyHolding implements Holding.
    let holding_cid: ContractId<Holding> = cid.to_interface::<Holding>();
    assert_eq!(holding_cid.as_str(), "00abc");
    let back: ContractId<DummyHolding> = holding_cid.unsafe_from_interface();
    assert_eq!(back, cid);

    // Interface choices are exercised against the interface ID.
    let archive = generated_check::splice_dummy_holding::ghc_stdlib_da_internal_template::da::internal::template::Archive {};
    let cmd = holding_cid.exercise_command(&Holding::CHOICE_Archive, &archive);
    assert_eq!(cmd.template_id, Some(Holding::TYPE_ID.identifier()));

    let filter = Holding::cumulative_filter(true, false);
    assert!(format!("{filter:?}").contains("Splice.Api.Token.HoldingV1"));
}

fn view() -> HoldingView {
    HoldingView {
        owner: DamlParty::new("alice"),
        instrument_id: InstrumentId {
            admin: DamlParty::new("bank"),
            id: DamlText::new("DummyHolding"),
        },
        amount: DamlDecimal::new(10.0),
        lock: DamlOptional::new(None),
        meta: Metadata {
            values: DamlTextMap::new(BTreeMap::new()),
        },
    }
}

fn created_event(package_id: &str) -> CreatedEvent {
    let ledger_api::v2::value::Sum::Record(view_record) = view().to_lapi_value().sum.unwrap()
    else {
        unreachable!()
    };
    CreatedEvent {
        contract_id: "00abc".to_string(),
        template_id: Some(Identifier {
            package_id: package_id.to_string(),
            module_name: "Splice.Api.Token.Test.DummyHolding".to_string(),
            entity_name: "DummyHolding".to_string(),
        }),
        package_name: "splice-token-test-dummy-holding".to_string(),
        create_arguments: Some(holding().to_create_arguments()),
        interface_views: vec![InterfaceView {
            interface_id: Some(Holding::TYPE_ID.identifier_with_package_id()),
            view_status: None,
            view_value: Some(view_record),
            implementation_package_id: package_id.to_string(),
        }],
        ..Default::default()
    }
}

#[test]
fn decode_template_from_created_event() {
    // Matched by package name, so an upgraded package version still decodes.
    let contract =
        DummyHolding::from_created_event(&created_event("some-other-version")).expect("decodes");
    assert_eq!(contract.id.as_str(), "00abc");
    assert_eq!(contract.data, holding());

    let mut other = created_event(DummyHolding::TYPE_ID.package_id);
    other.template_id.as_mut().unwrap().entity_name = "Other".to_string();
    assert!(DummyHolding::from_created_event(&other).is_none());
}

#[test]
fn decode_interface_view_from_created_event() {
    let event = created_event(DummyHolding::TYPE_ID.package_id);
    let contract = Holding::from_created_event(&event).expect("view decodes");
    assert_eq!(contract.id.as_str(), "00abc");
    assert_eq!(contract.view, view());
}

#[test]
fn interface_view_from_another_package_is_not_mistaken_for_this_one() {
    let mut event = created_event(DummyHolding::TYPE_ID.package_id);
    let mut foreign = event.interface_views[0].clone();
    foreign.interface_id.as_mut().unwrap().package_id = "unrelated-package".to_string();
    // A view with a different (garbage) value, same module and entity name.
    foreign.view_value = Some(ledger_api::v2::Record::default());

    // Foreign view listed first: the exact package ID match still wins.
    event.interface_views.insert(0, foreign.clone());
    assert_eq!(Holding::from_created_event(&event).unwrap().view, view());

    // Two views that only match by name: ambiguous, so nothing is decoded.
    let mut other_version = foreign.clone();
    other_version.interface_id.as_mut().unwrap().package_id = "other-version".to_string();
    event.interface_views = vec![foreign.clone(), other_version];
    assert_eq!(
        Holding::try_from_created_event(&event).unwrap_err(),
        DecodeError::AmbiguousView {
            package_ids: vec!["unrelated-package".to_string(), "other-version".to_string()]
        }
    );

    // No view of this interface at all.
    event.interface_views.clear();
    assert_eq!(
        Holding::try_from_created_event(&event).unwrap_err(),
        DecodeError::MissingView
    );

    // A single view matching by name (another version of the interface's
    // package) is accepted.
    let mut renamed = created_event(DummyHolding::TYPE_ID.package_id);
    renamed.interface_views[0]
        .interface_id
        .as_mut()
        .unwrap()
        .package_id = "other-version".to_string();
    assert_eq!(Holding::from_created_event(&renamed).unwrap().view, view());
}

#[test]
fn decode_errors_say_what_went_wrong() {
    let mut other = created_event(DummyHolding::TYPE_ID.package_id);
    other.template_id.as_mut().unwrap().entity_name = "Other".to_string();
    assert!(matches!(
        DummyHolding::try_from_created_event(&other),
        Err(DecodeError::OtherTemplate(_))
    ));

    let mut no_args = created_event(DummyHolding::TYPE_ID.package_id);
    no_args.create_arguments = None;
    assert_eq!(
        DummyHolding::try_from_created_event(&no_args).unwrap_err(),
        DecodeError::MissingCreateArguments
    );

    let mut bad = created_event(DummyHolding::TYPE_ID.package_id);
    bad.create_arguments = Some(ledger_api::v2::Record::default());
    let err = DummyHolding::try_from_created_event(&bad).unwrap_err();
    assert!(matches!(err, DecodeError::Undecodable { .. }));
    assert!(err.to_string().contains("DummyHolding"));

    let mut failed = created_event(DummyHolding::TYPE_ID.package_id);
    failed.interface_views[0].view_value = None;
    let status = ledger_api::google::rpc::Status {
        code: 9,
        message: "boom".to_string(),
        details: vec![],
    };
    failed.interface_views[0].view_status = Some(status.clone());
    let err = Holding::try_from_created_event(&failed).unwrap_err();
    assert_eq!(
        err,
        DecodeError::ViewFailed {
            status: Some(status)
        }
    );
    assert!(err.to_string().contains("code 9"));

    // No value and no status: not reported as code 0.
    failed.interface_views[0].view_status = None;
    let err = Holding::try_from_created_event(&failed).unwrap_err();
    assert_eq!(err, DecodeError::ViewFailed { status: None });
    assert!(err.to_string().contains("no error status"));
}
