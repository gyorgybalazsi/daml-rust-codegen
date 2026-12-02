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
pub mod splice_api_token_allocation_request_v1 {
    #[allow(non_snake_case, non_camel_case_types, unused_imports, dead_code)]
    pub mod splice {
        #[allow(non_snake_case, non_camel_case_types, unused_imports, dead_code)]
        pub mod api {
            #[allow(non_snake_case, non_camel_case_types, unused_imports, dead_code)]
            pub mod token {
                #[allow(non_snake_case, non_camel_case_types, unused_imports, dead_code)]
                pub mod allocationrequestv1 {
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
                    pub struct AllocationRequestView {
                        pub settlement: super::super::super::super::super::splice_api_token_allocation_v1::splice::api::token::allocationv1::SettlementInfo,
                        #[serde(rename = "transferLegs")]
                        pub transfer_legs: DamlTextMap<
                            super::super::super::super::super::splice_api_token_allocation_v1::splice::api::token::allocationv1::TransferLeg,
                        >,
                        pub meta: super::super::super::super::super::splice_api_token_metadata_v1::splice::api::token::metadatav1::Metadata,
                    }
                    impl ::daml_codegen_runtime::daml_type_rep::built_in_types::DamlValue
                    for AllocationRequestView {}
                    impl ::daml_codegen_runtime::daml_type_rep::lapi_access::LapiAccess
                    for AllocationRequestView {
                        fn to_lapi_value(
                            &self,
                        ) -> ::daml_codegen_runtime::ledger_api::v2::Value {
                            ::daml_codegen_runtime::ledger_api::v2::Value {
                                sum: ::core::option::Option::Some(
                                    ::daml_codegen_runtime::ledger_api::v2::value::Sum::Record(::daml_codegen_runtime::ledger_api::v2::Record {
                                        record_id: ::core::option::Option::None,
                                        fields: ::std::vec![
                                            ::daml_codegen_runtime::ledger_api::v2::RecordField { label
                                            : "settlement".to_string(), value :
                                            ::core::option::Option::Some(::daml_codegen_runtime::daml_type_rep::lapi_access::LapiAccess::to_lapi_value(&
                                            self.settlement)), },
                                            ::daml_codegen_runtime::ledger_api::v2::RecordField { label
                                            : "transferLegs".to_string(), value :
                                            ::core::option::Option::Some(::daml_codegen_runtime::daml_type_rep::lapi_access::LapiAccess::to_lapi_value(&
                                            self.transfer_legs)), },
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
                                settlement: {
                                    let v = rec
                                        .fields
                                        .iter()
                                        .find(|f| f.label == "settlement")
                                        .or_else(|| {
                                            rec.fields.get(0usize).filter(|f| f.label.is_empty())
                                        })
                                        .and_then(|f| f.value.as_ref())?;
                                    <super::super::super::super::super::splice_api_token_allocation_v1::splice::api::token::allocationv1::SettlementInfo as ::daml_codegen_runtime::daml_type_rep::lapi_access::LapiAccess>::from_lapi_value(
                                        v,
                                    )?
                                },
                                transfer_legs: {
                                    let v = rec
                                        .fields
                                        .iter()
                                        .find(|f| f.label == "transferLegs")
                                        .or_else(|| {
                                            rec.fields.get(1usize).filter(|f| f.label.is_empty())
                                        })
                                        .and_then(|f| f.value.as_ref())?;
                                    <DamlTextMap<
                                        super::super::super::super::super::splice_api_token_allocation_v1::splice::api::token::allocationv1::TransferLeg,
                                    > as ::daml_codegen_runtime::daml_type_rep::lapi_access::LapiAccess>::from_lapi_value(
                                        v,
                                    )?
                                },
                                meta: {
                                    let v = rec
                                        .fields
                                        .iter()
                                        .find(|f| f.label == "meta")
                                        .or_else(|| {
                                            rec.fields.get(2usize).filter(|f| f.label.is_empty())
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
                    pub struct AllocationRequest_Withdraw {
                        #[serde(rename = "extraArgs")]
                        pub extra_args: super::super::super::super::super::splice_api_token_metadata_v1::splice::api::token::metadatav1::ExtraArgs,
                    }
                    impl ::daml_codegen_runtime::daml_type_rep::built_in_types::DamlValue
                    for AllocationRequest_Withdraw {}
                    impl ::daml_codegen_runtime::daml_type_rep::lapi_access::LapiAccess
                    for AllocationRequest_Withdraw {
                        fn to_lapi_value(
                            &self,
                        ) -> ::daml_codegen_runtime::ledger_api::v2::Value {
                            ::daml_codegen_runtime::ledger_api::v2::Value {
                                sum: ::core::option::Option::Some(
                                    ::daml_codegen_runtime::ledger_api::v2::value::Sum::Record(::daml_codegen_runtime::ledger_api::v2::Record {
                                        record_id: ::core::option::Option::None,
                                        fields: ::std::vec![
                                            ::daml_codegen_runtime::ledger_api::v2::RecordField { label
                                            : "extraArgs".to_string(), value :
                                            ::core::option::Option::Some(::daml_codegen_runtime::daml_type_rep::lapi_access::LapiAccess::to_lapi_value(&
                                            self.extra_args)), },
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
                                extra_args: {
                                    let v = rec
                                        .fields
                                        .iter()
                                        .find(|f| f.label == "extraArgs")
                                        .or_else(|| {
                                            rec.fields.get(0usize).filter(|f| f.label.is_empty())
                                        })
                                        .and_then(|f| f.value.as_ref())?;
                                    <super::super::super::super::super::splice_api_token_metadata_v1::splice::api::token::metadatav1::ExtraArgs as ::daml_codegen_runtime::daml_type_rep::lapi_access::LapiAccess>::from_lapi_value(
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
                    pub struct AllocationRequest_Reject {
                        pub actor: DamlParty,
                        #[serde(rename = "extraArgs")]
                        pub extra_args: super::super::super::super::super::splice_api_token_metadata_v1::splice::api::token::metadatav1::ExtraArgs,
                    }
                    impl ::daml_codegen_runtime::daml_type_rep::built_in_types::DamlValue
                    for AllocationRequest_Reject {}
                    impl ::daml_codegen_runtime::daml_type_rep::lapi_access::LapiAccess
                    for AllocationRequest_Reject {
                        fn to_lapi_value(
                            &self,
                        ) -> ::daml_codegen_runtime::ledger_api::v2::Value {
                            ::daml_codegen_runtime::ledger_api::v2::Value {
                                sum: ::core::option::Option::Some(
                                    ::daml_codegen_runtime::ledger_api::v2::value::Sum::Record(::daml_codegen_runtime::ledger_api::v2::Record {
                                        record_id: ::core::option::Option::None,
                                        fields: ::std::vec![
                                            ::daml_codegen_runtime::ledger_api::v2::RecordField { label
                                            : "actor".to_string(), value :
                                            ::core::option::Option::Some(::daml_codegen_runtime::daml_type_rep::lapi_access::LapiAccess::to_lapi_value(&
                                            self.actor)), },
                                            ::daml_codegen_runtime::ledger_api::v2::RecordField { label
                                            : "extraArgs".to_string(), value :
                                            ::core::option::Option::Some(::daml_codegen_runtime::daml_type_rep::lapi_access::LapiAccess::to_lapi_value(&
                                            self.extra_args)), },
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
                                actor: {
                                    let v = rec
                                        .fields
                                        .iter()
                                        .find(|f| f.label == "actor")
                                        .or_else(|| {
                                            rec.fields.get(0usize).filter(|f| f.label.is_empty())
                                        })
                                        .and_then(|f| f.value.as_ref())?;
                                    <DamlParty as ::daml_codegen_runtime::daml_type_rep::lapi_access::LapiAccess>::from_lapi_value(
                                        v,
                                    )?
                                },
                                extra_args: {
                                    let v = rec
                                        .fields
                                        .iter()
                                        .find(|f| f.label == "extraArgs")
                                        .or_else(|| {
                                            rec.fields.get(1usize).filter(|f| f.label.is_empty())
                                        })
                                        .and_then(|f| f.value.as_ref())?;
                                    <super::super::super::super::super::splice_api_token_metadata_v1::splice::api::token::metadatav1::ExtraArgs as ::daml_codegen_runtime::daml_type_rep::lapi_access::LapiAccess>::from_lapi_value(
                                        v,
                                    )?
                                },
                            })
                        }
                    }
                    ///The Daml interface `AllocationRequest`. It has no values: hold it as a `ContractId<AllocationRequest>` or read its view (`AllocationRequestView`).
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
                    pub enum AllocationRequest {}
                    impl ::daml_codegen_runtime::HasTypeId for AllocationRequest {
                        const TYPE_ID: ::daml_codegen_runtime::TypeId = ::daml_codegen_runtime::TypeId {
                            package_id: "6fe848530b2404017c4a12874c956ad7d5c8a419ee9b040f96b5c13172d2e193",
                            package_name: "splice-api-token-allocation-request-v1",
                            package_version: "1.0.0",
                            module_name: "Splice.Api.Token.AllocationRequestV1",
                            entity_name: "AllocationRequest",
                        };
                    }
                    impl ::daml_codegen_runtime::Interface for AllocationRequest {
                        type View = AllocationRequestView;
                    }
                    impl AllocationRequest {
                        ///The `AllocationRequest_Reject` choice (consuming).
                        #[allow(non_upper_case_globals)]
                        pub const CHOICE_AllocationRequest_Reject: ::daml_codegen_runtime::Choice<
                            Self,
                            AllocationRequest_Reject,
                            super::super::super::super::super::splice_api_token_metadata_v1::splice::api::token::metadatav1::ChoiceExecutionMetadata,
                        > = ::daml_codegen_runtime::Choice::new(
                            "AllocationRequest_Reject",
                            true,
                        );
                        ///The `AllocationRequest_Withdraw` choice (consuming).
                        #[allow(non_upper_case_globals)]
                        pub const CHOICE_AllocationRequest_Withdraw: ::daml_codegen_runtime::Choice<
                            Self,
                            AllocationRequest_Withdraw,
                            super::super::super::super::super::splice_api_token_metadata_v1::splice::api::token::metadatav1::ChoiceExecutionMetadata,
                        > = ::daml_codegen_runtime::Choice::new(
                            "AllocationRequest_Withdraw",
                            true,
                        );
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
pub mod splice_api_token_allocation_v1 {
    #[allow(non_snake_case, non_camel_case_types, unused_imports, dead_code)]
    pub mod splice {
        #[allow(non_snake_case, non_camel_case_types, unused_imports, dead_code)]
        pub mod api {
            #[allow(non_snake_case, non_camel_case_types, unused_imports, dead_code)]
            pub mod token {
                #[allow(non_snake_case, non_camel_case_types, unused_imports, dead_code)]
                pub mod allocationv1 {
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
                    pub struct Allocation_WithdrawResult {
                        #[serde(rename = "senderHoldingCids")]
                        pub sender_holding_cids: DamlList<
                            ::daml_codegen_runtime::ContractId<
                                super::super::super::super::super::splice_api_token_holding_v1::splice::api::token::holdingv1::Holding,
                            >,
                        >,
                        pub meta: super::super::super::super::super::splice_api_token_metadata_v1::splice::api::token::metadatav1::Metadata,
                    }
                    impl ::daml_codegen_runtime::daml_type_rep::built_in_types::DamlValue
                    for Allocation_WithdrawResult {}
                    impl ::daml_codegen_runtime::daml_type_rep::lapi_access::LapiAccess
                    for Allocation_WithdrawResult {
                        fn to_lapi_value(
                            &self,
                        ) -> ::daml_codegen_runtime::ledger_api::v2::Value {
                            ::daml_codegen_runtime::ledger_api::v2::Value {
                                sum: ::core::option::Option::Some(
                                    ::daml_codegen_runtime::ledger_api::v2::value::Sum::Record(::daml_codegen_runtime::ledger_api::v2::Record {
                                        record_id: ::core::option::Option::None,
                                        fields: ::std::vec![
                                            ::daml_codegen_runtime::ledger_api::v2::RecordField { label
                                            : "senderHoldingCids".to_string(), value :
                                            ::core::option::Option::Some(::daml_codegen_runtime::daml_type_rep::lapi_access::LapiAccess::to_lapi_value(&
                                            self.sender_holding_cids)), },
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
                                sender_holding_cids: {
                                    let v = rec
                                        .fields
                                        .iter()
                                        .find(|f| f.label == "senderHoldingCids")
                                        .or_else(|| {
                                            rec.fields.get(0usize).filter(|f| f.label.is_empty())
                                        })
                                        .and_then(|f| f.value.as_ref())?;
                                    <DamlList<
                                        ::daml_codegen_runtime::ContractId<
                                            super::super::super::super::super::splice_api_token_holding_v1::splice::api::token::holdingv1::Holding,
                                        >,
                                    > as ::daml_codegen_runtime::daml_type_rep::lapi_access::LapiAccess>::from_lapi_value(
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
                    pub struct Allocation_CancelResult {
                        #[serde(rename = "senderHoldingCids")]
                        pub sender_holding_cids: DamlList<
                            ::daml_codegen_runtime::ContractId<
                                super::super::super::super::super::splice_api_token_holding_v1::splice::api::token::holdingv1::Holding,
                            >,
                        >,
                        pub meta: super::super::super::super::super::splice_api_token_metadata_v1::splice::api::token::metadatav1::Metadata,
                    }
                    impl ::daml_codegen_runtime::daml_type_rep::built_in_types::DamlValue
                    for Allocation_CancelResult {}
                    impl ::daml_codegen_runtime::daml_type_rep::lapi_access::LapiAccess
                    for Allocation_CancelResult {
                        fn to_lapi_value(
                            &self,
                        ) -> ::daml_codegen_runtime::ledger_api::v2::Value {
                            ::daml_codegen_runtime::ledger_api::v2::Value {
                                sum: ::core::option::Option::Some(
                                    ::daml_codegen_runtime::ledger_api::v2::value::Sum::Record(::daml_codegen_runtime::ledger_api::v2::Record {
                                        record_id: ::core::option::Option::None,
                                        fields: ::std::vec![
                                            ::daml_codegen_runtime::ledger_api::v2::RecordField { label
                                            : "senderHoldingCids".to_string(), value :
                                            ::core::option::Option::Some(::daml_codegen_runtime::daml_type_rep::lapi_access::LapiAccess::to_lapi_value(&
                                            self.sender_holding_cids)), },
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
                                sender_holding_cids: {
                                    let v = rec
                                        .fields
                                        .iter()
                                        .find(|f| f.label == "senderHoldingCids")
                                        .or_else(|| {
                                            rec.fields.get(0usize).filter(|f| f.label.is_empty())
                                        })
                                        .and_then(|f| f.value.as_ref())?;
                                    <DamlList<
                                        ::daml_codegen_runtime::ContractId<
                                            super::super::super::super::super::splice_api_token_holding_v1::splice::api::token::holdingv1::Holding,
                                        >,
                                    > as ::daml_codegen_runtime::daml_type_rep::lapi_access::LapiAccess>::from_lapi_value(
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
                    pub struct Allocation_ExecuteTransferResult {
                        #[serde(rename = "senderHoldingCids")]
                        pub sender_holding_cids: DamlList<
                            ::daml_codegen_runtime::ContractId<
                                super::super::super::super::super::splice_api_token_holding_v1::splice::api::token::holdingv1::Holding,
                            >,
                        >,
                        #[serde(rename = "receiverHoldingCids")]
                        pub receiver_holding_cids: DamlList<
                            ::daml_codegen_runtime::ContractId<
                                super::super::super::super::super::splice_api_token_holding_v1::splice::api::token::holdingv1::Holding,
                            >,
                        >,
                        pub meta: super::super::super::super::super::splice_api_token_metadata_v1::splice::api::token::metadatav1::Metadata,
                    }
                    impl ::daml_codegen_runtime::daml_type_rep::built_in_types::DamlValue
                    for Allocation_ExecuteTransferResult {}
                    impl ::daml_codegen_runtime::daml_type_rep::lapi_access::LapiAccess
                    for Allocation_ExecuteTransferResult {
                        fn to_lapi_value(
                            &self,
                        ) -> ::daml_codegen_runtime::ledger_api::v2::Value {
                            ::daml_codegen_runtime::ledger_api::v2::Value {
                                sum: ::core::option::Option::Some(
                                    ::daml_codegen_runtime::ledger_api::v2::value::Sum::Record(::daml_codegen_runtime::ledger_api::v2::Record {
                                        record_id: ::core::option::Option::None,
                                        fields: ::std::vec![
                                            ::daml_codegen_runtime::ledger_api::v2::RecordField { label
                                            : "senderHoldingCids".to_string(), value :
                                            ::core::option::Option::Some(::daml_codegen_runtime::daml_type_rep::lapi_access::LapiAccess::to_lapi_value(&
                                            self.sender_holding_cids)), },
                                            ::daml_codegen_runtime::ledger_api::v2::RecordField { label
                                            : "receiverHoldingCids".to_string(), value :
                                            ::core::option::Option::Some(::daml_codegen_runtime::daml_type_rep::lapi_access::LapiAccess::to_lapi_value(&
                                            self.receiver_holding_cids)), },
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
                                sender_holding_cids: {
                                    let v = rec
                                        .fields
                                        .iter()
                                        .find(|f| f.label == "senderHoldingCids")
                                        .or_else(|| {
                                            rec.fields.get(0usize).filter(|f| f.label.is_empty())
                                        })
                                        .and_then(|f| f.value.as_ref())?;
                                    <DamlList<
                                        ::daml_codegen_runtime::ContractId<
                                            super::super::super::super::super::splice_api_token_holding_v1::splice::api::token::holdingv1::Holding,
                                        >,
                                    > as ::daml_codegen_runtime::daml_type_rep::lapi_access::LapiAccess>::from_lapi_value(
                                        v,
                                    )?
                                },
                                receiver_holding_cids: {
                                    let v = rec
                                        .fields
                                        .iter()
                                        .find(|f| f.label == "receiverHoldingCids")
                                        .or_else(|| {
                                            rec.fields.get(1usize).filter(|f| f.label.is_empty())
                                        })
                                        .and_then(|f| f.value.as_ref())?;
                                    <DamlList<
                                        ::daml_codegen_runtime::ContractId<
                                            super::super::super::super::super::splice_api_token_holding_v1::splice::api::token::holdingv1::Holding,
                                        >,
                                    > as ::daml_codegen_runtime::daml_type_rep::lapi_access::LapiAccess>::from_lapi_value(
                                        v,
                                    )?
                                },
                                meta: {
                                    let v = rec
                                        .fields
                                        .iter()
                                        .find(|f| f.label == "meta")
                                        .or_else(|| {
                                            rec.fields.get(2usize).filter(|f| f.label.is_empty())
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
                    pub struct Allocation_Withdraw {
                        #[serde(rename = "extraArgs")]
                        pub extra_args: super::super::super::super::super::splice_api_token_metadata_v1::splice::api::token::metadatav1::ExtraArgs,
                    }
                    impl ::daml_codegen_runtime::daml_type_rep::built_in_types::DamlValue
                    for Allocation_Withdraw {}
                    impl ::daml_codegen_runtime::daml_type_rep::lapi_access::LapiAccess
                    for Allocation_Withdraw {
                        fn to_lapi_value(
                            &self,
                        ) -> ::daml_codegen_runtime::ledger_api::v2::Value {
                            ::daml_codegen_runtime::ledger_api::v2::Value {
                                sum: ::core::option::Option::Some(
                                    ::daml_codegen_runtime::ledger_api::v2::value::Sum::Record(::daml_codegen_runtime::ledger_api::v2::Record {
                                        record_id: ::core::option::Option::None,
                                        fields: ::std::vec![
                                            ::daml_codegen_runtime::ledger_api::v2::RecordField { label
                                            : "extraArgs".to_string(), value :
                                            ::core::option::Option::Some(::daml_codegen_runtime::daml_type_rep::lapi_access::LapiAccess::to_lapi_value(&
                                            self.extra_args)), },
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
                                extra_args: {
                                    let v = rec
                                        .fields
                                        .iter()
                                        .find(|f| f.label == "extraArgs")
                                        .or_else(|| {
                                            rec.fields.get(0usize).filter(|f| f.label.is_empty())
                                        })
                                        .and_then(|f| f.value.as_ref())?;
                                    <super::super::super::super::super::splice_api_token_metadata_v1::splice::api::token::metadatav1::ExtraArgs as ::daml_codegen_runtime::daml_type_rep::lapi_access::LapiAccess>::from_lapi_value(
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
                    pub struct Allocation_Cancel {
                        #[serde(rename = "extraArgs")]
                        pub extra_args: super::super::super::super::super::splice_api_token_metadata_v1::splice::api::token::metadatav1::ExtraArgs,
                    }
                    impl ::daml_codegen_runtime::daml_type_rep::built_in_types::DamlValue
                    for Allocation_Cancel {}
                    impl ::daml_codegen_runtime::daml_type_rep::lapi_access::LapiAccess
                    for Allocation_Cancel {
                        fn to_lapi_value(
                            &self,
                        ) -> ::daml_codegen_runtime::ledger_api::v2::Value {
                            ::daml_codegen_runtime::ledger_api::v2::Value {
                                sum: ::core::option::Option::Some(
                                    ::daml_codegen_runtime::ledger_api::v2::value::Sum::Record(::daml_codegen_runtime::ledger_api::v2::Record {
                                        record_id: ::core::option::Option::None,
                                        fields: ::std::vec![
                                            ::daml_codegen_runtime::ledger_api::v2::RecordField { label
                                            : "extraArgs".to_string(), value :
                                            ::core::option::Option::Some(::daml_codegen_runtime::daml_type_rep::lapi_access::LapiAccess::to_lapi_value(&
                                            self.extra_args)), },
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
                                extra_args: {
                                    let v = rec
                                        .fields
                                        .iter()
                                        .find(|f| f.label == "extraArgs")
                                        .or_else(|| {
                                            rec.fields.get(0usize).filter(|f| f.label.is_empty())
                                        })
                                        .and_then(|f| f.value.as_ref())?;
                                    <super::super::super::super::super::splice_api_token_metadata_v1::splice::api::token::metadatav1::ExtraArgs as ::daml_codegen_runtime::daml_type_rep::lapi_access::LapiAccess>::from_lapi_value(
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
                    pub struct Allocation_ExecuteTransfer {
                        #[serde(rename = "extraArgs")]
                        pub extra_args: super::super::super::super::super::splice_api_token_metadata_v1::splice::api::token::metadatav1::ExtraArgs,
                    }
                    impl ::daml_codegen_runtime::daml_type_rep::built_in_types::DamlValue
                    for Allocation_ExecuteTransfer {}
                    impl ::daml_codegen_runtime::daml_type_rep::lapi_access::LapiAccess
                    for Allocation_ExecuteTransfer {
                        fn to_lapi_value(
                            &self,
                        ) -> ::daml_codegen_runtime::ledger_api::v2::Value {
                            ::daml_codegen_runtime::ledger_api::v2::Value {
                                sum: ::core::option::Option::Some(
                                    ::daml_codegen_runtime::ledger_api::v2::value::Sum::Record(::daml_codegen_runtime::ledger_api::v2::Record {
                                        record_id: ::core::option::Option::None,
                                        fields: ::std::vec![
                                            ::daml_codegen_runtime::ledger_api::v2::RecordField { label
                                            : "extraArgs".to_string(), value :
                                            ::core::option::Option::Some(::daml_codegen_runtime::daml_type_rep::lapi_access::LapiAccess::to_lapi_value(&
                                            self.extra_args)), },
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
                                extra_args: {
                                    let v = rec
                                        .fields
                                        .iter()
                                        .find(|f| f.label == "extraArgs")
                                        .or_else(|| {
                                            rec.fields.get(0usize).filter(|f| f.label.is_empty())
                                        })
                                        .and_then(|f| f.value.as_ref())?;
                                    <super::super::super::super::super::splice_api_token_metadata_v1::splice::api::token::metadatav1::ExtraArgs as ::daml_codegen_runtime::daml_type_rep::lapi_access::LapiAccess>::from_lapi_value(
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
                    pub struct AllocationView {
                        pub allocation: AllocationSpecification,
                        #[serde(rename = "holdingCids")]
                        pub holding_cids: DamlList<
                            ::daml_codegen_runtime::ContractId<
                                super::super::super::super::super::splice_api_token_holding_v1::splice::api::token::holdingv1::Holding,
                            >,
                        >,
                        pub meta: super::super::super::super::super::splice_api_token_metadata_v1::splice::api::token::metadatav1::Metadata,
                    }
                    impl ::daml_codegen_runtime::daml_type_rep::built_in_types::DamlValue
                    for AllocationView {}
                    impl ::daml_codegen_runtime::daml_type_rep::lapi_access::LapiAccess
                    for AllocationView {
                        fn to_lapi_value(
                            &self,
                        ) -> ::daml_codegen_runtime::ledger_api::v2::Value {
                            ::daml_codegen_runtime::ledger_api::v2::Value {
                                sum: ::core::option::Option::Some(
                                    ::daml_codegen_runtime::ledger_api::v2::value::Sum::Record(::daml_codegen_runtime::ledger_api::v2::Record {
                                        record_id: ::core::option::Option::None,
                                        fields: ::std::vec![
                                            ::daml_codegen_runtime::ledger_api::v2::RecordField { label
                                            : "allocation".to_string(), value :
                                            ::core::option::Option::Some(::daml_codegen_runtime::daml_type_rep::lapi_access::LapiAccess::to_lapi_value(&
                                            self.allocation)), },
                                            ::daml_codegen_runtime::ledger_api::v2::RecordField { label
                                            : "holdingCids".to_string(), value :
                                            ::core::option::Option::Some(::daml_codegen_runtime::daml_type_rep::lapi_access::LapiAccess::to_lapi_value(&
                                            self.holding_cids)), },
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
                                allocation: {
                                    let v = rec
                                        .fields
                                        .iter()
                                        .find(|f| f.label == "allocation")
                                        .or_else(|| {
                                            rec.fields.get(0usize).filter(|f| f.label.is_empty())
                                        })
                                        .and_then(|f| f.value.as_ref())?;
                                    <AllocationSpecification as ::daml_codegen_runtime::daml_type_rep::lapi_access::LapiAccess>::from_lapi_value(
                                        v,
                                    )?
                                },
                                holding_cids: {
                                    let v = rec
                                        .fields
                                        .iter()
                                        .find(|f| f.label == "holdingCids")
                                        .or_else(|| {
                                            rec.fields.get(1usize).filter(|f| f.label.is_empty())
                                        })
                                        .and_then(|f| f.value.as_ref())?;
                                    <DamlList<
                                        ::daml_codegen_runtime::ContractId<
                                            super::super::super::super::super::splice_api_token_holding_v1::splice::api::token::holdingv1::Holding,
                                        >,
                                    > as ::daml_codegen_runtime::daml_type_rep::lapi_access::LapiAccess>::from_lapi_value(
                                        v,
                                    )?
                                },
                                meta: {
                                    let v = rec
                                        .fields
                                        .iter()
                                        .find(|f| f.label == "meta")
                                        .or_else(|| {
                                            rec.fields.get(2usize).filter(|f| f.label.is_empty())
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
                    pub struct AllocationSpecification {
                        pub settlement: SettlementInfo,
                        #[serde(rename = "transferLegId")]
                        pub transfer_leg_id: DamlText,
                        #[serde(rename = "transferLeg")]
                        pub transfer_leg: TransferLeg,
                    }
                    impl ::daml_codegen_runtime::daml_type_rep::built_in_types::DamlValue
                    for AllocationSpecification {}
                    impl ::daml_codegen_runtime::daml_type_rep::lapi_access::LapiAccess
                    for AllocationSpecification {
                        fn to_lapi_value(
                            &self,
                        ) -> ::daml_codegen_runtime::ledger_api::v2::Value {
                            ::daml_codegen_runtime::ledger_api::v2::Value {
                                sum: ::core::option::Option::Some(
                                    ::daml_codegen_runtime::ledger_api::v2::value::Sum::Record(::daml_codegen_runtime::ledger_api::v2::Record {
                                        record_id: ::core::option::Option::None,
                                        fields: ::std::vec![
                                            ::daml_codegen_runtime::ledger_api::v2::RecordField { label
                                            : "settlement".to_string(), value :
                                            ::core::option::Option::Some(::daml_codegen_runtime::daml_type_rep::lapi_access::LapiAccess::to_lapi_value(&
                                            self.settlement)), },
                                            ::daml_codegen_runtime::ledger_api::v2::RecordField { label
                                            : "transferLegId".to_string(), value :
                                            ::core::option::Option::Some(::daml_codegen_runtime::daml_type_rep::lapi_access::LapiAccess::to_lapi_value(&
                                            self.transfer_leg_id)), },
                                            ::daml_codegen_runtime::ledger_api::v2::RecordField { label
                                            : "transferLeg".to_string(), value :
                                            ::core::option::Option::Some(::daml_codegen_runtime::daml_type_rep::lapi_access::LapiAccess::to_lapi_value(&
                                            self.transfer_leg)), },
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
                                settlement: {
                                    let v = rec
                                        .fields
                                        .iter()
                                        .find(|f| f.label == "settlement")
                                        .or_else(|| {
                                            rec.fields.get(0usize).filter(|f| f.label.is_empty())
                                        })
                                        .and_then(|f| f.value.as_ref())?;
                                    <SettlementInfo as ::daml_codegen_runtime::daml_type_rep::lapi_access::LapiAccess>::from_lapi_value(
                                        v,
                                    )?
                                },
                                transfer_leg_id: {
                                    let v = rec
                                        .fields
                                        .iter()
                                        .find(|f| f.label == "transferLegId")
                                        .or_else(|| {
                                            rec.fields.get(1usize).filter(|f| f.label.is_empty())
                                        })
                                        .and_then(|f| f.value.as_ref())?;
                                    <DamlText as ::daml_codegen_runtime::daml_type_rep::lapi_access::LapiAccess>::from_lapi_value(
                                        v,
                                    )?
                                },
                                transfer_leg: {
                                    let v = rec
                                        .fields
                                        .iter()
                                        .find(|f| f.label == "transferLeg")
                                        .or_else(|| {
                                            rec.fields.get(2usize).filter(|f| f.label.is_empty())
                                        })
                                        .and_then(|f| f.value.as_ref())?;
                                    <TransferLeg as ::daml_codegen_runtime::daml_type_rep::lapi_access::LapiAccess>::from_lapi_value(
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
                    pub struct TransferLeg {
                        pub sender: DamlParty,
                        pub receiver: DamlParty,
                        pub amount: DamlDecimal,
                        #[serde(rename = "instrumentId")]
                        pub instrument_id: super::super::super::super::super::splice_api_token_holding_v1::splice::api::token::holdingv1::InstrumentId,
                        pub meta: super::super::super::super::super::splice_api_token_metadata_v1::splice::api::token::metadatav1::Metadata,
                    }
                    impl ::daml_codegen_runtime::daml_type_rep::built_in_types::DamlValue
                    for TransferLeg {}
                    impl ::daml_codegen_runtime::daml_type_rep::lapi_access::LapiAccess
                    for TransferLeg {
                        fn to_lapi_value(
                            &self,
                        ) -> ::daml_codegen_runtime::ledger_api::v2::Value {
                            ::daml_codegen_runtime::ledger_api::v2::Value {
                                sum: ::core::option::Option::Some(
                                    ::daml_codegen_runtime::ledger_api::v2::value::Sum::Record(::daml_codegen_runtime::ledger_api::v2::Record {
                                        record_id: ::core::option::Option::None,
                                        fields: ::std::vec![
                                            ::daml_codegen_runtime::ledger_api::v2::RecordField { label
                                            : "sender".to_string(), value :
                                            ::core::option::Option::Some(::daml_codegen_runtime::daml_type_rep::lapi_access::LapiAccess::to_lapi_value(&
                                            self.sender)), },
                                            ::daml_codegen_runtime::ledger_api::v2::RecordField { label
                                            : "receiver".to_string(), value :
                                            ::core::option::Option::Some(::daml_codegen_runtime::daml_type_rep::lapi_access::LapiAccess::to_lapi_value(&
                                            self.receiver)), },
                                            ::daml_codegen_runtime::ledger_api::v2::RecordField { label
                                            : "amount".to_string(), value :
                                            ::core::option::Option::Some(::daml_codegen_runtime::daml_type_rep::lapi_access::LapiAccess::to_lapi_value(&
                                            self.amount)), },
                                            ::daml_codegen_runtime::ledger_api::v2::RecordField { label
                                            : "instrumentId".to_string(), value :
                                            ::core::option::Option::Some(::daml_codegen_runtime::daml_type_rep::lapi_access::LapiAccess::to_lapi_value(&
                                            self.instrument_id)), },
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
                                sender: {
                                    let v = rec
                                        .fields
                                        .iter()
                                        .find(|f| f.label == "sender")
                                        .or_else(|| {
                                            rec.fields.get(0usize).filter(|f| f.label.is_empty())
                                        })
                                        .and_then(|f| f.value.as_ref())?;
                                    <DamlParty as ::daml_codegen_runtime::daml_type_rep::lapi_access::LapiAccess>::from_lapi_value(
                                        v,
                                    )?
                                },
                                receiver: {
                                    let v = rec
                                        .fields
                                        .iter()
                                        .find(|f| f.label == "receiver")
                                        .or_else(|| {
                                            rec.fields.get(1usize).filter(|f| f.label.is_empty())
                                        })
                                        .and_then(|f| f.value.as_ref())?;
                                    <DamlParty as ::daml_codegen_runtime::daml_type_rep::lapi_access::LapiAccess>::from_lapi_value(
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
                                instrument_id: {
                                    let v = rec
                                        .fields
                                        .iter()
                                        .find(|f| f.label == "instrumentId")
                                        .or_else(|| {
                                            rec.fields.get(3usize).filter(|f| f.label.is_empty())
                                        })
                                        .and_then(|f| f.value.as_ref())?;
                                    <super::super::super::super::super::splice_api_token_holding_v1::splice::api::token::holdingv1::InstrumentId as ::daml_codegen_runtime::daml_type_rep::lapi_access::LapiAccess>::from_lapi_value(
                                        v,
                                    )?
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
                    pub struct SettlementInfo {
                        pub executor: DamlParty,
                        #[serde(rename = "settlementRef")]
                        pub settlement_ref: Reference,
                        #[serde(rename = "requestedAt")]
                        pub requested_at: DamlTimestamp,
                        #[serde(rename = "allocateBefore")]
                        pub allocate_before: DamlTimestamp,
                        #[serde(rename = "settleBefore")]
                        pub settle_before: DamlTimestamp,
                        pub meta: super::super::super::super::super::splice_api_token_metadata_v1::splice::api::token::metadatav1::Metadata,
                    }
                    impl ::daml_codegen_runtime::daml_type_rep::built_in_types::DamlValue
                    for SettlementInfo {}
                    impl ::daml_codegen_runtime::daml_type_rep::lapi_access::LapiAccess
                    for SettlementInfo {
                        fn to_lapi_value(
                            &self,
                        ) -> ::daml_codegen_runtime::ledger_api::v2::Value {
                            ::daml_codegen_runtime::ledger_api::v2::Value {
                                sum: ::core::option::Option::Some(
                                    ::daml_codegen_runtime::ledger_api::v2::value::Sum::Record(::daml_codegen_runtime::ledger_api::v2::Record {
                                        record_id: ::core::option::Option::None,
                                        fields: ::std::vec![
                                            ::daml_codegen_runtime::ledger_api::v2::RecordField { label
                                            : "executor".to_string(), value :
                                            ::core::option::Option::Some(::daml_codegen_runtime::daml_type_rep::lapi_access::LapiAccess::to_lapi_value(&
                                            self.executor)), },
                                            ::daml_codegen_runtime::ledger_api::v2::RecordField { label
                                            : "settlementRef".to_string(), value :
                                            ::core::option::Option::Some(::daml_codegen_runtime::daml_type_rep::lapi_access::LapiAccess::to_lapi_value(&
                                            self.settlement_ref)), },
                                            ::daml_codegen_runtime::ledger_api::v2::RecordField { label
                                            : "requestedAt".to_string(), value :
                                            ::core::option::Option::Some(::daml_codegen_runtime::daml_type_rep::lapi_access::LapiAccess::to_lapi_value(&
                                            self.requested_at)), },
                                            ::daml_codegen_runtime::ledger_api::v2::RecordField { label
                                            : "allocateBefore".to_string(), value :
                                            ::core::option::Option::Some(::daml_codegen_runtime::daml_type_rep::lapi_access::LapiAccess::to_lapi_value(&
                                            self.allocate_before)), },
                                            ::daml_codegen_runtime::ledger_api::v2::RecordField { label
                                            : "settleBefore".to_string(), value :
                                            ::core::option::Option::Some(::daml_codegen_runtime::daml_type_rep::lapi_access::LapiAccess::to_lapi_value(&
                                            self.settle_before)), },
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
                                executor: {
                                    let v = rec
                                        .fields
                                        .iter()
                                        .find(|f| f.label == "executor")
                                        .or_else(|| {
                                            rec.fields.get(0usize).filter(|f| f.label.is_empty())
                                        })
                                        .and_then(|f| f.value.as_ref())?;
                                    <DamlParty as ::daml_codegen_runtime::daml_type_rep::lapi_access::LapiAccess>::from_lapi_value(
                                        v,
                                    )?
                                },
                                settlement_ref: {
                                    let v = rec
                                        .fields
                                        .iter()
                                        .find(|f| f.label == "settlementRef")
                                        .or_else(|| {
                                            rec.fields.get(1usize).filter(|f| f.label.is_empty())
                                        })
                                        .and_then(|f| f.value.as_ref())?;
                                    <Reference as ::daml_codegen_runtime::daml_type_rep::lapi_access::LapiAccess>::from_lapi_value(
                                        v,
                                    )?
                                },
                                requested_at: {
                                    let v = rec
                                        .fields
                                        .iter()
                                        .find(|f| f.label == "requestedAt")
                                        .or_else(|| {
                                            rec.fields.get(2usize).filter(|f| f.label.is_empty())
                                        })
                                        .and_then(|f| f.value.as_ref())?;
                                    <DamlTimestamp as ::daml_codegen_runtime::daml_type_rep::lapi_access::LapiAccess>::from_lapi_value(
                                        v,
                                    )?
                                },
                                allocate_before: {
                                    let v = rec
                                        .fields
                                        .iter()
                                        .find(|f| f.label == "allocateBefore")
                                        .or_else(|| {
                                            rec.fields.get(3usize).filter(|f| f.label.is_empty())
                                        })
                                        .and_then(|f| f.value.as_ref())?;
                                    <DamlTimestamp as ::daml_codegen_runtime::daml_type_rep::lapi_access::LapiAccess>::from_lapi_value(
                                        v,
                                    )?
                                },
                                settle_before: {
                                    let v = rec
                                        .fields
                                        .iter()
                                        .find(|f| f.label == "settleBefore")
                                        .or_else(|| {
                                            rec.fields.get(4usize).filter(|f| f.label.is_empty())
                                        })
                                        .and_then(|f| f.value.as_ref())?;
                                    <DamlTimestamp as ::daml_codegen_runtime::daml_type_rep::lapi_access::LapiAccess>::from_lapi_value(
                                        v,
                                    )?
                                },
                                meta: {
                                    let v = rec
                                        .fields
                                        .iter()
                                        .find(|f| f.label == "meta")
                                        .or_else(|| {
                                            rec.fields.get(5usize).filter(|f| f.label.is_empty())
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
                    pub struct Reference {
                        pub id: DamlText,
                        pub cid: DamlOptional<
                            ::daml_codegen_runtime::ContractId<
                                super::super::super::super::super::splice_api_token_metadata_v1::splice::api::token::metadatav1::AnyContract,
                            >,
                        >,
                    }
                    impl ::daml_codegen_runtime::daml_type_rep::built_in_types::DamlValue
                    for Reference {}
                    impl ::daml_codegen_runtime::daml_type_rep::lapi_access::LapiAccess
                    for Reference {
                        fn to_lapi_value(
                            &self,
                        ) -> ::daml_codegen_runtime::ledger_api::v2::Value {
                            ::daml_codegen_runtime::ledger_api::v2::Value {
                                sum: ::core::option::Option::Some(
                                    ::daml_codegen_runtime::ledger_api::v2::value::Sum::Record(::daml_codegen_runtime::ledger_api::v2::Record {
                                        record_id: ::core::option::Option::None,
                                        fields: ::std::vec![
                                            ::daml_codegen_runtime::ledger_api::v2::RecordField { label
                                            : "id".to_string(), value :
                                            ::core::option::Option::Some(::daml_codegen_runtime::daml_type_rep::lapi_access::LapiAccess::to_lapi_value(&
                                            self.id)), },
                                            ::daml_codegen_runtime::ledger_api::v2::RecordField { label
                                            : "cid".to_string(), value :
                                            ::core::option::Option::Some(::daml_codegen_runtime::daml_type_rep::lapi_access::LapiAccess::to_lapi_value(&
                                            self.cid)), },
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
                                id: {
                                    let v = rec
                                        .fields
                                        .iter()
                                        .find(|f| f.label == "id")
                                        .or_else(|| {
                                            rec.fields.get(0usize).filter(|f| f.label.is_empty())
                                        })
                                        .and_then(|f| f.value.as_ref())?;
                                    <DamlText as ::daml_codegen_runtime::daml_type_rep::lapi_access::LapiAccess>::from_lapi_value(
                                        v,
                                    )?
                                },
                                cid: match rec
                                    .fields
                                    .iter()
                                    .find(|f| f.label == "cid")
                                    .or_else(|| {
                                        rec.fields.get(1usize).filter(|f| f.label.is_empty())
                                    })
                                    .and_then(|f| f.value.as_ref())
                                {
                                    ::core::option::Option::Some(v) => {
                                        <DamlOptional<
                                            ::daml_codegen_runtime::ContractId<
                                                super::super::super::super::super::splice_api_token_metadata_v1::splice::api::token::metadatav1::AnyContract,
                                            >,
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
                    ///The Daml interface `Allocation`. It has no values: hold it as a `ContractId<Allocation>` or read its view (`AllocationView`).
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
                    pub enum Allocation {}
                    impl ::daml_codegen_runtime::HasTypeId for Allocation {
                        const TYPE_ID: ::daml_codegen_runtime::TypeId = ::daml_codegen_runtime::TypeId {
                            package_id: "93c942ae2b4c2ba674fb152fe38473c507bda4e82b4e4c5da55a552a9d8cce1d",
                            package_name: "splice-api-token-allocation-v1",
                            package_version: "1.0.0",
                            module_name: "Splice.Api.Token.AllocationV1",
                            entity_name: "Allocation",
                        };
                    }
                    impl ::daml_codegen_runtime::Interface for Allocation {
                        type View = AllocationView;
                    }
                    impl Allocation {
                        ///The `Allocation_Cancel` choice (consuming).
                        #[allow(non_upper_case_globals)]
                        pub const CHOICE_Allocation_Cancel: ::daml_codegen_runtime::Choice<
                            Self,
                            Allocation_Cancel,
                            Allocation_CancelResult,
                        > = ::daml_codegen_runtime::Choice::new(
                            "Allocation_Cancel",
                            true,
                        );
                        ///The `Allocation_ExecuteTransfer` choice (consuming).
                        #[allow(non_upper_case_globals)]
                        pub const CHOICE_Allocation_ExecuteTransfer: ::daml_codegen_runtime::Choice<
                            Self,
                            Allocation_ExecuteTransfer,
                            Allocation_ExecuteTransferResult,
                        > = ::daml_codegen_runtime::Choice::new(
                            "Allocation_ExecuteTransfer",
                            true,
                        );
                        ///The `Allocation_Withdraw` choice (consuming).
                        #[allow(non_upper_case_globals)]
                        pub const CHOICE_Allocation_Withdraw: ::daml_codegen_runtime::Choice<
                            Self,
                            Allocation_Withdraw,
                            Allocation_WithdrawResult,
                        > = ::daml_codegen_runtime::Choice::new(
                            "Allocation_Withdraw",
                            true,
                        );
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
#[allow(non_snake_case, non_camel_case_types, unused_imports, dead_code)]
pub mod splice_token_test_dummy_holding {
    #[allow(non_snake_case, non_camel_case_types, unused_imports, dead_code)]
    pub mod splice {
        #[allow(non_snake_case, non_camel_case_types, unused_imports, dead_code)]
        pub mod api {
            #[allow(non_snake_case, non_camel_case_types, unused_imports, dead_code)]
            pub mod token {
                #[allow(non_snake_case, non_camel_case_types, unused_imports, dead_code)]
                pub mod test {
                    #[allow(
                        non_snake_case,
                        non_camel_case_types,
                        unused_imports,
                        dead_code
                    )]
                    pub mod dummyholding {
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
                        pub struct DummyHolding {
                            pub owner: DamlParty,
                            pub issuer: DamlParty,
                            pub amount: DamlDecimal,
                        }
                        impl ::daml_codegen_runtime::daml_type_rep::built_in_types::DamlValue
                        for DummyHolding {}
                        impl ::daml_codegen_runtime::daml_type_rep::lapi_access::LapiAccess
                        for DummyHolding {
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
                                                : "issuer".to_string(), value :
                                                ::core::option::Option::Some(::daml_codegen_runtime::daml_type_rep::lapi_access::LapiAccess::to_lapi_value(&
                                                self.issuer)), },
                                                ::daml_codegen_runtime::ledger_api::v2::RecordField { label
                                                : "amount".to_string(), value :
                                                ::core::option::Option::Some(::daml_codegen_runtime::daml_type_rep::lapi_access::LapiAccess::to_lapi_value(&
                                                self.amount)), },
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
                                    issuer: {
                                        let v = rec
                                            .fields
                                            .iter()
                                            .find(|f| f.label == "issuer")
                                            .or_else(|| {
                                                rec.fields.get(1usize).filter(|f| f.label.is_empty())
                                            })
                                            .and_then(|f| f.value.as_ref())?;
                                        <DamlParty as ::daml_codegen_runtime::daml_type_rep::lapi_access::LapiAccess>::from_lapi_value(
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
                                })
                            }
                        }
                        impl ::daml_codegen_runtime::daml_type_rep::lapi_access::ToCreateArguments
                        for DummyHolding {
                            fn to_create_arguments(
                                &self,
                            ) -> ::daml_codegen_runtime::ledger_api::v2::Record {
                                ::daml_codegen_runtime::ledger_api::v2::Record {
                                    record_id: ::core::option::Option::None,
                                    fields: ::std::vec![
                                        ::daml_codegen_runtime::ledger_api::v2::RecordField { label
                                        : "owner".to_string(), value :
                                        ::core::option::Option::Some(::daml_codegen_runtime::daml_type_rep::lapi_access::LapiAccess::to_lapi_value(&
                                        self.owner)), },
                                        ::daml_codegen_runtime::ledger_api::v2::RecordField { label
                                        : "issuer".to_string(), value :
                                        ::core::option::Option::Some(::daml_codegen_runtime::daml_type_rep::lapi_access::LapiAccess::to_lapi_value(&
                                        self.issuer)), },
                                        ::daml_codegen_runtime::ledger_api::v2::RecordField { label
                                        : "amount".to_string(), value :
                                        ::core::option::Option::Some(::daml_codegen_runtime::daml_type_rep::lapi_access::LapiAccess::to_lapi_value(&
                                        self.amount)), },
                                    ],
                                }
                            }
                        }
                        impl ::daml_codegen_runtime::HasTypeId for DummyHolding {
                            const TYPE_ID: ::daml_codegen_runtime::TypeId = ::daml_codegen_runtime::TypeId {
                                package_id: "63f054c51dd2199c1711e9c7962a6dba43a9b71a6a21b05e482d8a5099e02eb2",
                                package_name: "splice-token-test-dummy-holding",
                                package_version: "0.0.6",
                                module_name: "Splice.Api.Token.Test.DummyHolding",
                                entity_name: "DummyHolding",
                            };
                        }
                        impl ::daml_codegen_runtime::Template for DummyHolding {}
                        impl DummyHolding {
                            ///The `Archive` choice (consuming).
                            #[allow(non_upper_case_globals)]
                            pub const CHOICE_Archive: ::daml_codegen_runtime::Choice<
                                Self,
                                super::super::super::super::super::super::ghc_stdlib_da_internal_template::da::internal::template::Archive,
                                DamlUnit,
                            > = ::daml_codegen_runtime::Choice::new("Archive", true);
                        }
                        impl ::daml_codegen_runtime::Implements<
                            super::super::super::super::super::super::splice_api_token_holding_v1::splice::api::token::holdingv1::Holding,
                        > for DummyHolding {}
                    }
                    #[allow(
                        non_snake_case,
                        non_camel_case_types,
                        unused_imports,
                        dead_code
                    )]
                    pub mod dummytwointerfaces {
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
                        pub struct DummyTwoInterfaces {
                            pub owner: DamlParty,
                            pub issuer: DamlParty,
                            pub amount: DamlDecimal,
                            pub date: DamlTimestamp,
                        }
                        impl ::daml_codegen_runtime::daml_type_rep::built_in_types::DamlValue
                        for DummyTwoInterfaces {}
                        impl ::daml_codegen_runtime::daml_type_rep::lapi_access::LapiAccess
                        for DummyTwoInterfaces {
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
                                                : "issuer".to_string(), value :
                                                ::core::option::Option::Some(::daml_codegen_runtime::daml_type_rep::lapi_access::LapiAccess::to_lapi_value(&
                                                self.issuer)), },
                                                ::daml_codegen_runtime::ledger_api::v2::RecordField { label
                                                : "amount".to_string(), value :
                                                ::core::option::Option::Some(::daml_codegen_runtime::daml_type_rep::lapi_access::LapiAccess::to_lapi_value(&
                                                self.amount)), },
                                                ::daml_codegen_runtime::ledger_api::v2::RecordField { label
                                                : "date".to_string(), value :
                                                ::core::option::Option::Some(::daml_codegen_runtime::daml_type_rep::lapi_access::LapiAccess::to_lapi_value(&
                                                self.date)), },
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
                                    issuer: {
                                        let v = rec
                                            .fields
                                            .iter()
                                            .find(|f| f.label == "issuer")
                                            .or_else(|| {
                                                rec.fields.get(1usize).filter(|f| f.label.is_empty())
                                            })
                                            .and_then(|f| f.value.as_ref())?;
                                        <DamlParty as ::daml_codegen_runtime::daml_type_rep::lapi_access::LapiAccess>::from_lapi_value(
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
                                    date: {
                                        let v = rec
                                            .fields
                                            .iter()
                                            .find(|f| f.label == "date")
                                            .or_else(|| {
                                                rec.fields.get(3usize).filter(|f| f.label.is_empty())
                                            })
                                            .and_then(|f| f.value.as_ref())?;
                                        <DamlTimestamp as ::daml_codegen_runtime::daml_type_rep::lapi_access::LapiAccess>::from_lapi_value(
                                            v,
                                        )?
                                    },
                                })
                            }
                        }
                        impl ::daml_codegen_runtime::daml_type_rep::lapi_access::ToCreateArguments
                        for DummyTwoInterfaces {
                            fn to_create_arguments(
                                &self,
                            ) -> ::daml_codegen_runtime::ledger_api::v2::Record {
                                ::daml_codegen_runtime::ledger_api::v2::Record {
                                    record_id: ::core::option::Option::None,
                                    fields: ::std::vec![
                                        ::daml_codegen_runtime::ledger_api::v2::RecordField { label
                                        : "owner".to_string(), value :
                                        ::core::option::Option::Some(::daml_codegen_runtime::daml_type_rep::lapi_access::LapiAccess::to_lapi_value(&
                                        self.owner)), },
                                        ::daml_codegen_runtime::ledger_api::v2::RecordField { label
                                        : "issuer".to_string(), value :
                                        ::core::option::Option::Some(::daml_codegen_runtime::daml_type_rep::lapi_access::LapiAccess::to_lapi_value(&
                                        self.issuer)), },
                                        ::daml_codegen_runtime::ledger_api::v2::RecordField { label
                                        : "amount".to_string(), value :
                                        ::core::option::Option::Some(::daml_codegen_runtime::daml_type_rep::lapi_access::LapiAccess::to_lapi_value(&
                                        self.amount)), },
                                        ::daml_codegen_runtime::ledger_api::v2::RecordField { label
                                        : "date".to_string(), value :
                                        ::core::option::Option::Some(::daml_codegen_runtime::daml_type_rep::lapi_access::LapiAccess::to_lapi_value(&
                                        self.date)), },
                                    ],
                                }
                            }
                        }
                        impl ::daml_codegen_runtime::HasTypeId for DummyTwoInterfaces {
                            const TYPE_ID: ::daml_codegen_runtime::TypeId = ::daml_codegen_runtime::TypeId {
                                package_id: "63f054c51dd2199c1711e9c7962a6dba43a9b71a6a21b05e482d8a5099e02eb2",
                                package_name: "splice-token-test-dummy-holding",
                                package_version: "0.0.6",
                                module_name: "Splice.Api.Token.Test.DummyTwoInterfaces",
                                entity_name: "DummyTwoInterfaces",
                            };
                        }
                        impl ::daml_codegen_runtime::Template for DummyTwoInterfaces {}
                        impl DummyTwoInterfaces {
                            ///The `Archive` choice (consuming).
                            #[allow(non_upper_case_globals)]
                            pub const CHOICE_Archive: ::daml_codegen_runtime::Choice<
                                Self,
                                super::super::super::super::super::super::ghc_stdlib_da_internal_template::da::internal::template::Archive,
                                DamlUnit,
                            > = ::daml_codegen_runtime::Choice::new("Archive", true);
                        }
                        impl ::daml_codegen_runtime::Implements<
                            super::super::super::super::super::super::splice_api_token_holding_v1::splice::api::token::holdingv1::Holding,
                        > for DummyTwoInterfaces {}
                        impl ::daml_codegen_runtime::Implements<
                            super::super::super::super::super::super::splice_api_token_allocation_request_v1::splice::api::token::allocationrequestv1::AllocationRequest,
                        > for DummyTwoInterfaces {}
                    }
                }
            }
        }
    }
}
