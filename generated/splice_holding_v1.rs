#[allow(non_snake_case, non_camel_case_types, unused_imports, dead_code)]
pub mod daml_stdlib_da_time_types {
    #[allow(non_snake_case, non_camel_case_types, unused_imports, dead_code)]
    pub mod da {
        #[allow(non_snake_case, non_camel_case_types, unused_imports, dead_code)]
        pub mod time {
            #[allow(non_snake_case, non_camel_case_types, unused_imports, dead_code)]
            pub mod types {
                use ::daml_codegen_runtime::daml_type_rep::built_in_types::*;
                use ::daml_codegen_runtime::daml_type_rep::lapi_access::LapiAccess as _;
                use ::daml_codegen_runtime::daml_type_rep::lapi_access::ToCreateArguments as _;
                #[derive(
                    Debug,
                    Clone,
                    PartialEq,
                    Eq,
                    PartialOrd,
                    Ord,
                    ::daml_codegen_runtime::serde::Serialize
                )]
                #[serde(crate = "::daml_codegen_runtime::serde")]
                pub struct RelTime {
                    pub microseconds: DamlInt,
                }
                impl ::daml_codegen_runtime::daml_type_rep::built_in_types::DamlValue
                for RelTime {}
                impl ::daml_codegen_runtime::daml_type_rep::lapi_access::LapiAccess
                for RelTime {
                    fn to_lapi_value(
                        &self,
                    ) -> ::daml_codegen_runtime::ledger_api::v2::Value {
                        ::daml_codegen_runtime::ledger_api::v2::Value {
                            sum: ::core::option::Option::Some(
                                ::daml_codegen_runtime::ledger_api::v2::value::Sum::Record(::daml_codegen_runtime::ledger_api::v2::Record {
                                    record_id: ::core::option::Option::None,
                                    fields: ::std::vec![
                                        ::daml_codegen_runtime::ledger_api::v2::RecordField { label
                                        : "microseconds".to_string(), value :
                                        ::core::option::Option::Some(::daml_codegen_runtime::daml_type_rep::lapi_access::LapiAccess::to_lapi_value(&
                                        self.microseconds)), },
                                    ],
                                }),
                            ),
                        }
                    }
                    #[allow(unused_variables)]
                    fn from_lapi_value(
                        value: &::daml_codegen_runtime::ledger_api::v2::Value,
                    ) -> ::core::option::Option<Self> {
                        let ::core::option::Option::Some(
                            ::daml_codegen_runtime::ledger_api::v2::value::Sum::Record(
                                rec,
                            ),
                        ) = &value.sum else {
                            return ::core::option::Option::None;
                        };
                        ::core::option::Option::Some(Self {
                            microseconds: {
                                let v = rec
                                    .fields
                                    .iter()
                                    .find(|f| f.label == "microseconds")
                                    .or_else(|| {
                                        rec.fields.get(0usize).filter(|f| f.label.is_empty())
                                    })
                                    .and_then(|f| f.value.as_ref())?;
                                <DamlInt as ::daml_codegen_runtime::daml_type_rep::lapi_access::LapiAccess>::from_lapi_value(
                                    v,
                                )?
                            },
                        })
                    }
                }
            }
        }
    }
}
#[allow(non_snake_case, non_camel_case_types, unused_imports, dead_code)]
pub mod ghc_stdlib_da_internal_template {
    #[allow(non_snake_case, non_camel_case_types, unused_imports, dead_code)]
    pub mod da {
        #[allow(non_snake_case, non_camel_case_types, unused_imports, dead_code)]
        pub mod internal {
            #[allow(non_snake_case, non_camel_case_types, unused_imports, dead_code)]
            pub mod template {
                use ::daml_codegen_runtime::daml_type_rep::built_in_types::*;
                use ::daml_codegen_runtime::daml_type_rep::lapi_access::LapiAccess as _;
                use ::daml_codegen_runtime::daml_type_rep::lapi_access::ToCreateArguments as _;
                #[derive(
                    Debug,
                    Clone,
                    PartialEq,
                    Eq,
                    PartialOrd,
                    Ord,
                    ::daml_codegen_runtime::serde::Serialize
                )]
                #[serde(crate = "::daml_codegen_runtime::serde")]
                pub struct Archive {}
                impl ::daml_codegen_runtime::daml_type_rep::built_in_types::DamlValue
                for Archive {}
                impl ::daml_codegen_runtime::daml_type_rep::lapi_access::LapiAccess
                for Archive {
                    fn to_lapi_value(
                        &self,
                    ) -> ::daml_codegen_runtime::ledger_api::v2::Value {
                        ::daml_codegen_runtime::ledger_api::v2::Value {
                            sum: ::core::option::Option::Some(
                                ::daml_codegen_runtime::ledger_api::v2::value::Sum::Record(::daml_codegen_runtime::ledger_api::v2::Record {
                                    record_id: ::core::option::Option::None,
                                    fields: ::std::vec![],
                                }),
                            ),
                        }
                    }
                    #[allow(unused_variables)]
                    fn from_lapi_value(
                        value: &::daml_codegen_runtime::ledger_api::v2::Value,
                    ) -> ::core::option::Option<Self> {
                        let ::core::option::Option::Some(
                            ::daml_codegen_runtime::ledger_api::v2::value::Sum::Record(
                                rec,
                            ),
                        ) = &value.sum else {
                            return ::core::option::Option::None;
                        };
                        ::core::option::Option::Some(Self {})
                    }
                }
            }
        }
    }
}
#[allow(non_snake_case, non_camel_case_types, unused_imports, dead_code)]
pub mod splice_api_token_holding_v1 {
    #[allow(non_snake_case, non_camel_case_types, unused_imports, dead_code)]
    pub mod splice {
        #[allow(non_snake_case, non_camel_case_types, unused_imports, dead_code)]
        pub mod api {
            #[allow(non_snake_case, non_camel_case_types, unused_imports, dead_code)]
            pub mod token {
                #[allow(non_snake_case, non_camel_case_types, unused_imports, dead_code)]
                pub mod holdingv1 {
                    use ::daml_codegen_runtime::daml_type_rep::built_in_types::*;
                    use ::daml_codegen_runtime::daml_type_rep::lapi_access::LapiAccess as _;
                    use ::daml_codegen_runtime::daml_type_rep::lapi_access::ToCreateArguments as _;
                    #[derive(
                        Debug,
                        Clone,
                        PartialEq,
                        Eq,
                        PartialOrd,
                        Ord,
                        ::daml_codegen_runtime::serde::Serialize
                    )]
                    #[serde(crate = "::daml_codegen_runtime::serde")]
                    pub struct HoldingView {
                        pub owner: DamlParty,
                        #[serde(rename = "instrumentId")]
                        pub instrument_id: InstrumentId,
                        pub amount: DamlDecimal,
                        pub lock: DamlOptional<Lock>,
                        pub meta: super::super::super::super::super::splice_api_token_metadata_v1::splice::api::token::metadatav1::Metadata,
                    }
                    impl ::daml_codegen_runtime::daml_type_rep::built_in_types::DamlValue
                    for HoldingView {}
                    impl ::daml_codegen_runtime::daml_type_rep::lapi_access::LapiAccess
                    for HoldingView {
                        fn to_lapi_value(
                            &self,
                        ) -> ::daml_codegen_runtime::ledger_api::v2::Value {
                            ::daml_codegen_runtime::ledger_api::v2::Value {
                                sum: ::core::option::Option::Some(
                                    ::daml_codegen_runtime::ledger_api::v2::value::Sum::Record(::daml_codegen_runtime::ledger_api::v2::Record {
                                        record_id: ::core::option::Option::None,
                                        fields: ::std::vec![
                                            ::daml_codegen_runtime::ledger_api::v2::RecordField { label
                                            : "owner".to_string(), value :
                                            ::core::option::Option::Some(::daml_codegen_runtime::daml_type_rep::lapi_access::LapiAccess::to_lapi_value(&
                                            self.owner)), },
                                            ::daml_codegen_runtime::ledger_api::v2::RecordField { label
                                            : "instrumentId".to_string(), value :
                                            ::core::option::Option::Some(::daml_codegen_runtime::daml_type_rep::lapi_access::LapiAccess::to_lapi_value(&
                                            self.instrument_id)), },
                                            ::daml_codegen_runtime::ledger_api::v2::RecordField { label
                                            : "amount".to_string(), value :
                                            ::core::option::Option::Some(::daml_codegen_runtime::daml_type_rep::lapi_access::LapiAccess::to_lapi_value(&
                                            self.amount)), },
                                            ::daml_codegen_runtime::ledger_api::v2::RecordField { label
                                            : "lock".to_string(), value :
                                            ::core::option::Option::Some(::daml_codegen_runtime::daml_type_rep::lapi_access::LapiAccess::to_lapi_value(&
                                            self.lock)), },
                                            ::daml_codegen_runtime::ledger_api::v2::RecordField { label
                                            : "meta".to_string(), value :
                                            ::core::option::Option::Some(::daml_codegen_runtime::daml_type_rep::lapi_access::LapiAccess::to_lapi_value(&
                                            self.meta)), },
                                        ],
                                    }),
                                ),
                            }
                        }
                        #[allow(unused_variables)]
                        fn from_lapi_value(
                            value: &::daml_codegen_runtime::ledger_api::v2::Value,
                        ) -> ::core::option::Option<Self> {
                            let ::core::option::Option::Some(
                                ::daml_codegen_runtime::ledger_api::v2::value::Sum::Record(
                                    rec,
                                ),
                            ) = &value.sum else {
                                return ::core::option::Option::None;
                            };
                            ::core::option::Option::Some(Self {
                                owner: {
                                    let v = rec
                                        .fields
                                        .iter()
                                        .find(|f| f.label == "owner")
                                        .or_else(|| {
                                            rec.fields.get(0usize).filter(|f| f.label.is_empty())
                                        })
                                        .and_then(|f| f.value.as_ref())?;
                                    <DamlParty as ::daml_codegen_runtime::daml_type_rep::lapi_access::LapiAccess>::from_lapi_value(
                                        v,
                                    )?
                                },
                                instrument_id: {
                                    let v = rec
                                        .fields
                                        .iter()
                                        .find(|f| f.label == "instrumentId")
                                        .or_else(|| {
                                            rec.fields.get(1usize).filter(|f| f.label.is_empty())
                                        })
                                        .and_then(|f| f.value.as_ref())?;
                                    <InstrumentId as ::daml_codegen_runtime::daml_type_rep::lapi_access::LapiAccess>::from_lapi_value(
                                        v,
                                    )?
                                },
                                amount: {
                                    let v = rec
                                        .fields
                                        .iter()
                                        .find(|f| f.label == "amount")
                                        .or_else(|| {
                                            rec.fields.get(2usize).filter(|f| f.label.is_empty())
                                        })
                                        .and_then(|f| f.value.as_ref())?;
                                    <DamlDecimal as ::daml_codegen_runtime::daml_type_rep::lapi_access::LapiAccess>::from_lapi_value(
                                        v,
                                    )?
                                },
                                lock: match rec
                                    .fields
                                    .iter()
                                    .find(|f| f.label == "lock")
                                    .or_else(|| {
                                        rec.fields.get(3usize).filter(|f| f.label.is_empty())
                                    })
                                    .and_then(|f| f.value.as_ref())
                                {
                                    ::core::option::Option::Some(v) => {
                                        <DamlOptional<
                                            Lock,
                                        > as ::daml_codegen_runtime::daml_type_rep::lapi_access::LapiAccess>::from_lapi_value(
                                            v,
                                        )?
                                    }
                                    ::core::option::Option::None => {
                                        ::daml_codegen_runtime::daml_type_rep::built_in_types::DamlOptional::new(
                                            ::core::option::Option::None,
                                        )
                                    }
                                },
                                meta: {
                                    let v = rec
                                        .fields
                                        .iter()
                                        .find(|f| f.label == "meta")
                                        .or_else(|| {
                                            rec.fields.get(4usize).filter(|f| f.label.is_empty())
                                        })
                                        .and_then(|f| f.value.as_ref())?;
                                    <super::super::super::super::super::splice_api_token_metadata_v1::splice::api::token::metadatav1::Metadata as ::daml_codegen_runtime::daml_type_rep::lapi_access::LapiAccess>::from_lapi_value(
                                        v,
                                    )?
                                },
                            })
                        }
                    }
                    #[derive(
                        Debug,
                        Clone,
                        PartialEq,
                        Eq,
                        PartialOrd,
                        Ord,
                        ::daml_codegen_runtime::serde::Serialize
                    )]
                    #[serde(crate = "::daml_codegen_runtime::serde")]
                    pub struct Lock {
                        pub holders: DamlList<DamlParty>,
                        #[serde(rename = "expiresAt")]
                        pub expires_at: DamlOptional<DamlTimestamp>,
                        #[serde(rename = "expiresAfter")]
                        pub expires_after: DamlOptional<
                            super::super::super::super::super::daml_stdlib_da_time_types::da::time::types::RelTime,
                        >,
                        pub context: DamlOptional<DamlText>,
                    }
                    impl ::daml_codegen_runtime::daml_type_rep::built_in_types::DamlValue
                    for Lock {}
                    impl ::daml_codegen_runtime::daml_type_rep::lapi_access::LapiAccess
                    for Lock {
                        fn to_lapi_value(
                            &self,
                        ) -> ::daml_codegen_runtime::ledger_api::v2::Value {
                            ::daml_codegen_runtime::ledger_api::v2::Value {
                                sum: ::core::option::Option::Some(
                                    ::daml_codegen_runtime::ledger_api::v2::value::Sum::Record(::daml_codegen_runtime::ledger_api::v2::Record {
                                        record_id: ::core::option::Option::None,
                                        fields: ::std::vec![
                                            ::daml_codegen_runtime::ledger_api::v2::RecordField { label
                                            : "holders".to_string(), value :
                                            ::core::option::Option::Some(::daml_codegen_runtime::daml_type_rep::lapi_access::LapiAccess::to_lapi_value(&
                                            self.holders)), },
                                            ::daml_codegen_runtime::ledger_api::v2::RecordField { label
                                            : "expiresAt".to_string(), value :
                                            ::core::option::Option::Some(::daml_codegen_runtime::daml_type_rep::lapi_access::LapiAccess::to_lapi_value(&
                                            self.expires_at)), },
                                            ::daml_codegen_runtime::ledger_api::v2::RecordField { label
                                            : "expiresAfter".to_string(), value :
                                            ::core::option::Option::Some(::daml_codegen_runtime::daml_type_rep::lapi_access::LapiAccess::to_lapi_value(&
                                            self.expires_after)), },
                                            ::daml_codegen_runtime::ledger_api::v2::RecordField { label
                                            : "context".to_string(), value :
                                            ::core::option::Option::Some(::daml_codegen_runtime::daml_type_rep::lapi_access::LapiAccess::to_lapi_value(&
                                            self.context)), },
                                        ],
                                    }),
                                ),
                            }
                        }
                        #[allow(unused_variables)]
                        fn from_lapi_value(
                            value: &::daml_codegen_runtime::ledger_api::v2::Value,
                        ) -> ::core::option::Option<Self> {
                            let ::core::option::Option::Some(
                                ::daml_codegen_runtime::ledger_api::v2::value::Sum::Record(
                                    rec,
                                ),
                            ) = &value.sum else {
                                return ::core::option::Option::None;
                            };
                            ::core::option::Option::Some(Self {
                                holders: {
                                    let v = rec
                                        .fields
                                        .iter()
                                        .find(|f| f.label == "holders")
                                        .or_else(|| {
                                            rec.fields.get(0usize).filter(|f| f.label.is_empty())
                                        })
                                        .and_then(|f| f.value.as_ref())?;
                                    <DamlList<
                                        DamlParty,
                                    > as ::daml_codegen_runtime::daml_type_rep::lapi_access::LapiAccess>::from_lapi_value(
                                        v,
                                    )?
                                },
                                expires_at: match rec
                                    .fields
                                    .iter()
                                    .find(|f| f.label == "expiresAt")
                                    .or_else(|| {
                                        rec.fields.get(1usize).filter(|f| f.label.is_empty())
                                    })
                                    .and_then(|f| f.value.as_ref())
                                {
                                    ::core::option::Option::Some(v) => {
                                        <DamlOptional<
                                            DamlTimestamp,
                                        > as ::daml_codegen_runtime::daml_type_rep::lapi_access::LapiAccess>::from_lapi_value(
                                            v,
                                        )?
                                    }
                                    ::core::option::Option::None => {
                                        ::daml_codegen_runtime::daml_type_rep::built_in_types::DamlOptional::new(
                                            ::core::option::Option::None,
                                        )
                                    }
                                },
                                expires_after: match rec
                                    .fields
                                    .iter()
                                    .find(|f| f.label == "expiresAfter")
                                    .or_else(|| {
                                        rec.fields.get(2usize).filter(|f| f.label.is_empty())
                                    })
                                    .and_then(|f| f.value.as_ref())
                                {
                                    ::core::option::Option::Some(v) => {
                                        <DamlOptional<
                                            super::super::super::super::super::daml_stdlib_da_time_types::da::time::types::RelTime,
                                        > as ::daml_codegen_runtime::daml_type_rep::lapi_access::LapiAccess>::from_lapi_value(
                                            v,
                                        )?
                                    }
                                    ::core::option::Option::None => {
                                        ::daml_codegen_runtime::daml_type_rep::built_in_types::DamlOptional::new(
                                            ::core::option::Option::None,
                                        )
                                    }
                                },
                                context: match rec
                                    .fields
                                    .iter()
                                    .find(|f| f.label == "context")
                                    .or_else(|| {
                                        rec.fields.get(3usize).filter(|f| f.label.is_empty())
                                    })
                                    .and_then(|f| f.value.as_ref())
                                {
                                    ::core::option::Option::Some(v) => {
                                        <DamlOptional<
                                            DamlText,
                                        > as ::daml_codegen_runtime::daml_type_rep::lapi_access::LapiAccess>::from_lapi_value(
                                            v,
                                        )?
                                    }
                                    ::core::option::Option::None => {
                                        ::daml_codegen_runtime::daml_type_rep::built_in_types::DamlOptional::new(
                                            ::core::option::Option::None,
                                        )
                                    }
                                },
                            })
                        }
                    }
                    #[derive(
                        Debug,
                        Clone,
                        PartialEq,
                        Eq,
                        PartialOrd,
                        Ord,
                        ::daml_codegen_runtime::serde::Serialize
                    )]
                    #[serde(crate = "::daml_codegen_runtime::serde")]
                    pub struct InstrumentId {
                        pub admin: DamlParty,
                        pub id: DamlText,
                    }
                    impl ::daml_codegen_runtime::daml_type_rep::built_in_types::DamlValue
                    for InstrumentId {}
                    impl ::daml_codegen_runtime::daml_type_rep::lapi_access::LapiAccess
                    for InstrumentId {
                        fn to_lapi_value(
                            &self,
                        ) -> ::daml_codegen_runtime::ledger_api::v2::Value {
                            ::daml_codegen_runtime::ledger_api::v2::Value {
                                sum: ::core::option::Option::Some(
                                    ::daml_codegen_runtime::ledger_api::v2::value::Sum::Record(::daml_codegen_runtime::ledger_api::v2::Record {
                                        record_id: ::core::option::Option::None,
                                        fields: ::std::vec![
                                            ::daml_codegen_runtime::ledger_api::v2::RecordField { label
                                            : "admin".to_string(), value :
                                            ::core::option::Option::Some(::daml_codegen_runtime::daml_type_rep::lapi_access::LapiAccess::to_lapi_value(&
                                            self.admin)), },
                                            ::daml_codegen_runtime::ledger_api::v2::RecordField { label
                                            : "id".to_string(), value :
                                            ::core::option::Option::Some(::daml_codegen_runtime::daml_type_rep::lapi_access::LapiAccess::to_lapi_value(&
                                            self.id)), },
                                        ],
                                    }),
                                ),
                            }
                        }
                        #[allow(unused_variables)]
                        fn from_lapi_value(
                            value: &::daml_codegen_runtime::ledger_api::v2::Value,
                        ) -> ::core::option::Option<Self> {
                            let ::core::option::Option::Some(
                                ::daml_codegen_runtime::ledger_api::v2::value::Sum::Record(
                                    rec,
                                ),
                            ) = &value.sum else {
                                return ::core::option::Option::None;
                            };
                            ::core::option::Option::Some(Self {
                                admin: {
                                    let v = rec
                                        .fields
                                        .iter()
                                        .find(|f| f.label == "admin")
                                        .or_else(|| {
                                            rec.fields.get(0usize).filter(|f| f.label.is_empty())
                                        })
                                        .and_then(|f| f.value.as_ref())?;
                                    <DamlParty as ::daml_codegen_runtime::daml_type_rep::lapi_access::LapiAccess>::from_lapi_value(
                                        v,
                                    )?
                                },
                                id: {
                                    let v = rec
                                        .fields
                                        .iter()
                                        .find(|f| f.label == "id")
                                        .or_else(|| {
                                            rec.fields.get(1usize).filter(|f| f.label.is_empty())
                                        })
                                        .and_then(|f| f.value.as_ref())?;
                                    <DamlText as ::daml_codegen_runtime::daml_type_rep::lapi_access::LapiAccess>::from_lapi_value(
                                        v,
                                    )?
                                },
                            })
                        }
                    }
                    ///The Daml interface `Holding`. It has no values: hold it as a `ContractId<Holding>` or read its view (`HoldingView`).
                    #[derive(
                        Debug,
                        Clone,
                        Copy,
                        PartialEq,
                        Eq,
                        PartialOrd,
                        Ord,
                        ::daml_codegen_runtime::serde::Serialize
                    )]
                    #[serde(crate = "::daml_codegen_runtime::serde")]
                    pub enum Holding {}
                    impl ::daml_codegen_runtime::HasTypeId for Holding {
                        const TYPE_ID: ::daml_codegen_runtime::TypeId = ::daml_codegen_runtime::TypeId {
                            package_id: "718a0f77e505a8de22f188bd4c87fe74101274e9d4cb1bfac7d09aec7158d35b",
                            package_name: "splice-api-token-holding-v1",
                            package_version: "1.0.0",
                            module_name: "Splice.Api.Token.HoldingV1",
                            entity_name: "Holding",
                        };
                    }
                    impl ::daml_codegen_runtime::Interface for Holding {
                        type View = HoldingView;
                    }
                    impl Holding {
                        ///The `Archive` choice (consuming).
                        #[allow(non_upper_case_globals)]
                        pub const CHOICE_Archive: ::daml_codegen_runtime::Choice<
                            Self,
                            super::super::super::super::super::ghc_stdlib_da_internal_template::da::internal::template::Archive,
                            DamlUnit,
                        > = ::daml_codegen_runtime::Choice::new("Archive", true);
                    }
                }
            }
        }
    }
}
#[allow(non_snake_case, non_camel_case_types, unused_imports, dead_code)]
pub mod splice_api_token_metadata_v1 {
    #[allow(non_snake_case, non_camel_case_types, unused_imports, dead_code)]
    pub mod splice {
        #[allow(non_snake_case, non_camel_case_types, unused_imports, dead_code)]
        pub mod api {
            #[allow(non_snake_case, non_camel_case_types, unused_imports, dead_code)]
            pub mod token {
                #[allow(non_snake_case, non_camel_case_types, unused_imports, dead_code)]
                pub mod metadatav1 {
                    use ::daml_codegen_runtime::daml_type_rep::built_in_types::*;
                    use ::daml_codegen_runtime::daml_type_rep::lapi_access::LapiAccess as _;
                    use ::daml_codegen_runtime::daml_type_rep::lapi_access::ToCreateArguments as _;
                    #[derive(
                        Debug,
                        Clone,
                        PartialEq,
                        Eq,
                        PartialOrd,
                        Ord,
                        ::daml_codegen_runtime::serde::Serialize
                    )]
                    #[serde(crate = "::daml_codegen_runtime::serde")]
                    pub struct ChoiceExecutionMetadata {
                        pub meta: Metadata,
                    }
                    impl ::daml_codegen_runtime::daml_type_rep::built_in_types::DamlValue
                    for ChoiceExecutionMetadata {}
                    impl ::daml_codegen_runtime::daml_type_rep::lapi_access::LapiAccess
                    for ChoiceExecutionMetadata {
                        fn to_lapi_value(
                            &self,
                        ) -> ::daml_codegen_runtime::ledger_api::v2::Value {
                            ::daml_codegen_runtime::ledger_api::v2::Value {
                                sum: ::core::option::Option::Some(
                                    ::daml_codegen_runtime::ledger_api::v2::value::Sum::Record(::daml_codegen_runtime::ledger_api::v2::Record {
                                        record_id: ::core::option::Option::None,
                                        fields: ::std::vec![
                                            ::daml_codegen_runtime::ledger_api::v2::RecordField { label
                                            : "meta".to_string(), value :
                                            ::core::option::Option::Some(::daml_codegen_runtime::daml_type_rep::lapi_access::LapiAccess::to_lapi_value(&
                                            self.meta)), },
                                        ],
                                    }),
                                ),
                            }
                        }
                        #[allow(unused_variables)]
                        fn from_lapi_value(
                            value: &::daml_codegen_runtime::ledger_api::v2::Value,
                        ) -> ::core::option::Option<Self> {
                            let ::core::option::Option::Some(
                                ::daml_codegen_runtime::ledger_api::v2::value::Sum::Record(
                                    rec,
                                ),
                            ) = &value.sum else {
                                return ::core::option::Option::None;
                            };
                            ::core::option::Option::Some(Self {
                                meta: {
                                    let v = rec
                                        .fields
                                        .iter()
                                        .find(|f| f.label == "meta")
                                        .or_else(|| {
                                            rec.fields.get(0usize).filter(|f| f.label.is_empty())
                                        })
                                        .and_then(|f| f.value.as_ref())?;
                                    <Metadata as ::daml_codegen_runtime::daml_type_rep::lapi_access::LapiAccess>::from_lapi_value(
                                        v,
                                    )?
                                },
                            })
                        }
                    }
                    #[derive(
                        Debug,
                        Clone,
                        PartialEq,
                        Eq,
                        PartialOrd,
                        Ord,
                        ::daml_codegen_runtime::serde::Serialize
                    )]
                    #[serde(crate = "::daml_codegen_runtime::serde")]
                    pub struct ExtraArgs {
                        pub context: ChoiceContext,
                        pub meta: Metadata,
                    }
                    impl ::daml_codegen_runtime::daml_type_rep::built_in_types::DamlValue
                    for ExtraArgs {}
                    impl ::daml_codegen_runtime::daml_type_rep::lapi_access::LapiAccess
                    for ExtraArgs {
                        fn to_lapi_value(
                            &self,
                        ) -> ::daml_codegen_runtime::ledger_api::v2::Value {
                            ::daml_codegen_runtime::ledger_api::v2::Value {
                                sum: ::core::option::Option::Some(
                                    ::daml_codegen_runtime::ledger_api::v2::value::Sum::Record(::daml_codegen_runtime::ledger_api::v2::Record {
                                        record_id: ::core::option::Option::None,
                                        fields: ::std::vec![
                                            ::daml_codegen_runtime::ledger_api::v2::RecordField { label
                                            : "context".to_string(), value :
                                            ::core::option::Option::Some(::daml_codegen_runtime::daml_type_rep::lapi_access::LapiAccess::to_lapi_value(&
                                            self.context)), },
                                            ::daml_codegen_runtime::ledger_api::v2::RecordField { label
                                            : "meta".to_string(), value :
                                            ::core::option::Option::Some(::daml_codegen_runtime::daml_type_rep::lapi_access::LapiAccess::to_lapi_value(&
                                            self.meta)), },
                                        ],
                                    }),
                                ),
                            }
                        }
                        #[allow(unused_variables)]
                        fn from_lapi_value(
                            value: &::daml_codegen_runtime::ledger_api::v2::Value,
                        ) -> ::core::option::Option<Self> {
                            let ::core::option::Option::Some(
                                ::daml_codegen_runtime::ledger_api::v2::value::Sum::Record(
                                    rec,
                                ),
                            ) = &value.sum else {
                                return ::core::option::Option::None;
                            };
                            ::core::option::Option::Some(Self {
                                context: {
                                    let v = rec
                                        .fields
                                        .iter()
                                        .find(|f| f.label == "context")
                                        .or_else(|| {
                                            rec.fields.get(0usize).filter(|f| f.label.is_empty())
                                        })
                                        .and_then(|f| f.value.as_ref())?;
                                    <ChoiceContext as ::daml_codegen_runtime::daml_type_rep::lapi_access::LapiAccess>::from_lapi_value(
                                        v,
                                    )?
                                },
                                meta: {
                                    let v = rec
                                        .fields
                                        .iter()
                                        .find(|f| f.label == "meta")
                                        .or_else(|| {
                                            rec.fields.get(1usize).filter(|f| f.label.is_empty())
                                        })
                                        .and_then(|f| f.value.as_ref())?;
                                    <Metadata as ::daml_codegen_runtime::daml_type_rep::lapi_access::LapiAccess>::from_lapi_value(
                                        v,
                                    )?
                                },
                            })
                        }
                    }
                    #[derive(
                        Debug,
                        Clone,
                        PartialEq,
                        Eq,
                        PartialOrd,
                        Ord,
                        ::daml_codegen_runtime::serde::Serialize
                    )]
                    #[serde(crate = "::daml_codegen_runtime::serde")]
                    pub struct Metadata {
                        pub values: DamlTextMap<DamlText>,
                    }
                    impl ::daml_codegen_runtime::daml_type_rep::built_in_types::DamlValue
                    for Metadata {}
                    impl ::daml_codegen_runtime::daml_type_rep::lapi_access::LapiAccess
                    for Metadata {
                        fn to_lapi_value(
                            &self,
                        ) -> ::daml_codegen_runtime::ledger_api::v2::Value {
                            ::daml_codegen_runtime::ledger_api::v2::Value {
                                sum: ::core::option::Option::Some(
                                    ::daml_codegen_runtime::ledger_api::v2::value::Sum::Record(::daml_codegen_runtime::ledger_api::v2::Record {
                                        record_id: ::core::option::Option::None,
                                        fields: ::std::vec![
                                            ::daml_codegen_runtime::ledger_api::v2::RecordField { label
                                            : "values".to_string(), value :
                                            ::core::option::Option::Some(::daml_codegen_runtime::daml_type_rep::lapi_access::LapiAccess::to_lapi_value(&
                                            self.values)), },
                                        ],
                                    }),
                                ),
                            }
                        }
                        #[allow(unused_variables)]
                        fn from_lapi_value(
                            value: &::daml_codegen_runtime::ledger_api::v2::Value,
                        ) -> ::core::option::Option<Self> {
                            let ::core::option::Option::Some(
                                ::daml_codegen_runtime::ledger_api::v2::value::Sum::Record(
                                    rec,
                                ),
                            ) = &value.sum else {
                                return ::core::option::Option::None;
                            };
                            ::core::option::Option::Some(Self {
                                values: {
                                    let v = rec
                                        .fields
                                        .iter()
                                        .find(|f| f.label == "values")
                                        .or_else(|| {
                                            rec.fields.get(0usize).filter(|f| f.label.is_empty())
                                        })
                                        .and_then(|f| f.value.as_ref())?;
                                    <DamlTextMap<
                                        DamlText,
                                    > as ::daml_codegen_runtime::daml_type_rep::lapi_access::LapiAccess>::from_lapi_value(
                                        v,
                                    )?
                                },
                            })
                        }
                    }
                    #[derive(
                        Debug,
                        Clone,
                        PartialEq,
                        Eq,
                        PartialOrd,
                        Ord,
                        ::daml_codegen_runtime::serde::Serialize
                    )]
                    #[serde(crate = "::daml_codegen_runtime::serde")]
                    pub struct ChoiceContext {
                        pub values: DamlTextMap<AnyValue>,
                    }
                    impl ::daml_codegen_runtime::daml_type_rep::built_in_types::DamlValue
                    for ChoiceContext {}
                    impl ::daml_codegen_runtime::daml_type_rep::lapi_access::LapiAccess
                    for ChoiceContext {
                        fn to_lapi_value(
                            &self,
                        ) -> ::daml_codegen_runtime::ledger_api::v2::Value {
                            ::daml_codegen_runtime::ledger_api::v2::Value {
                                sum: ::core::option::Option::Some(
                                    ::daml_codegen_runtime::ledger_api::v2::value::Sum::Record(::daml_codegen_runtime::ledger_api::v2::Record {
                                        record_id: ::core::option::Option::None,
                                        fields: ::std::vec![
                                            ::daml_codegen_runtime::ledger_api::v2::RecordField { label
                                            : "values".to_string(), value :
                                            ::core::option::Option::Some(::daml_codegen_runtime::daml_type_rep::lapi_access::LapiAccess::to_lapi_value(&
                                            self.values)), },
                                        ],
                                    }),
                                ),
                            }
                        }
                        #[allow(unused_variables)]
                        fn from_lapi_value(
                            value: &::daml_codegen_runtime::ledger_api::v2::Value,
                        ) -> ::core::option::Option<Self> {
                            let ::core::option::Option::Some(
                                ::daml_codegen_runtime::ledger_api::v2::value::Sum::Record(
                                    rec,
                                ),
                            ) = &value.sum else {
                                return ::core::option::Option::None;
                            };
                            ::core::option::Option::Some(Self {
                                values: {
                                    let v = rec
                                        .fields
                                        .iter()
                                        .find(|f| f.label == "values")
                                        .or_else(|| {
                                            rec.fields.get(0usize).filter(|f| f.label.is_empty())
                                        })
                                        .and_then(|f| f.value.as_ref())?;
                                    <DamlTextMap<
                                        AnyValue,
                                    > as ::daml_codegen_runtime::daml_type_rep::lapi_access::LapiAccess>::from_lapi_value(
                                        v,
                                    )?
                                },
                            })
                        }
                    }
                    #[derive(
                        Debug,
                        Clone,
                        PartialEq,
                        Eq,
                        PartialOrd,
                        Ord,
                        ::daml_codegen_runtime::serde::Serialize
                    )]
                    #[serde(crate = "::daml_codegen_runtime::serde")]
                    pub struct AnyContractView {}
                    impl ::daml_codegen_runtime::daml_type_rep::built_in_types::DamlValue
                    for AnyContractView {}
                    impl ::daml_codegen_runtime::daml_type_rep::lapi_access::LapiAccess
                    for AnyContractView {
                        fn to_lapi_value(
                            &self,
                        ) -> ::daml_codegen_runtime::ledger_api::v2::Value {
                            ::daml_codegen_runtime::ledger_api::v2::Value {
                                sum: ::core::option::Option::Some(
                                    ::daml_codegen_runtime::ledger_api::v2::value::Sum::Record(::daml_codegen_runtime::ledger_api::v2::Record {
                                        record_id: ::core::option::Option::None,
                                        fields: ::std::vec![],
                                    }),
                                ),
                            }
                        }
                        #[allow(unused_variables)]
                        fn from_lapi_value(
                            value: &::daml_codegen_runtime::ledger_api::v2::Value,
                        ) -> ::core::option::Option<Self> {
                            let ::core::option::Option::Some(
                                ::daml_codegen_runtime::ledger_api::v2::value::Sum::Record(
                                    rec,
                                ),
                            ) = &value.sum else {
                                return ::core::option::Option::None;
                            };
                            ::core::option::Option::Some(Self {})
                        }
                    }
                    #[derive(
                        Debug,
                        Clone,
                        PartialEq,
                        Eq,
                        PartialOrd,
                        Ord,
                        ::daml_codegen_runtime::serde::Serialize
                    )]
                    #[serde(crate = "::daml_codegen_runtime::serde")]
                    pub enum AnyValue {
                        AV_Text(DamlText),
                        AV_Int(DamlInt),
                        AV_Decimal(DamlDecimal),
                        AV_Bool(DamlBool),
                        AV_Date(DamlDate),
                        AV_Time(DamlTimestamp),
                        AV_RelTime(
                            super::super::super::super::super::daml_stdlib_da_time_types::da::time::types::RelTime,
                        ),
                        AV_Party(DamlParty),
                        AV_ContractId(::daml_codegen_runtime::ContractId<AnyContract>),
                        AV_List(DamlList<AnyValue>),
                        AV_Map(DamlTextMap<AnyValue>),
                    }
                    impl ::daml_codegen_runtime::daml_type_rep::built_in_types::DamlValue
                    for AnyValue {}
                    impl ::daml_codegen_runtime::daml_type_rep::lapi_access::LapiAccess
                    for AnyValue {
                        fn to_lapi_value(
                            &self,
                        ) -> ::daml_codegen_runtime::ledger_api::v2::Value {
                            let (
                                constructor,
                                value,
                            ): (&str, ::daml_codegen_runtime::ledger_api::v2::Value) = match self {
                                Self::AV_Text(payload) => {
                                    (
                                        "AV_Text",
                                        ::daml_codegen_runtime::daml_type_rep::lapi_access::LapiAccess::to_lapi_value(
                                            &*payload,
                                        ),
                                    )
                                }
                                Self::AV_Int(payload) => {
                                    (
                                        "AV_Int",
                                        ::daml_codegen_runtime::daml_type_rep::lapi_access::LapiAccess::to_lapi_value(
                                            &*payload,
                                        ),
                                    )
                                }
                                Self::AV_Decimal(payload) => {
                                    (
                                        "AV_Decimal",
                                        ::daml_codegen_runtime::daml_type_rep::lapi_access::LapiAccess::to_lapi_value(
                                            &*payload,
                                        ),
                                    )
                                }
                                Self::AV_Bool(payload) => {
                                    (
                                        "AV_Bool",
                                        ::daml_codegen_runtime::daml_type_rep::lapi_access::LapiAccess::to_lapi_value(
                                            &*payload,
                                        ),
                                    )
                                }
                                Self::AV_Date(payload) => {
                                    (
                                        "AV_Date",
                                        ::daml_codegen_runtime::daml_type_rep::lapi_access::LapiAccess::to_lapi_value(
                                            &*payload,
                                        ),
                                    )
                                }
                                Self::AV_Time(payload) => {
                                    (
                                        "AV_Time",
                                        ::daml_codegen_runtime::daml_type_rep::lapi_access::LapiAccess::to_lapi_value(
                                            &*payload,
                                        ),
                                    )
                                }
                                Self::AV_RelTime(payload) => {
                                    (
                                        "AV_RelTime",
                                        ::daml_codegen_runtime::daml_type_rep::lapi_access::LapiAccess::to_lapi_value(
                                            &*payload,
                                        ),
                                    )
                                }
                                Self::AV_Party(payload) => {
                                    (
                                        "AV_Party",
                                        ::daml_codegen_runtime::daml_type_rep::lapi_access::LapiAccess::to_lapi_value(
                                            &*payload,
                                        ),
                                    )
                                }
                                Self::AV_ContractId(payload) => {
                                    (
                                        "AV_ContractId",
                                        ::daml_codegen_runtime::daml_type_rep::lapi_access::LapiAccess::to_lapi_value(
                                            &*payload,
                                        ),
                                    )
                                }
                                Self::AV_List(payload) => {
                                    (
                                        "AV_List",
                                        ::daml_codegen_runtime::daml_type_rep::lapi_access::LapiAccess::to_lapi_value(
                                            &*payload,
                                        ),
                                    )
                                }
                                Self::AV_Map(payload) => {
                                    (
                                        "AV_Map",
                                        ::daml_codegen_runtime::daml_type_rep::lapi_access::LapiAccess::to_lapi_value(
                                            &*payload,
                                        ),
                                    )
                                }
                            };
                            ::daml_codegen_runtime::ledger_api::v2::Value {
                                sum: ::core::option::Option::Some(
                                    ::daml_codegen_runtime::ledger_api::v2::value::Sum::Variant(
                                        ::std::boxed::Box::new(::daml_codegen_runtime::ledger_api::v2::Variant {
                                            variant_id: ::core::option::Option::None,
                                            constructor: constructor.to_string(),
                                            value: ::core::option::Option::Some(
                                                ::std::boxed::Box::new(value),
                                            ),
                                        }),
                                    ),
                                ),
                            }
                        }
                        fn from_lapi_value(
                            value: &::daml_codegen_runtime::ledger_api::v2::Value,
                        ) -> ::core::option::Option<Self> {
                            let ::core::option::Option::Some(
                                ::daml_codegen_runtime::ledger_api::v2::value::Sum::Variant(
                                    var,
                                ),
                            ) = &value.sum else {
                                return ::core::option::Option::None;
                            };
                            match var.constructor.as_str() {
                                "AV_Text" => {
                                    let payload = var.value.as_deref()?;
                                    ::core::option::Option::Some(
                                        Self::AV_Text(
                                            <DamlText as ::daml_codegen_runtime::daml_type_rep::lapi_access::LapiAccess>::from_lapi_value(
                                                payload,
                                            )?,
                                        ),
                                    )
                                }
                                "AV_Int" => {
                                    let payload = var.value.as_deref()?;
                                    ::core::option::Option::Some(
                                        Self::AV_Int(
                                            <DamlInt as ::daml_codegen_runtime::daml_type_rep::lapi_access::LapiAccess>::from_lapi_value(
                                                payload,
                                            )?,
                                        ),
                                    )
                                }
                                "AV_Decimal" => {
                                    let payload = var.value.as_deref()?;
                                    ::core::option::Option::Some(
                                        Self::AV_Decimal(
                                            <DamlDecimal as ::daml_codegen_runtime::daml_type_rep::lapi_access::LapiAccess>::from_lapi_value(
                                                payload,
                                            )?,
                                        ),
                                    )
                                }
                                "AV_Bool" => {
                                    let payload = var.value.as_deref()?;
                                    ::core::option::Option::Some(
                                        Self::AV_Bool(
                                            <DamlBool as ::daml_codegen_runtime::daml_type_rep::lapi_access::LapiAccess>::from_lapi_value(
                                                payload,
                                            )?,
                                        ),
                                    )
                                }
                                "AV_Date" => {
                                    let payload = var.value.as_deref()?;
                                    ::core::option::Option::Some(
                                        Self::AV_Date(
                                            <DamlDate as ::daml_codegen_runtime::daml_type_rep::lapi_access::LapiAccess>::from_lapi_value(
                                                payload,
                                            )?,
                                        ),
                                    )
                                }
                                "AV_Time" => {
                                    let payload = var.value.as_deref()?;
                                    ::core::option::Option::Some(
                                        Self::AV_Time(
                                            <DamlTimestamp as ::daml_codegen_runtime::daml_type_rep::lapi_access::LapiAccess>::from_lapi_value(
                                                payload,
                                            )?,
                                        ),
                                    )
                                }
                                "AV_RelTime" => {
                                    let payload = var.value.as_deref()?;
                                    ::core::option::Option::Some(
                                        Self::AV_RelTime(
                                            <super::super::super::super::super::daml_stdlib_da_time_types::da::time::types::RelTime as ::daml_codegen_runtime::daml_type_rep::lapi_access::LapiAccess>::from_lapi_value(
                                                payload,
                                            )?,
                                        ),
                                    )
                                }
                                "AV_Party" => {
                                    let payload = var.value.as_deref()?;
                                    ::core::option::Option::Some(
                                        Self::AV_Party(
                                            <DamlParty as ::daml_codegen_runtime::daml_type_rep::lapi_access::LapiAccess>::from_lapi_value(
                                                payload,
                                            )?,
                                        ),
                                    )
                                }
                                "AV_ContractId" => {
                                    let payload = var.value.as_deref()?;
                                    ::core::option::Option::Some(
                                        Self::AV_ContractId(
                                            <::daml_codegen_runtime::ContractId<
                                                AnyContract,
                                            > as ::daml_codegen_runtime::daml_type_rep::lapi_access::LapiAccess>::from_lapi_value(
                                                payload,
                                            )?,
                                        ),
                                    )
                                }
                                "AV_List" => {
                                    let payload = var.value.as_deref()?;
                                    ::core::option::Option::Some(
                                        Self::AV_List(
                                            <DamlList<
                                                AnyValue,
                                            > as ::daml_codegen_runtime::daml_type_rep::lapi_access::LapiAccess>::from_lapi_value(
                                                payload,
                                            )?,
                                        ),
                                    )
                                }
                                "AV_Map" => {
                                    let payload = var.value.as_deref()?;
                                    ::core::option::Option::Some(
                                        Self::AV_Map(
                                            <DamlTextMap<
                                                AnyValue,
                                            > as ::daml_codegen_runtime::daml_type_rep::lapi_access::LapiAccess>::from_lapi_value(
                                                payload,
                                            )?,
                                        ),
                                    )
                                }
                                _ => ::core::option::Option::None,
                            }
                        }
                    }
                    pub type AnyContractId = ::daml_codegen_runtime::ContractId<
                        AnyContract,
                    >;
                    ///The Daml interface `AnyContract`. It has no values: hold it as a `ContractId<AnyContract>` or read its view (`AnyContractView`).
                    #[derive(
                        Debug,
                        Clone,
                        Copy,
                        PartialEq,
                        Eq,
                        PartialOrd,
                        Ord,
                        ::daml_codegen_runtime::serde::Serialize
                    )]
                    #[serde(crate = "::daml_codegen_runtime::serde")]
                    pub enum AnyContract {}
                    impl ::daml_codegen_runtime::HasTypeId for AnyContract {
                        const TYPE_ID: ::daml_codegen_runtime::TypeId = ::daml_codegen_runtime::TypeId {
                            package_id: "4ded6b668cb3b64f7a88a30874cd41c75829f5e064b3fbbadf41ec7e8363354f",
                            package_name: "splice-api-token-metadata-v1",
                            package_version: "1.0.0",
                            module_name: "Splice.Api.Token.MetadataV1",
                            entity_name: "AnyContract",
                        };
                    }
                    impl ::daml_codegen_runtime::Interface for AnyContract {
                        type View = AnyContractView;
                    }
                    impl AnyContract {
                        ///The `Archive` choice (consuming).
                        #[allow(non_upper_case_globals)]
                        pub const CHOICE_Archive: ::daml_codegen_runtime::Choice<
                            Self,
                            super::super::super::super::super::ghc_stdlib_da_internal_template::da::internal::template::Archive,
                            DamlUnit,
                        > = ::daml_codegen_runtime::Choice::new("Archive", true);
                    }
                }
            }
        }
    }
}
