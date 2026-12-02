#[allow(non_snake_case, non_camel_case_types, unused_imports, dead_code)]
pub mod daml_stdlib_da_time_types {
    #[allow(non_snake_case, non_camel_case_types, unused_imports, dead_code)]
    pub mod da {
        #[allow(non_snake_case, non_camel_case_types, unused_imports, dead_code)]
        pub mod time {
            #[allow(non_snake_case, non_camel_case_types, unused_imports, dead_code)]
            pub mod types {
                use daml_type_rep::built_in_types::*;
                use daml_type_rep::lapi_access::LapiAccess as _;
                use daml_type_rep::lapi_access::ToCreateArguments as _;
                #[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, serde::Serialize)]
                pub struct RelTime {
                    pub microseconds: DamlInt,
                }
                impl ::daml_type_rep::built_in_types::DamlValue for RelTime {}
                impl ::daml_type_rep::lapi_access::LapiAccess for RelTime {
                    fn to_lapi_value(&self) -> ::ledger_api::v2::Value {
                        ::ledger_api::v2::Value {
                            sum: Some(
                                ::ledger_api::v2::value::Sum::Record(::ledger_api::v2::Record {
                                    record_id: None,
                                    fields: vec![
                                        ::ledger_api::v2::RecordField { label : "microseconds"
                                        .to_string(), value :
                                        Some(::daml_type_rep::lapi_access::LapiAccess::to_lapi_value(&
                                        self.microseconds)), },
                                    ],
                                }),
                            ),
                        }
                    }
                    #[allow(unused_variables)]
                    fn from_lapi_value(value: &::ledger_api::v2::Value) -> Option<Self> {
                        let Some(::ledger_api::v2::value::Sum::Record(rec)) = &value.sum
                        else {
                            return None;
                        };
                        Some(Self {
                            microseconds: {
                                let v = rec
                                    .fields
                                    .iter()
                                    .find(|f| f.label == "microseconds")
                                    .or_else(|| {
                                        rec.fields.get(0usize).filter(|f| f.label.is_empty())
                                    })
                                    .and_then(|f| f.value.as_ref())?;
                                <DamlInt as ::daml_type_rep::lapi_access::LapiAccess>::from_lapi_value(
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
pub mod splice_api_token_allocation_request_v1 {
    #[allow(non_snake_case, non_camel_case_types, unused_imports, dead_code)]
    pub mod splice {
        #[allow(non_snake_case, non_camel_case_types, unused_imports, dead_code)]
        pub mod api {
            #[allow(non_snake_case, non_camel_case_types, unused_imports, dead_code)]
            pub mod token {
                #[allow(non_snake_case, non_camel_case_types, unused_imports, dead_code)]
                pub mod allocationrequestv1 {
                    use daml_type_rep::built_in_types::*;
                    use daml_type_rep::lapi_access::LapiAccess as _;
                    use daml_type_rep::lapi_access::ToCreateArguments as _;
                    #[derive(
                        Debug,
                        Clone,
                        PartialEq,
                        Eq,
                        PartialOrd,
                        Ord,
                        serde::Serialize
                    )]
                    pub struct AllocationRequestView {
                        pub settlement: super::super::super::super::super::splice_api_token_allocation_v1::splice::api::token::allocationv1::SettlementInfo,
                        #[serde(rename = "transferLegs")]
                        pub transfer_legs: DamlTextMap<
                            super::super::super::super::super::splice_api_token_allocation_v1::splice::api::token::allocationv1::TransferLeg,
                        >,
                        pub meta: super::super::super::super::super::splice_api_token_metadata_v1::splice::api::token::metadatav1::Metadata,
                    }
                    impl ::daml_type_rep::built_in_types::DamlValue
                    for AllocationRequestView {}
                    impl ::daml_type_rep::lapi_access::LapiAccess
                    for AllocationRequestView {
                        fn to_lapi_value(&self) -> ::ledger_api::v2::Value {
                            ::ledger_api::v2::Value {
                                sum: Some(
                                    ::ledger_api::v2::value::Sum::Record(::ledger_api::v2::Record {
                                        record_id: None,
                                        fields: vec![
                                            ::ledger_api::v2::RecordField { label : "settlement"
                                            .to_string(), value :
                                            Some(::daml_type_rep::lapi_access::LapiAccess::to_lapi_value(&
                                            self.settlement)), }, ::ledger_api::v2::RecordField { label
                                            : "transferLegs".to_string(), value :
                                            Some(::daml_type_rep::lapi_access::LapiAccess::to_lapi_value(&
                                            self.transfer_legs)), }, ::ledger_api::v2::RecordField {
                                            label : "meta".to_string(), value :
                                            Some(::daml_type_rep::lapi_access::LapiAccess::to_lapi_value(&
                                            self.meta)), },
                                        ],
                                    }),
                                ),
                            }
                        }
                        #[allow(unused_variables)]
                        fn from_lapi_value(
                            value: &::ledger_api::v2::Value,
                        ) -> Option<Self> {
                            let Some(::ledger_api::v2::value::Sum::Record(rec)) = &value
                                .sum else {
                                return None;
                            };
                            Some(Self {
                                settlement: {
                                    let v = rec
                                        .fields
                                        .iter()
                                        .find(|f| f.label == "settlement")
                                        .or_else(|| {
                                            rec.fields.get(0usize).filter(|f| f.label.is_empty())
                                        })
                                        .and_then(|f| f.value.as_ref())?;
                                    <super::super::super::super::super::splice_api_token_allocation_v1::splice::api::token::allocationv1::SettlementInfo as ::daml_type_rep::lapi_access::LapiAccess>::from_lapi_value(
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
                                    > as ::daml_type_rep::lapi_access::LapiAccess>::from_lapi_value(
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
                                    <super::super::super::super::super::splice_api_token_metadata_v1::splice::api::token::metadatav1::Metadata as ::daml_type_rep::lapi_access::LapiAccess>::from_lapi_value(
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
                        serde::Serialize
                    )]
                    pub struct AllocationRequest_Withdraw {
                        #[serde(rename = "extraArgs")]
                        pub extra_args: super::super::super::super::super::splice_api_token_metadata_v1::splice::api::token::metadatav1::ExtraArgs,
                    }
                    impl ::daml_type_rep::built_in_types::DamlValue
                    for AllocationRequest_Withdraw {}
                    impl ::daml_type_rep::lapi_access::LapiAccess
                    for AllocationRequest_Withdraw {
                        fn to_lapi_value(&self) -> ::ledger_api::v2::Value {
                            ::ledger_api::v2::Value {
                                sum: Some(
                                    ::ledger_api::v2::value::Sum::Record(::ledger_api::v2::Record {
                                        record_id: None,
                                        fields: vec![
                                            ::ledger_api::v2::RecordField { label : "extraArgs"
                                            .to_string(), value :
                                            Some(::daml_type_rep::lapi_access::LapiAccess::to_lapi_value(&
                                            self.extra_args)), },
                                        ],
                                    }),
                                ),
                            }
                        }
                        #[allow(unused_variables)]
                        fn from_lapi_value(
                            value: &::ledger_api::v2::Value,
                        ) -> Option<Self> {
                            let Some(::ledger_api::v2::value::Sum::Record(rec)) = &value
                                .sum else {
                                return None;
                            };
                            Some(Self {
                                extra_args: {
                                    let v = rec
                                        .fields
                                        .iter()
                                        .find(|f| f.label == "extraArgs")
                                        .or_else(|| {
                                            rec.fields.get(0usize).filter(|f| f.label.is_empty())
                                        })
                                        .and_then(|f| f.value.as_ref())?;
                                    <super::super::super::super::super::splice_api_token_metadata_v1::splice::api::token::metadatav1::ExtraArgs as ::daml_type_rep::lapi_access::LapiAccess>::from_lapi_value(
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
                        serde::Serialize
                    )]
                    pub struct AllocationRequest_Reject {
                        pub actor: DamlParty,
                        #[serde(rename = "extraArgs")]
                        pub extra_args: super::super::super::super::super::splice_api_token_metadata_v1::splice::api::token::metadatav1::ExtraArgs,
                    }
                    impl ::daml_type_rep::built_in_types::DamlValue
                    for AllocationRequest_Reject {}
                    impl ::daml_type_rep::lapi_access::LapiAccess
                    for AllocationRequest_Reject {
                        fn to_lapi_value(&self) -> ::ledger_api::v2::Value {
                            ::ledger_api::v2::Value {
                                sum: Some(
                                    ::ledger_api::v2::value::Sum::Record(::ledger_api::v2::Record {
                                        record_id: None,
                                        fields: vec![
                                            ::ledger_api::v2::RecordField { label : "actor".to_string(),
                                            value :
                                            Some(::daml_type_rep::lapi_access::LapiAccess::to_lapi_value(&
                                            self.actor)), }, ::ledger_api::v2::RecordField { label :
                                            "extraArgs".to_string(), value :
                                            Some(::daml_type_rep::lapi_access::LapiAccess::to_lapi_value(&
                                            self.extra_args)), },
                                        ],
                                    }),
                                ),
                            }
                        }
                        #[allow(unused_variables)]
                        fn from_lapi_value(
                            value: &::ledger_api::v2::Value,
                        ) -> Option<Self> {
                            let Some(::ledger_api::v2::value::Sum::Record(rec)) = &value
                                .sum else {
                                return None;
                            };
                            Some(Self {
                                actor: {
                                    let v = rec
                                        .fields
                                        .iter()
                                        .find(|f| f.label == "actor")
                                        .or_else(|| {
                                            rec.fields.get(0usize).filter(|f| f.label.is_empty())
                                        })
                                        .and_then(|f| f.value.as_ref())?;
                                    <DamlParty as ::daml_type_rep::lapi_access::LapiAccess>::from_lapi_value(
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
                                    <super::super::super::super::super::splice_api_token_metadata_v1::splice::api::token::metadatav1::ExtraArgs as ::daml_type_rep::lapi_access::LapiAccess>::from_lapi_value(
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
                    use daml_type_rep::built_in_types::*;
                    use daml_type_rep::lapi_access::LapiAccess as _;
                    use daml_type_rep::lapi_access::ToCreateArguments as _;
                    #[derive(
                        Debug,
                        Clone,
                        PartialEq,
                        Eq,
                        PartialOrd,
                        Ord,
                        serde::Serialize
                    )]
                    pub struct Allocation_WithdrawResult {
                        #[serde(rename = "senderHoldingCids")]
                        pub sender_holding_cids: DamlList<DamlContractId>,
                        pub meta: super::super::super::super::super::splice_api_token_metadata_v1::splice::api::token::metadatav1::Metadata,
                    }
                    impl ::daml_type_rep::built_in_types::DamlValue
                    for Allocation_WithdrawResult {}
                    impl ::daml_type_rep::lapi_access::LapiAccess
                    for Allocation_WithdrawResult {
                        fn to_lapi_value(&self) -> ::ledger_api::v2::Value {
                            ::ledger_api::v2::Value {
                                sum: Some(
                                    ::ledger_api::v2::value::Sum::Record(::ledger_api::v2::Record {
                                        record_id: None,
                                        fields: vec![
                                            ::ledger_api::v2::RecordField { label : "senderHoldingCids"
                                            .to_string(), value :
                                            Some(::daml_type_rep::lapi_access::LapiAccess::to_lapi_value(&
                                            self.sender_holding_cids)), }, ::ledger_api::v2::RecordField
                                            { label : "meta".to_string(), value :
                                            Some(::daml_type_rep::lapi_access::LapiAccess::to_lapi_value(&
                                            self.meta)), },
                                        ],
                                    }),
                                ),
                            }
                        }
                        #[allow(unused_variables)]
                        fn from_lapi_value(
                            value: &::ledger_api::v2::Value,
                        ) -> Option<Self> {
                            let Some(::ledger_api::v2::value::Sum::Record(rec)) = &value
                                .sum else {
                                return None;
                            };
                            Some(Self {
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
                                        DamlContractId,
                                    > as ::daml_type_rep::lapi_access::LapiAccess>::from_lapi_value(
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
                                    <super::super::super::super::super::splice_api_token_metadata_v1::splice::api::token::metadatav1::Metadata as ::daml_type_rep::lapi_access::LapiAccess>::from_lapi_value(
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
                        serde::Serialize
                    )]
                    pub struct Allocation_CancelResult {
                        #[serde(rename = "senderHoldingCids")]
                        pub sender_holding_cids: DamlList<DamlContractId>,
                        pub meta: super::super::super::super::super::splice_api_token_metadata_v1::splice::api::token::metadatav1::Metadata,
                    }
                    impl ::daml_type_rep::built_in_types::DamlValue
                    for Allocation_CancelResult {}
                    impl ::daml_type_rep::lapi_access::LapiAccess
                    for Allocation_CancelResult {
                        fn to_lapi_value(&self) -> ::ledger_api::v2::Value {
                            ::ledger_api::v2::Value {
                                sum: Some(
                                    ::ledger_api::v2::value::Sum::Record(::ledger_api::v2::Record {
                                        record_id: None,
                                        fields: vec![
                                            ::ledger_api::v2::RecordField { label : "senderHoldingCids"
                                            .to_string(), value :
                                            Some(::daml_type_rep::lapi_access::LapiAccess::to_lapi_value(&
                                            self.sender_holding_cids)), }, ::ledger_api::v2::RecordField
                                            { label : "meta".to_string(), value :
                                            Some(::daml_type_rep::lapi_access::LapiAccess::to_lapi_value(&
                                            self.meta)), },
                                        ],
                                    }),
                                ),
                            }
                        }
                        #[allow(unused_variables)]
                        fn from_lapi_value(
                            value: &::ledger_api::v2::Value,
                        ) -> Option<Self> {
                            let Some(::ledger_api::v2::value::Sum::Record(rec)) = &value
                                .sum else {
                                return None;
                            };
                            Some(Self {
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
                                        DamlContractId,
                                    > as ::daml_type_rep::lapi_access::LapiAccess>::from_lapi_value(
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
                                    <super::super::super::super::super::splice_api_token_metadata_v1::splice::api::token::metadatav1::Metadata as ::daml_type_rep::lapi_access::LapiAccess>::from_lapi_value(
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
                        serde::Serialize
                    )]
                    pub struct Allocation_ExecuteTransferResult {
                        #[serde(rename = "senderHoldingCids")]
                        pub sender_holding_cids: DamlList<DamlContractId>,
                        #[serde(rename = "receiverHoldingCids")]
                        pub receiver_holding_cids: DamlList<DamlContractId>,
                        pub meta: super::super::super::super::super::splice_api_token_metadata_v1::splice::api::token::metadatav1::Metadata,
                    }
                    impl ::daml_type_rep::built_in_types::DamlValue
                    for Allocation_ExecuteTransferResult {}
                    impl ::daml_type_rep::lapi_access::LapiAccess
                    for Allocation_ExecuteTransferResult {
                        fn to_lapi_value(&self) -> ::ledger_api::v2::Value {
                            ::ledger_api::v2::Value {
                                sum: Some(
                                    ::ledger_api::v2::value::Sum::Record(::ledger_api::v2::Record {
                                        record_id: None,
                                        fields: vec![
                                            ::ledger_api::v2::RecordField { label : "senderHoldingCids"
                                            .to_string(), value :
                                            Some(::daml_type_rep::lapi_access::LapiAccess::to_lapi_value(&
                                            self.sender_holding_cids)), }, ::ledger_api::v2::RecordField
                                            { label : "receiverHoldingCids".to_string(), value :
                                            Some(::daml_type_rep::lapi_access::LapiAccess::to_lapi_value(&
                                            self.receiver_holding_cids)), },
                                            ::ledger_api::v2::RecordField { label : "meta".to_string(),
                                            value :
                                            Some(::daml_type_rep::lapi_access::LapiAccess::to_lapi_value(&
                                            self.meta)), },
                                        ],
                                    }),
                                ),
                            }
                        }
                        #[allow(unused_variables)]
                        fn from_lapi_value(
                            value: &::ledger_api::v2::Value,
                        ) -> Option<Self> {
                            let Some(::ledger_api::v2::value::Sum::Record(rec)) = &value
                                .sum else {
                                return None;
                            };
                            Some(Self {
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
                                        DamlContractId,
                                    > as ::daml_type_rep::lapi_access::LapiAccess>::from_lapi_value(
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
                                        DamlContractId,
                                    > as ::daml_type_rep::lapi_access::LapiAccess>::from_lapi_value(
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
                                    <super::super::super::super::super::splice_api_token_metadata_v1::splice::api::token::metadatav1::Metadata as ::daml_type_rep::lapi_access::LapiAccess>::from_lapi_value(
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
                        serde::Serialize
                    )]
                    pub struct Allocation_Withdraw {
                        #[serde(rename = "extraArgs")]
                        pub extra_args: super::super::super::super::super::splice_api_token_metadata_v1::splice::api::token::metadatav1::ExtraArgs,
                    }
                    impl ::daml_type_rep::built_in_types::DamlValue
                    for Allocation_Withdraw {}
                    impl ::daml_type_rep::lapi_access::LapiAccess
                    for Allocation_Withdraw {
                        fn to_lapi_value(&self) -> ::ledger_api::v2::Value {
                            ::ledger_api::v2::Value {
                                sum: Some(
                                    ::ledger_api::v2::value::Sum::Record(::ledger_api::v2::Record {
                                        record_id: None,
                                        fields: vec![
                                            ::ledger_api::v2::RecordField { label : "extraArgs"
                                            .to_string(), value :
                                            Some(::daml_type_rep::lapi_access::LapiAccess::to_lapi_value(&
                                            self.extra_args)), },
                                        ],
                                    }),
                                ),
                            }
                        }
                        #[allow(unused_variables)]
                        fn from_lapi_value(
                            value: &::ledger_api::v2::Value,
                        ) -> Option<Self> {
                            let Some(::ledger_api::v2::value::Sum::Record(rec)) = &value
                                .sum else {
                                return None;
                            };
                            Some(Self {
                                extra_args: {
                                    let v = rec
                                        .fields
                                        .iter()
                                        .find(|f| f.label == "extraArgs")
                                        .or_else(|| {
                                            rec.fields.get(0usize).filter(|f| f.label.is_empty())
                                        })
                                        .and_then(|f| f.value.as_ref())?;
                                    <super::super::super::super::super::splice_api_token_metadata_v1::splice::api::token::metadatav1::ExtraArgs as ::daml_type_rep::lapi_access::LapiAccess>::from_lapi_value(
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
                        serde::Serialize
                    )]
                    pub struct Allocation_Cancel {
                        #[serde(rename = "extraArgs")]
                        pub extra_args: super::super::super::super::super::splice_api_token_metadata_v1::splice::api::token::metadatav1::ExtraArgs,
                    }
                    impl ::daml_type_rep::built_in_types::DamlValue
                    for Allocation_Cancel {}
                    impl ::daml_type_rep::lapi_access::LapiAccess for Allocation_Cancel {
                        fn to_lapi_value(&self) -> ::ledger_api::v2::Value {
                            ::ledger_api::v2::Value {
                                sum: Some(
                                    ::ledger_api::v2::value::Sum::Record(::ledger_api::v2::Record {
                                        record_id: None,
                                        fields: vec![
                                            ::ledger_api::v2::RecordField { label : "extraArgs"
                                            .to_string(), value :
                                            Some(::daml_type_rep::lapi_access::LapiAccess::to_lapi_value(&
                                            self.extra_args)), },
                                        ],
                                    }),
                                ),
                            }
                        }
                        #[allow(unused_variables)]
                        fn from_lapi_value(
                            value: &::ledger_api::v2::Value,
                        ) -> Option<Self> {
                            let Some(::ledger_api::v2::value::Sum::Record(rec)) = &value
                                .sum else {
                                return None;
                            };
                            Some(Self {
                                extra_args: {
                                    let v = rec
                                        .fields
                                        .iter()
                                        .find(|f| f.label == "extraArgs")
                                        .or_else(|| {
                                            rec.fields.get(0usize).filter(|f| f.label.is_empty())
                                        })
                                        .and_then(|f| f.value.as_ref())?;
                                    <super::super::super::super::super::splice_api_token_metadata_v1::splice::api::token::metadatav1::ExtraArgs as ::daml_type_rep::lapi_access::LapiAccess>::from_lapi_value(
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
                        serde::Serialize
                    )]
                    pub struct Allocation_ExecuteTransfer {
                        #[serde(rename = "extraArgs")]
                        pub extra_args: super::super::super::super::super::splice_api_token_metadata_v1::splice::api::token::metadatav1::ExtraArgs,
                    }
                    impl ::daml_type_rep::built_in_types::DamlValue
                    for Allocation_ExecuteTransfer {}
                    impl ::daml_type_rep::lapi_access::LapiAccess
                    for Allocation_ExecuteTransfer {
                        fn to_lapi_value(&self) -> ::ledger_api::v2::Value {
                            ::ledger_api::v2::Value {
                                sum: Some(
                                    ::ledger_api::v2::value::Sum::Record(::ledger_api::v2::Record {
                                        record_id: None,
                                        fields: vec![
                                            ::ledger_api::v2::RecordField { label : "extraArgs"
                                            .to_string(), value :
                                            Some(::daml_type_rep::lapi_access::LapiAccess::to_lapi_value(&
                                            self.extra_args)), },
                                        ],
                                    }),
                                ),
                            }
                        }
                        #[allow(unused_variables)]
                        fn from_lapi_value(
                            value: &::ledger_api::v2::Value,
                        ) -> Option<Self> {
                            let Some(::ledger_api::v2::value::Sum::Record(rec)) = &value
                                .sum else {
                                return None;
                            };
                            Some(Self {
                                extra_args: {
                                    let v = rec
                                        .fields
                                        .iter()
                                        .find(|f| f.label == "extraArgs")
                                        .or_else(|| {
                                            rec.fields.get(0usize).filter(|f| f.label.is_empty())
                                        })
                                        .and_then(|f| f.value.as_ref())?;
                                    <super::super::super::super::super::splice_api_token_metadata_v1::splice::api::token::metadatav1::ExtraArgs as ::daml_type_rep::lapi_access::LapiAccess>::from_lapi_value(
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
                        serde::Serialize
                    )]
                    pub struct AllocationView {
                        pub allocation: AllocationSpecification,
                        #[serde(rename = "holdingCids")]
                        pub holding_cids: DamlList<DamlContractId>,
                        pub meta: super::super::super::super::super::splice_api_token_metadata_v1::splice::api::token::metadatav1::Metadata,
                    }
                    impl ::daml_type_rep::built_in_types::DamlValue for AllocationView {}
                    impl ::daml_type_rep::lapi_access::LapiAccess for AllocationView {
                        fn to_lapi_value(&self) -> ::ledger_api::v2::Value {
                            ::ledger_api::v2::Value {
                                sum: Some(
                                    ::ledger_api::v2::value::Sum::Record(::ledger_api::v2::Record {
                                        record_id: None,
                                        fields: vec![
                                            ::ledger_api::v2::RecordField { label : "allocation"
                                            .to_string(), value :
                                            Some(::daml_type_rep::lapi_access::LapiAccess::to_lapi_value(&
                                            self.allocation)), }, ::ledger_api::v2::RecordField { label
                                            : "holdingCids".to_string(), value :
                                            Some(::daml_type_rep::lapi_access::LapiAccess::to_lapi_value(&
                                            self.holding_cids)), }, ::ledger_api::v2::RecordField {
                                            label : "meta".to_string(), value :
                                            Some(::daml_type_rep::lapi_access::LapiAccess::to_lapi_value(&
                                            self.meta)), },
                                        ],
                                    }),
                                ),
                            }
                        }
                        #[allow(unused_variables)]
                        fn from_lapi_value(
                            value: &::ledger_api::v2::Value,
                        ) -> Option<Self> {
                            let Some(::ledger_api::v2::value::Sum::Record(rec)) = &value
                                .sum else {
                                return None;
                            };
                            Some(Self {
                                allocation: {
                                    let v = rec
                                        .fields
                                        .iter()
                                        .find(|f| f.label == "allocation")
                                        .or_else(|| {
                                            rec.fields.get(0usize).filter(|f| f.label.is_empty())
                                        })
                                        .and_then(|f| f.value.as_ref())?;
                                    <AllocationSpecification as ::daml_type_rep::lapi_access::LapiAccess>::from_lapi_value(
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
                                        DamlContractId,
                                    > as ::daml_type_rep::lapi_access::LapiAccess>::from_lapi_value(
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
                                    <super::super::super::super::super::splice_api_token_metadata_v1::splice::api::token::metadatav1::Metadata as ::daml_type_rep::lapi_access::LapiAccess>::from_lapi_value(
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
                        serde::Serialize
                    )]
                    pub struct AllocationSpecification {
                        pub settlement: SettlementInfo,
                        #[serde(rename = "transferLegId")]
                        pub transfer_leg_id: DamlText,
                        #[serde(rename = "transferLeg")]
                        pub transfer_leg: TransferLeg,
                    }
                    impl ::daml_type_rep::built_in_types::DamlValue
                    for AllocationSpecification {}
                    impl ::daml_type_rep::lapi_access::LapiAccess
                    for AllocationSpecification {
                        fn to_lapi_value(&self) -> ::ledger_api::v2::Value {
                            ::ledger_api::v2::Value {
                                sum: Some(
                                    ::ledger_api::v2::value::Sum::Record(::ledger_api::v2::Record {
                                        record_id: None,
                                        fields: vec![
                                            ::ledger_api::v2::RecordField { label : "settlement"
                                            .to_string(), value :
                                            Some(::daml_type_rep::lapi_access::LapiAccess::to_lapi_value(&
                                            self.settlement)), }, ::ledger_api::v2::RecordField { label
                                            : "transferLegId".to_string(), value :
                                            Some(::daml_type_rep::lapi_access::LapiAccess::to_lapi_value(&
                                            self.transfer_leg_id)), }, ::ledger_api::v2::RecordField {
                                            label : "transferLeg".to_string(), value :
                                            Some(::daml_type_rep::lapi_access::LapiAccess::to_lapi_value(&
                                            self.transfer_leg)), },
                                        ],
                                    }),
                                ),
                            }
                        }
                        #[allow(unused_variables)]
                        fn from_lapi_value(
                            value: &::ledger_api::v2::Value,
                        ) -> Option<Self> {
                            let Some(::ledger_api::v2::value::Sum::Record(rec)) = &value
                                .sum else {
                                return None;
                            };
                            Some(Self {
                                settlement: {
                                    let v = rec
                                        .fields
                                        .iter()
                                        .find(|f| f.label == "settlement")
                                        .or_else(|| {
                                            rec.fields.get(0usize).filter(|f| f.label.is_empty())
                                        })
                                        .and_then(|f| f.value.as_ref())?;
                                    <SettlementInfo as ::daml_type_rep::lapi_access::LapiAccess>::from_lapi_value(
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
                                    <DamlText as ::daml_type_rep::lapi_access::LapiAccess>::from_lapi_value(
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
                                    <TransferLeg as ::daml_type_rep::lapi_access::LapiAccess>::from_lapi_value(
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
                        serde::Serialize
                    )]
                    pub struct TransferLeg {
                        pub sender: DamlParty,
                        pub receiver: DamlParty,
                        pub amount: DamlDecimal,
                        #[serde(rename = "instrumentId")]
                        pub instrument_id: super::super::super::super::super::splice_api_token_holding_v1::splice::api::token::holdingv1::InstrumentId,
                        pub meta: super::super::super::super::super::splice_api_token_metadata_v1::splice::api::token::metadatav1::Metadata,
                    }
                    impl ::daml_type_rep::built_in_types::DamlValue for TransferLeg {}
                    impl ::daml_type_rep::lapi_access::LapiAccess for TransferLeg {
                        fn to_lapi_value(&self) -> ::ledger_api::v2::Value {
                            ::ledger_api::v2::Value {
                                sum: Some(
                                    ::ledger_api::v2::value::Sum::Record(::ledger_api::v2::Record {
                                        record_id: None,
                                        fields: vec![
                                            ::ledger_api::v2::RecordField { label : "sender"
                                            .to_string(), value :
                                            Some(::daml_type_rep::lapi_access::LapiAccess::to_lapi_value(&
                                            self.sender)), }, ::ledger_api::v2::RecordField { label :
                                            "receiver".to_string(), value :
                                            Some(::daml_type_rep::lapi_access::LapiAccess::to_lapi_value(&
                                            self.receiver)), }, ::ledger_api::v2::RecordField { label :
                                            "amount".to_string(), value :
                                            Some(::daml_type_rep::lapi_access::LapiAccess::to_lapi_value(&
                                            self.amount)), }, ::ledger_api::v2::RecordField { label :
                                            "instrumentId".to_string(), value :
                                            Some(::daml_type_rep::lapi_access::LapiAccess::to_lapi_value(&
                                            self.instrument_id)), }, ::ledger_api::v2::RecordField {
                                            label : "meta".to_string(), value :
                                            Some(::daml_type_rep::lapi_access::LapiAccess::to_lapi_value(&
                                            self.meta)), },
                                        ],
                                    }),
                                ),
                            }
                        }
                        #[allow(unused_variables)]
                        fn from_lapi_value(
                            value: &::ledger_api::v2::Value,
                        ) -> Option<Self> {
                            let Some(::ledger_api::v2::value::Sum::Record(rec)) = &value
                                .sum else {
                                return None;
                            };
                            Some(Self {
                                sender: {
                                    let v = rec
                                        .fields
                                        .iter()
                                        .find(|f| f.label == "sender")
                                        .or_else(|| {
                                            rec.fields.get(0usize).filter(|f| f.label.is_empty())
                                        })
                                        .and_then(|f| f.value.as_ref())?;
                                    <DamlParty as ::daml_type_rep::lapi_access::LapiAccess>::from_lapi_value(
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
                                    <DamlParty as ::daml_type_rep::lapi_access::LapiAccess>::from_lapi_value(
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
                                    <DamlDecimal as ::daml_type_rep::lapi_access::LapiAccess>::from_lapi_value(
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
                                    <super::super::super::super::super::splice_api_token_holding_v1::splice::api::token::holdingv1::InstrumentId as ::daml_type_rep::lapi_access::LapiAccess>::from_lapi_value(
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
                                    <super::super::super::super::super::splice_api_token_metadata_v1::splice::api::token::metadatav1::Metadata as ::daml_type_rep::lapi_access::LapiAccess>::from_lapi_value(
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
                        serde::Serialize
                    )]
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
                    impl ::daml_type_rep::built_in_types::DamlValue for SettlementInfo {}
                    impl ::daml_type_rep::lapi_access::LapiAccess for SettlementInfo {
                        fn to_lapi_value(&self) -> ::ledger_api::v2::Value {
                            ::ledger_api::v2::Value {
                                sum: Some(
                                    ::ledger_api::v2::value::Sum::Record(::ledger_api::v2::Record {
                                        record_id: None,
                                        fields: vec![
                                            ::ledger_api::v2::RecordField { label : "executor"
                                            .to_string(), value :
                                            Some(::daml_type_rep::lapi_access::LapiAccess::to_lapi_value(&
                                            self.executor)), }, ::ledger_api::v2::RecordField { label :
                                            "settlementRef".to_string(), value :
                                            Some(::daml_type_rep::lapi_access::LapiAccess::to_lapi_value(&
                                            self.settlement_ref)), }, ::ledger_api::v2::RecordField {
                                            label : "requestedAt".to_string(), value :
                                            Some(::daml_type_rep::lapi_access::LapiAccess::to_lapi_value(&
                                            self.requested_at)), }, ::ledger_api::v2::RecordField {
                                            label : "allocateBefore".to_string(), value :
                                            Some(::daml_type_rep::lapi_access::LapiAccess::to_lapi_value(&
                                            self.allocate_before)), }, ::ledger_api::v2::RecordField {
                                            label : "settleBefore".to_string(), value :
                                            Some(::daml_type_rep::lapi_access::LapiAccess::to_lapi_value(&
                                            self.settle_before)), }, ::ledger_api::v2::RecordField {
                                            label : "meta".to_string(), value :
                                            Some(::daml_type_rep::lapi_access::LapiAccess::to_lapi_value(&
                                            self.meta)), },
                                        ],
                                    }),
                                ),
                            }
                        }
                        #[allow(unused_variables)]
                        fn from_lapi_value(
                            value: &::ledger_api::v2::Value,
                        ) -> Option<Self> {
                            let Some(::ledger_api::v2::value::Sum::Record(rec)) = &value
                                .sum else {
                                return None;
                            };
                            Some(Self {
                                executor: {
                                    let v = rec
                                        .fields
                                        .iter()
                                        .find(|f| f.label == "executor")
                                        .or_else(|| {
                                            rec.fields.get(0usize).filter(|f| f.label.is_empty())
                                        })
                                        .and_then(|f| f.value.as_ref())?;
                                    <DamlParty as ::daml_type_rep::lapi_access::LapiAccess>::from_lapi_value(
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
                                    <Reference as ::daml_type_rep::lapi_access::LapiAccess>::from_lapi_value(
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
                                    <DamlTimestamp as ::daml_type_rep::lapi_access::LapiAccess>::from_lapi_value(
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
                                    <DamlTimestamp as ::daml_type_rep::lapi_access::LapiAccess>::from_lapi_value(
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
                                    <DamlTimestamp as ::daml_type_rep::lapi_access::LapiAccess>::from_lapi_value(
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
                                    <super::super::super::super::super::splice_api_token_metadata_v1::splice::api::token::metadatav1::Metadata as ::daml_type_rep::lapi_access::LapiAccess>::from_lapi_value(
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
                        serde::Serialize
                    )]
                    pub struct Reference {
                        pub id: DamlText,
                        pub cid: DamlOptional<DamlContractId>,
                    }
                    impl ::daml_type_rep::built_in_types::DamlValue for Reference {}
                    impl ::daml_type_rep::lapi_access::LapiAccess for Reference {
                        fn to_lapi_value(&self) -> ::ledger_api::v2::Value {
                            ::ledger_api::v2::Value {
                                sum: Some(
                                    ::ledger_api::v2::value::Sum::Record(::ledger_api::v2::Record {
                                        record_id: None,
                                        fields: vec![
                                            ::ledger_api::v2::RecordField { label : "id".to_string(),
                                            value :
                                            Some(::daml_type_rep::lapi_access::LapiAccess::to_lapi_value(&
                                            self.id)), }, ::ledger_api::v2::RecordField { label : "cid"
                                            .to_string(), value :
                                            Some(::daml_type_rep::lapi_access::LapiAccess::to_lapi_value(&
                                            self.cid)), },
                                        ],
                                    }),
                                ),
                            }
                        }
                        #[allow(unused_variables)]
                        fn from_lapi_value(
                            value: &::ledger_api::v2::Value,
                        ) -> Option<Self> {
                            let Some(::ledger_api::v2::value::Sum::Record(rec)) = &value
                                .sum else {
                                return None;
                            };
                            Some(Self {
                                id: {
                                    let v = rec
                                        .fields
                                        .iter()
                                        .find(|f| f.label == "id")
                                        .or_else(|| {
                                            rec.fields.get(0usize).filter(|f| f.label.is_empty())
                                        })
                                        .and_then(|f| f.value.as_ref())?;
                                    <DamlText as ::daml_type_rep::lapi_access::LapiAccess>::from_lapi_value(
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
                                    Some(v) => {
                                        <DamlOptional<
                                            DamlContractId,
                                        > as ::daml_type_rep::lapi_access::LapiAccess>::from_lapi_value(
                                            v,
                                        )?
                                    }
                                    None => DamlOptional::new(None),
                                },
                            })
                        }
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
                    use daml_type_rep::built_in_types::*;
                    use daml_type_rep::lapi_access::LapiAccess as _;
                    use daml_type_rep::lapi_access::ToCreateArguments as _;
                    #[derive(
                        Debug,
                        Clone,
                        PartialEq,
                        Eq,
                        PartialOrd,
                        Ord,
                        serde::Serialize
                    )]
                    pub struct HoldingView {
                        pub owner: DamlParty,
                        #[serde(rename = "instrumentId")]
                        pub instrument_id: InstrumentId,
                        pub amount: DamlDecimal,
                        pub lock: DamlOptional<Lock>,
                        pub meta: super::super::super::super::super::splice_api_token_metadata_v1::splice::api::token::metadatav1::Metadata,
                    }
                    impl ::daml_type_rep::built_in_types::DamlValue for HoldingView {}
                    impl ::daml_type_rep::lapi_access::LapiAccess for HoldingView {
                        fn to_lapi_value(&self) -> ::ledger_api::v2::Value {
                            ::ledger_api::v2::Value {
                                sum: Some(
                                    ::ledger_api::v2::value::Sum::Record(::ledger_api::v2::Record {
                                        record_id: None,
                                        fields: vec![
                                            ::ledger_api::v2::RecordField { label : "owner".to_string(),
                                            value :
                                            Some(::daml_type_rep::lapi_access::LapiAccess::to_lapi_value(&
                                            self.owner)), }, ::ledger_api::v2::RecordField { label :
                                            "instrumentId".to_string(), value :
                                            Some(::daml_type_rep::lapi_access::LapiAccess::to_lapi_value(&
                                            self.instrument_id)), }, ::ledger_api::v2::RecordField {
                                            label : "amount".to_string(), value :
                                            Some(::daml_type_rep::lapi_access::LapiAccess::to_lapi_value(&
                                            self.amount)), }, ::ledger_api::v2::RecordField { label :
                                            "lock".to_string(), value :
                                            Some(::daml_type_rep::lapi_access::LapiAccess::to_lapi_value(&
                                            self.lock)), }, ::ledger_api::v2::RecordField { label :
                                            "meta".to_string(), value :
                                            Some(::daml_type_rep::lapi_access::LapiAccess::to_lapi_value(&
                                            self.meta)), },
                                        ],
                                    }),
                                ),
                            }
                        }
                        #[allow(unused_variables)]
                        fn from_lapi_value(
                            value: &::ledger_api::v2::Value,
                        ) -> Option<Self> {
                            let Some(::ledger_api::v2::value::Sum::Record(rec)) = &value
                                .sum else {
                                return None;
                            };
                            Some(Self {
                                owner: {
                                    let v = rec
                                        .fields
                                        .iter()
                                        .find(|f| f.label == "owner")
                                        .or_else(|| {
                                            rec.fields.get(0usize).filter(|f| f.label.is_empty())
                                        })
                                        .and_then(|f| f.value.as_ref())?;
                                    <DamlParty as ::daml_type_rep::lapi_access::LapiAccess>::from_lapi_value(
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
                                    <InstrumentId as ::daml_type_rep::lapi_access::LapiAccess>::from_lapi_value(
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
                                    <DamlDecimal as ::daml_type_rep::lapi_access::LapiAccess>::from_lapi_value(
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
                                    Some(v) => {
                                        <DamlOptional<
                                            Lock,
                                        > as ::daml_type_rep::lapi_access::LapiAccess>::from_lapi_value(
                                            v,
                                        )?
                                    }
                                    None => DamlOptional::new(None),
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
                                    <super::super::super::super::super::splice_api_token_metadata_v1::splice::api::token::metadatav1::Metadata as ::daml_type_rep::lapi_access::LapiAccess>::from_lapi_value(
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
                        serde::Serialize
                    )]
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
                    impl ::daml_type_rep::built_in_types::DamlValue for Lock {}
                    impl ::daml_type_rep::lapi_access::LapiAccess for Lock {
                        fn to_lapi_value(&self) -> ::ledger_api::v2::Value {
                            ::ledger_api::v2::Value {
                                sum: Some(
                                    ::ledger_api::v2::value::Sum::Record(::ledger_api::v2::Record {
                                        record_id: None,
                                        fields: vec![
                                            ::ledger_api::v2::RecordField { label : "holders"
                                            .to_string(), value :
                                            Some(::daml_type_rep::lapi_access::LapiAccess::to_lapi_value(&
                                            self.holders)), }, ::ledger_api::v2::RecordField { label :
                                            "expiresAt".to_string(), value :
                                            Some(::daml_type_rep::lapi_access::LapiAccess::to_lapi_value(&
                                            self.expires_at)), }, ::ledger_api::v2::RecordField { label
                                            : "expiresAfter".to_string(), value :
                                            Some(::daml_type_rep::lapi_access::LapiAccess::to_lapi_value(&
                                            self.expires_after)), }, ::ledger_api::v2::RecordField {
                                            label : "context".to_string(), value :
                                            Some(::daml_type_rep::lapi_access::LapiAccess::to_lapi_value(&
                                            self.context)), },
                                        ],
                                    }),
                                ),
                            }
                        }
                        #[allow(unused_variables)]
                        fn from_lapi_value(
                            value: &::ledger_api::v2::Value,
                        ) -> Option<Self> {
                            let Some(::ledger_api::v2::value::Sum::Record(rec)) = &value
                                .sum else {
                                return None;
                            };
                            Some(Self {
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
                                    > as ::daml_type_rep::lapi_access::LapiAccess>::from_lapi_value(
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
                                    Some(v) => {
                                        <DamlOptional<
                                            DamlTimestamp,
                                        > as ::daml_type_rep::lapi_access::LapiAccess>::from_lapi_value(
                                            v,
                                        )?
                                    }
                                    None => DamlOptional::new(None),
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
                                    Some(v) => {
                                        <DamlOptional<
                                            super::super::super::super::super::daml_stdlib_da_time_types::da::time::types::RelTime,
                                        > as ::daml_type_rep::lapi_access::LapiAccess>::from_lapi_value(
                                            v,
                                        )?
                                    }
                                    None => DamlOptional::new(None),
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
                                    Some(v) => {
                                        <DamlOptional<
                                            DamlText,
                                        > as ::daml_type_rep::lapi_access::LapiAccess>::from_lapi_value(
                                            v,
                                        )?
                                    }
                                    None => DamlOptional::new(None),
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
                        serde::Serialize
                    )]
                    pub struct InstrumentId {
                        pub admin: DamlParty,
                        pub id: DamlText,
                    }
                    impl ::daml_type_rep::built_in_types::DamlValue for InstrumentId {}
                    impl ::daml_type_rep::lapi_access::LapiAccess for InstrumentId {
                        fn to_lapi_value(&self) -> ::ledger_api::v2::Value {
                            ::ledger_api::v2::Value {
                                sum: Some(
                                    ::ledger_api::v2::value::Sum::Record(::ledger_api::v2::Record {
                                        record_id: None,
                                        fields: vec![
                                            ::ledger_api::v2::RecordField { label : "admin".to_string(),
                                            value :
                                            Some(::daml_type_rep::lapi_access::LapiAccess::to_lapi_value(&
                                            self.admin)), }, ::ledger_api::v2::RecordField { label :
                                            "id".to_string(), value :
                                            Some(::daml_type_rep::lapi_access::LapiAccess::to_lapi_value(&
                                            self.id)), },
                                        ],
                                    }),
                                ),
                            }
                        }
                        #[allow(unused_variables)]
                        fn from_lapi_value(
                            value: &::ledger_api::v2::Value,
                        ) -> Option<Self> {
                            let Some(::ledger_api::v2::value::Sum::Record(rec)) = &value
                                .sum else {
                                return None;
                            };
                            Some(Self {
                                admin: {
                                    let v = rec
                                        .fields
                                        .iter()
                                        .find(|f| f.label == "admin")
                                        .or_else(|| {
                                            rec.fields.get(0usize).filter(|f| f.label.is_empty())
                                        })
                                        .and_then(|f| f.value.as_ref())?;
                                    <DamlParty as ::daml_type_rep::lapi_access::LapiAccess>::from_lapi_value(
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
                                    <DamlText as ::daml_type_rep::lapi_access::LapiAccess>::from_lapi_value(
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
                    use daml_type_rep::built_in_types::*;
                    use daml_type_rep::lapi_access::LapiAccess as _;
                    use daml_type_rep::lapi_access::ToCreateArguments as _;
                    #[derive(
                        Debug,
                        Clone,
                        PartialEq,
                        Eq,
                        PartialOrd,
                        Ord,
                        serde::Serialize
                    )]
                    pub struct ChoiceExecutionMetadata {
                        pub meta: Metadata,
                    }
                    impl ::daml_type_rep::built_in_types::DamlValue
                    for ChoiceExecutionMetadata {}
                    impl ::daml_type_rep::lapi_access::LapiAccess
                    for ChoiceExecutionMetadata {
                        fn to_lapi_value(&self) -> ::ledger_api::v2::Value {
                            ::ledger_api::v2::Value {
                                sum: Some(
                                    ::ledger_api::v2::value::Sum::Record(::ledger_api::v2::Record {
                                        record_id: None,
                                        fields: vec![
                                            ::ledger_api::v2::RecordField { label : "meta".to_string(),
                                            value :
                                            Some(::daml_type_rep::lapi_access::LapiAccess::to_lapi_value(&
                                            self.meta)), },
                                        ],
                                    }),
                                ),
                            }
                        }
                        #[allow(unused_variables)]
                        fn from_lapi_value(
                            value: &::ledger_api::v2::Value,
                        ) -> Option<Self> {
                            let Some(::ledger_api::v2::value::Sum::Record(rec)) = &value
                                .sum else {
                                return None;
                            };
                            Some(Self {
                                meta: {
                                    let v = rec
                                        .fields
                                        .iter()
                                        .find(|f| f.label == "meta")
                                        .or_else(|| {
                                            rec.fields.get(0usize).filter(|f| f.label.is_empty())
                                        })
                                        .and_then(|f| f.value.as_ref())?;
                                    <Metadata as ::daml_type_rep::lapi_access::LapiAccess>::from_lapi_value(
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
                        serde::Serialize
                    )]
                    pub struct ExtraArgs {
                        pub context: ChoiceContext,
                        pub meta: Metadata,
                    }
                    impl ::daml_type_rep::built_in_types::DamlValue for ExtraArgs {}
                    impl ::daml_type_rep::lapi_access::LapiAccess for ExtraArgs {
                        fn to_lapi_value(&self) -> ::ledger_api::v2::Value {
                            ::ledger_api::v2::Value {
                                sum: Some(
                                    ::ledger_api::v2::value::Sum::Record(::ledger_api::v2::Record {
                                        record_id: None,
                                        fields: vec![
                                            ::ledger_api::v2::RecordField { label : "context"
                                            .to_string(), value :
                                            Some(::daml_type_rep::lapi_access::LapiAccess::to_lapi_value(&
                                            self.context)), }, ::ledger_api::v2::RecordField { label :
                                            "meta".to_string(), value :
                                            Some(::daml_type_rep::lapi_access::LapiAccess::to_lapi_value(&
                                            self.meta)), },
                                        ],
                                    }),
                                ),
                            }
                        }
                        #[allow(unused_variables)]
                        fn from_lapi_value(
                            value: &::ledger_api::v2::Value,
                        ) -> Option<Self> {
                            let Some(::ledger_api::v2::value::Sum::Record(rec)) = &value
                                .sum else {
                                return None;
                            };
                            Some(Self {
                                context: {
                                    let v = rec
                                        .fields
                                        .iter()
                                        .find(|f| f.label == "context")
                                        .or_else(|| {
                                            rec.fields.get(0usize).filter(|f| f.label.is_empty())
                                        })
                                        .and_then(|f| f.value.as_ref())?;
                                    <ChoiceContext as ::daml_type_rep::lapi_access::LapiAccess>::from_lapi_value(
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
                                    <Metadata as ::daml_type_rep::lapi_access::LapiAccess>::from_lapi_value(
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
                        serde::Serialize
                    )]
                    pub struct Metadata {
                        pub values: DamlTextMap<DamlText>,
                    }
                    impl ::daml_type_rep::built_in_types::DamlValue for Metadata {}
                    impl ::daml_type_rep::lapi_access::LapiAccess for Metadata {
                        fn to_lapi_value(&self) -> ::ledger_api::v2::Value {
                            ::ledger_api::v2::Value {
                                sum: Some(
                                    ::ledger_api::v2::value::Sum::Record(::ledger_api::v2::Record {
                                        record_id: None,
                                        fields: vec![
                                            ::ledger_api::v2::RecordField { label : "values"
                                            .to_string(), value :
                                            Some(::daml_type_rep::lapi_access::LapiAccess::to_lapi_value(&
                                            self.values)), },
                                        ],
                                    }),
                                ),
                            }
                        }
                        #[allow(unused_variables)]
                        fn from_lapi_value(
                            value: &::ledger_api::v2::Value,
                        ) -> Option<Self> {
                            let Some(::ledger_api::v2::value::Sum::Record(rec)) = &value
                                .sum else {
                                return None;
                            };
                            Some(Self {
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
                                    > as ::daml_type_rep::lapi_access::LapiAccess>::from_lapi_value(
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
                        serde::Serialize
                    )]
                    pub struct ChoiceContext {
                        pub values: DamlTextMap<AnyValue>,
                    }
                    impl ::daml_type_rep::built_in_types::DamlValue for ChoiceContext {}
                    impl ::daml_type_rep::lapi_access::LapiAccess for ChoiceContext {
                        fn to_lapi_value(&self) -> ::ledger_api::v2::Value {
                            ::ledger_api::v2::Value {
                                sum: Some(
                                    ::ledger_api::v2::value::Sum::Record(::ledger_api::v2::Record {
                                        record_id: None,
                                        fields: vec![
                                            ::ledger_api::v2::RecordField { label : "values"
                                            .to_string(), value :
                                            Some(::daml_type_rep::lapi_access::LapiAccess::to_lapi_value(&
                                            self.values)), },
                                        ],
                                    }),
                                ),
                            }
                        }
                        #[allow(unused_variables)]
                        fn from_lapi_value(
                            value: &::ledger_api::v2::Value,
                        ) -> Option<Self> {
                            let Some(::ledger_api::v2::value::Sum::Record(rec)) = &value
                                .sum else {
                                return None;
                            };
                            Some(Self {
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
                                    > as ::daml_type_rep::lapi_access::LapiAccess>::from_lapi_value(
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
                        serde::Serialize
                    )]
                    pub struct AnyContractView {}
                    impl ::daml_type_rep::built_in_types::DamlValue for AnyContractView {}
                    impl ::daml_type_rep::lapi_access::LapiAccess for AnyContractView {
                        fn to_lapi_value(&self) -> ::ledger_api::v2::Value {
                            ::ledger_api::v2::Value {
                                sum: Some(
                                    ::ledger_api::v2::value::Sum::Record(::ledger_api::v2::Record {
                                        record_id: None,
                                        fields: vec![],
                                    }),
                                ),
                            }
                        }
                        #[allow(unused_variables)]
                        fn from_lapi_value(
                            value: &::ledger_api::v2::Value,
                        ) -> Option<Self> {
                            let Some(::ledger_api::v2::value::Sum::Record(rec)) = &value
                                .sum else {
                                return None;
                            };
                            Some(Self {})
                        }
                    }
                    #[derive(
                        Debug,
                        Clone,
                        PartialEq,
                        Eq,
                        PartialOrd,
                        Ord,
                        serde::Serialize
                    )]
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
                        AV_ContractId(DamlContractId),
                        AV_List(DamlList<AnyValue>),
                        AV_Map(DamlTextMap<AnyValue>),
                    }
                    impl ::daml_type_rep::built_in_types::DamlValue for AnyValue {}
                    impl ::daml_type_rep::lapi_access::LapiAccess for AnyValue {
                        fn to_lapi_value(&self) -> ::ledger_api::v2::Value {
                            let (constructor, value): (&str, ::ledger_api::v2::Value) = match self {
                                Self::AV_Text(payload) => {
                                    (
                                        "AV_Text",
                                        ::daml_type_rep::lapi_access::LapiAccess::to_lapi_value(
                                            &*payload,
                                        ),
                                    )
                                }
                                Self::AV_Int(payload) => {
                                    (
                                        "AV_Int",
                                        ::daml_type_rep::lapi_access::LapiAccess::to_lapi_value(
                                            &*payload,
                                        ),
                                    )
                                }
                                Self::AV_Decimal(payload) => {
                                    (
                                        "AV_Decimal",
                                        ::daml_type_rep::lapi_access::LapiAccess::to_lapi_value(
                                            &*payload,
                                        ),
                                    )
                                }
                                Self::AV_Bool(payload) => {
                                    (
                                        "AV_Bool",
                                        ::daml_type_rep::lapi_access::LapiAccess::to_lapi_value(
                                            &*payload,
                                        ),
                                    )
                                }
                                Self::AV_Date(payload) => {
                                    (
                                        "AV_Date",
                                        ::daml_type_rep::lapi_access::LapiAccess::to_lapi_value(
                                            &*payload,
                                        ),
                                    )
                                }
                                Self::AV_Time(payload) => {
                                    (
                                        "AV_Time",
                                        ::daml_type_rep::lapi_access::LapiAccess::to_lapi_value(
                                            &*payload,
                                        ),
                                    )
                                }
                                Self::AV_RelTime(payload) => {
                                    (
                                        "AV_RelTime",
                                        ::daml_type_rep::lapi_access::LapiAccess::to_lapi_value(
                                            &*payload,
                                        ),
                                    )
                                }
                                Self::AV_Party(payload) => {
                                    (
                                        "AV_Party",
                                        ::daml_type_rep::lapi_access::LapiAccess::to_lapi_value(
                                            &*payload,
                                        ),
                                    )
                                }
                                Self::AV_ContractId(payload) => {
                                    (
                                        "AV_ContractId",
                                        ::daml_type_rep::lapi_access::LapiAccess::to_lapi_value(
                                            &*payload,
                                        ),
                                    )
                                }
                                Self::AV_List(payload) => {
                                    (
                                        "AV_List",
                                        ::daml_type_rep::lapi_access::LapiAccess::to_lapi_value(
                                            &*payload,
                                        ),
                                    )
                                }
                                Self::AV_Map(payload) => {
                                    (
                                        "AV_Map",
                                        ::daml_type_rep::lapi_access::LapiAccess::to_lapi_value(
                                            &*payload,
                                        ),
                                    )
                                }
                            };
                            ::ledger_api::v2::Value {
                                sum: Some(
                                    ::ledger_api::v2::value::Sum::Variant(
                                        Box::new(::ledger_api::v2::Variant {
                                            variant_id: None,
                                            constructor: constructor.to_string(),
                                            value: Some(Box::new(value)),
                                        }),
                                    ),
                                ),
                            }
                        }
                        fn from_lapi_value(
                            value: &::ledger_api::v2::Value,
                        ) -> Option<Self> {
                            let Some(::ledger_api::v2::value::Sum::Variant(var)) = &value
                                .sum else {
                                return None;
                            };
                            match var.constructor.as_str() {
                                "AV_Text" => {
                                    let payload = var.value.as_deref()?;
                                    Some(
                                        Self::AV_Text(
                                            <DamlText as ::daml_type_rep::lapi_access::LapiAccess>::from_lapi_value(
                                                payload,
                                            )?,
                                        ),
                                    )
                                }
                                "AV_Int" => {
                                    let payload = var.value.as_deref()?;
                                    Some(
                                        Self::AV_Int(
                                            <DamlInt as ::daml_type_rep::lapi_access::LapiAccess>::from_lapi_value(
                                                payload,
                                            )?,
                                        ),
                                    )
                                }
                                "AV_Decimal" => {
                                    let payload = var.value.as_deref()?;
                                    Some(
                                        Self::AV_Decimal(
                                            <DamlDecimal as ::daml_type_rep::lapi_access::LapiAccess>::from_lapi_value(
                                                payload,
                                            )?,
                                        ),
                                    )
                                }
                                "AV_Bool" => {
                                    let payload = var.value.as_deref()?;
                                    Some(
                                        Self::AV_Bool(
                                            <DamlBool as ::daml_type_rep::lapi_access::LapiAccess>::from_lapi_value(
                                                payload,
                                            )?,
                                        ),
                                    )
                                }
                                "AV_Date" => {
                                    let payload = var.value.as_deref()?;
                                    Some(
                                        Self::AV_Date(
                                            <DamlDate as ::daml_type_rep::lapi_access::LapiAccess>::from_lapi_value(
                                                payload,
                                            )?,
                                        ),
                                    )
                                }
                                "AV_Time" => {
                                    let payload = var.value.as_deref()?;
                                    Some(
                                        Self::AV_Time(
                                            <DamlTimestamp as ::daml_type_rep::lapi_access::LapiAccess>::from_lapi_value(
                                                payload,
                                            )?,
                                        ),
                                    )
                                }
                                "AV_RelTime" => {
                                    let payload = var.value.as_deref()?;
                                    Some(
                                        Self::AV_RelTime(
                                            <super::super::super::super::super::daml_stdlib_da_time_types::da::time::types::RelTime as ::daml_type_rep::lapi_access::LapiAccess>::from_lapi_value(
                                                payload,
                                            )?,
                                        ),
                                    )
                                }
                                "AV_Party" => {
                                    let payload = var.value.as_deref()?;
                                    Some(
                                        Self::AV_Party(
                                            <DamlParty as ::daml_type_rep::lapi_access::LapiAccess>::from_lapi_value(
                                                payload,
                                            )?,
                                        ),
                                    )
                                }
                                "AV_ContractId" => {
                                    let payload = var.value.as_deref()?;
                                    Some(
                                        Self::AV_ContractId(
                                            <DamlContractId as ::daml_type_rep::lapi_access::LapiAccess>::from_lapi_value(
                                                payload,
                                            )?,
                                        ),
                                    )
                                }
                                "AV_List" => {
                                    let payload = var.value.as_deref()?;
                                    Some(
                                        Self::AV_List(
                                            <DamlList<
                                                AnyValue,
                                            > as ::daml_type_rep::lapi_access::LapiAccess>::from_lapi_value(
                                                payload,
                                            )?,
                                        ),
                                    )
                                }
                                "AV_Map" => {
                                    let payload = var.value.as_deref()?;
                                    Some(
                                        Self::AV_Map(
                                            <DamlTextMap<
                                                AnyValue,
                                            > as ::daml_type_rep::lapi_access::LapiAccess>::from_lapi_value(
                                                payload,
                                            )?,
                                        ),
                                    )
                                }
                                _ => None,
                            }
                        }
                    }
                    pub type AnyContractId = DamlContractId;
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
                        use daml_type_rep::built_in_types::*;
                        use daml_type_rep::lapi_access::LapiAccess as _;
                        use daml_type_rep::lapi_access::ToCreateArguments as _;
                        #[derive(
                            Debug,
                            Clone,
                            PartialEq,
                            Eq,
                            PartialOrd,
                            Ord,
                            serde::Serialize
                        )]
                        pub struct DummyHolding {
                            pub owner: DamlParty,
                            pub issuer: DamlParty,
                            pub amount: DamlDecimal,
                        }
                        impl ::daml_type_rep::built_in_types::DamlValue
                        for DummyHolding {}
                        impl ::daml_type_rep::lapi_access::LapiAccess for DummyHolding {
                            fn to_lapi_value(&self) -> ::ledger_api::v2::Value {
                                ::ledger_api::v2::Value {
                                    sum: Some(
                                        ::ledger_api::v2::value::Sum::Record(::ledger_api::v2::Record {
                                            record_id: None,
                                            fields: vec![
                                                ::ledger_api::v2::RecordField { label : "owner".to_string(),
                                                value :
                                                Some(::daml_type_rep::lapi_access::LapiAccess::to_lapi_value(&
                                                self.owner)), }, ::ledger_api::v2::RecordField { label :
                                                "issuer".to_string(), value :
                                                Some(::daml_type_rep::lapi_access::LapiAccess::to_lapi_value(&
                                                self.issuer)), }, ::ledger_api::v2::RecordField { label :
                                                "amount".to_string(), value :
                                                Some(::daml_type_rep::lapi_access::LapiAccess::to_lapi_value(&
                                                self.amount)), },
                                            ],
                                        }),
                                    ),
                                }
                            }
                            #[allow(unused_variables)]
                            fn from_lapi_value(
                                value: &::ledger_api::v2::Value,
                            ) -> Option<Self> {
                                let Some(::ledger_api::v2::value::Sum::Record(rec)) = &value
                                    .sum else {
                                    return None;
                                };
                                Some(Self {
                                    owner: {
                                        let v = rec
                                            .fields
                                            .iter()
                                            .find(|f| f.label == "owner")
                                            .or_else(|| {
                                                rec.fields.get(0usize).filter(|f| f.label.is_empty())
                                            })
                                            .and_then(|f| f.value.as_ref())?;
                                        <DamlParty as ::daml_type_rep::lapi_access::LapiAccess>::from_lapi_value(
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
                                        <DamlParty as ::daml_type_rep::lapi_access::LapiAccess>::from_lapi_value(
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
                                        <DamlDecimal as ::daml_type_rep::lapi_access::LapiAccess>::from_lapi_value(
                                            v,
                                        )?
                                    },
                                })
                            }
                        }
                        impl ::daml_type_rep::lapi_access::ToCreateArguments
                        for DummyHolding {
                            fn to_create_arguments(&self) -> ::ledger_api::v2::Record {
                                ::ledger_api::v2::Record {
                                    record_id: None,
                                    fields: vec![
                                        ::ledger_api::v2::RecordField { label : "owner".to_string(),
                                        value :
                                        Some(::daml_type_rep::lapi_access::LapiAccess::to_lapi_value(&
                                        self.owner)), }, ::ledger_api::v2::RecordField { label :
                                        "issuer".to_string(), value :
                                        Some(::daml_type_rep::lapi_access::LapiAccess::to_lapi_value(&
                                        self.issuer)), }, ::ledger_api::v2::RecordField { label :
                                        "amount".to_string(), value :
                                        Some(::daml_type_rep::lapi_access::LapiAccess::to_lapi_value(&
                                        self.amount)), },
                                    ],
                                }
                            }
                        }
                    }
                    #[allow(
                        non_snake_case,
                        non_camel_case_types,
                        unused_imports,
                        dead_code
                    )]
                    pub mod dummytwointerfaces {
                        use daml_type_rep::built_in_types::*;
                        use daml_type_rep::lapi_access::LapiAccess as _;
                        use daml_type_rep::lapi_access::ToCreateArguments as _;
                        #[derive(
                            Debug,
                            Clone,
                            PartialEq,
                            Eq,
                            PartialOrd,
                            Ord,
                            serde::Serialize
                        )]
                        pub struct DummyTwoInterfaces {
                            pub owner: DamlParty,
                            pub issuer: DamlParty,
                            pub amount: DamlDecimal,
                            pub date: DamlTimestamp,
                        }
                        impl ::daml_type_rep::built_in_types::DamlValue
                        for DummyTwoInterfaces {}
                        impl ::daml_type_rep::lapi_access::LapiAccess
                        for DummyTwoInterfaces {
                            fn to_lapi_value(&self) -> ::ledger_api::v2::Value {
                                ::ledger_api::v2::Value {
                                    sum: Some(
                                        ::ledger_api::v2::value::Sum::Record(::ledger_api::v2::Record {
                                            record_id: None,
                                            fields: vec![
                                                ::ledger_api::v2::RecordField { label : "owner".to_string(),
                                                value :
                                                Some(::daml_type_rep::lapi_access::LapiAccess::to_lapi_value(&
                                                self.owner)), }, ::ledger_api::v2::RecordField { label :
                                                "issuer".to_string(), value :
                                                Some(::daml_type_rep::lapi_access::LapiAccess::to_lapi_value(&
                                                self.issuer)), }, ::ledger_api::v2::RecordField { label :
                                                "amount".to_string(), value :
                                                Some(::daml_type_rep::lapi_access::LapiAccess::to_lapi_value(&
                                                self.amount)), }, ::ledger_api::v2::RecordField { label :
                                                "date".to_string(), value :
                                                Some(::daml_type_rep::lapi_access::LapiAccess::to_lapi_value(&
                                                self.date)), },
                                            ],
                                        }),
                                    ),
                                }
                            }
                            #[allow(unused_variables)]
                            fn from_lapi_value(
                                value: &::ledger_api::v2::Value,
                            ) -> Option<Self> {
                                let Some(::ledger_api::v2::value::Sum::Record(rec)) = &value
                                    .sum else {
                                    return None;
                                };
                                Some(Self {
                                    owner: {
                                        let v = rec
                                            .fields
                                            .iter()
                                            .find(|f| f.label == "owner")
                                            .or_else(|| {
                                                rec.fields.get(0usize).filter(|f| f.label.is_empty())
                                            })
                                            .and_then(|f| f.value.as_ref())?;
                                        <DamlParty as ::daml_type_rep::lapi_access::LapiAccess>::from_lapi_value(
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
                                        <DamlParty as ::daml_type_rep::lapi_access::LapiAccess>::from_lapi_value(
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
                                        <DamlDecimal as ::daml_type_rep::lapi_access::LapiAccess>::from_lapi_value(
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
                                        <DamlTimestamp as ::daml_type_rep::lapi_access::LapiAccess>::from_lapi_value(
                                            v,
                                        )?
                                    },
                                })
                            }
                        }
                        impl ::daml_type_rep::lapi_access::ToCreateArguments
                        for DummyTwoInterfaces {
                            fn to_create_arguments(&self) -> ::ledger_api::v2::Record {
                                ::ledger_api::v2::Record {
                                    record_id: None,
                                    fields: vec![
                                        ::ledger_api::v2::RecordField { label : "owner".to_string(),
                                        value :
                                        Some(::daml_type_rep::lapi_access::LapiAccess::to_lapi_value(&
                                        self.owner)), }, ::ledger_api::v2::RecordField { label :
                                        "issuer".to_string(), value :
                                        Some(::daml_type_rep::lapi_access::LapiAccess::to_lapi_value(&
                                        self.issuer)), }, ::ledger_api::v2::RecordField { label :
                                        "amount".to_string(), value :
                                        Some(::daml_type_rep::lapi_access::LapiAccess::to_lapi_value(&
                                        self.amount)), }, ::ledger_api::v2::RecordField { label :
                                        "date".to_string(), value :
                                        Some(::daml_type_rep::lapi_access::LapiAccess::to_lapi_value(&
                                        self.date)), },
                                    ],
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
