//! Round-trips generated types through Ledger API values.

use daml_codegen_runtime::{daml_type_rep, ledger_api};
use daml_type_rep::built_in_types::*;
use daml_type_rep::lapi_access::LapiAccess;
use generated_check::splice_holding_v1::daml_stdlib_da_time_types::da::time::types::RelTime;
use generated_check::splice_holding_v1::splice_api_token_holding_v1::splice::api::token::holdingv1::{
    HoldingView, InstrumentId, Lock,
};
use generated_check::splice_holding_v1::splice_api_token_metadata_v1::splice::api::token::metadatav1::{
    AnyValue, ChoiceContext, Metadata,
};
use ledger_api::v2::value::Sum;
use std::collections::BTreeMap;

fn holding_view() -> HoldingView {
    HoldingView {
        owner: DamlParty::new("alice"),
        instrument_id: InstrumentId {
            admin: DamlParty::new("registry"),
            id: DamlText::new("USD"),
        },
        amount: DamlDecimal::new(12.5),
        lock: DamlOptional::new(Some(Lock {
            holders: DamlList::new(vec![DamlParty::new("bob")]),
            expires_at: DamlOptional::new(None),
            expires_after: DamlOptional::new(Some(RelTime {
                microseconds: DamlInt::new(1_000_000),
            })),
            context: DamlOptional::new(Some(DamlText::new("escrow"))),
        })),
        meta: Metadata {
            values: DamlTextMap::new(BTreeMap::from([("k".to_string(), DamlText::new("v"))])),
        },
    }
}

#[test]
fn record_round_trip_uses_daml_field_names() {
    let view = holding_view();
    let value = view.to_lapi_value();
    let Some(Sum::Record(rec)) = &value.sum else {
        panic!("expected a record");
    };
    let labels: Vec<&str> = rec.fields.iter().map(|f| f.label.as_str()).collect();
    assert_eq!(labels, ["owner", "instrumentId", "amount", "lock", "meta"]);
    assert_eq!(HoldingView::from_lapi_value(&value), Some(view));
}

#[test]
fn record_decodes_by_position_without_labels() {
    let view = holding_view();
    let mut value = view.to_lapi_value();
    if let Some(Sum::Record(rec)) = &mut value.sum {
        rec.fields.iter_mut().for_each(|f| f.label.clear());
    }
    assert_eq!(HoldingView::from_lapi_value(&value), Some(view));
}

#[test]
fn missing_optional_field_decodes_as_none() {
    let lock = Lock {
        holders: DamlList::new(vec![]),
        expires_at: DamlOptional::new(None),
        expires_after: DamlOptional::new(None),
        context: DamlOptional::new(None),
    };
    let mut value = lock.to_lapi_value();
    if let Some(Sum::Record(rec)) = &mut value.sum {
        rec.fields.retain(|f| f.label != "context");
    }
    assert_eq!(Lock::from_lapi_value(&value), Some(lock));
}

#[test]
fn variant_round_trip() {
    let ctx = ChoiceContext {
        values: DamlTextMap::new(BTreeMap::from([
            ("a".to_string(), AnyValue::AV_Text(DamlText::new("x"))),
            (
                "b".to_string(),
                AnyValue::AV_List(DamlList::new(vec![AnyValue::AV_Int(DamlInt::new(7))])),
            ),
        ])),
    };
    let value = ctx.to_lapi_value();
    assert_eq!(ChoiceContext::from_lapi_value(&value), Some(ctx));

    let Some(Sum::Variant(v)) = AnyValue::AV_Bool(DamlBool::new(true)).to_lapi_value().sum else {
        panic!("expected a variant");
    };
    assert_eq!(v.constructor, "AV_Bool");
}

#[test]
fn types_named_like_prelude_items_round_trip() {
    use generated_check::shadowing::shadowing::prelude::{Box, Option, Vec};
    let value = Box {
        label: Option {
            value: DamlOptional::new(Some(DamlInt::new(7))),
        },
        inner: Vec::Boxed(std::boxed::Box::new(Box {
            label: Option {
                value: DamlOptional::new(None),
            },
            inner: Vec::Empty,
        })),
    };
    let encoded = value.to_lapi_value();
    assert_eq!(Box::from_lapi_value(&encoded), Some(value));
}

#[test]
fn numeric_fields_decode_exactly() {
    // f64 can't hold this; daml-type-rep 0.2.1 decodes it without loss.
    let amount = "12345678901234567.0123456789";
    let mut view = holding_view();
    view.amount = amount.parse().unwrap();
    let decoded = HoldingView::from_lapi_value(&view.to_lapi_value()).unwrap();
    assert_eq!(decoded.amount.to_string(), amount);
}
