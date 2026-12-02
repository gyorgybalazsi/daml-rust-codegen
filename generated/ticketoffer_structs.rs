#[allow(non_snake_case, non_camel_case_types, unused_imports, dead_code)]
pub mod daml_ticketoffer {
    #[allow(non_snake_case, non_camel_case_types, unused_imports, dead_code)]
    pub mod main {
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
        pub struct TicketAgreement {
            pub organizer: DamlParty,
            pub owner: DamlParty,
        }
        impl ::daml_codegen_runtime::daml_type_rep::built_in_types::DamlValue
        for TicketAgreement {}
        impl ::daml_codegen_runtime::daml_type_rep::lapi_access::LapiAccess
        for TicketAgreement {
            fn to_lapi_value(&self) -> ::daml_codegen_runtime::ledger_api::v2::Value {
                ::daml_codegen_runtime::ledger_api::v2::Value {
                    sum: ::core::option::Option::Some(
                        ::daml_codegen_runtime::ledger_api::v2::value::Sum::Record(::daml_codegen_runtime::ledger_api::v2::Record {
                            record_id: ::core::option::Option::None,
                            fields: ::std::vec![
                                ::daml_codegen_runtime::ledger_api::v2::RecordField { label
                                : "organizer".to_string(), value :
                                ::core::option::Option::Some(::daml_codegen_runtime::daml_type_rep::lapi_access::LapiAccess::to_lapi_value(&
                                self.organizer)), },
                                ::daml_codegen_runtime::ledger_api::v2::RecordField { label
                                : "owner".to_string(), value :
                                ::core::option::Option::Some(::daml_codegen_runtime::daml_type_rep::lapi_access::LapiAccess::to_lapi_value(&
                                self.owner)), },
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
                    ::daml_codegen_runtime::ledger_api::v2::value::Sum::Record(rec),
                ) = &value.sum else {
                    return ::core::option::Option::None;
                };
                ::core::option::Option::Some(Self {
                    organizer: {
                        let v = rec
                            .fields
                            .iter()
                            .find(|f| f.label == "organizer")
                            .or_else(|| {
                                rec.fields.get(0usize).filter(|f| f.label.is_empty())
                            })
                            .and_then(|f| f.value.as_ref())?;
                        <DamlParty as ::daml_codegen_runtime::daml_type_rep::lapi_access::LapiAccess>::from_lapi_value(
                            v,
                        )?
                    },
                    owner: {
                        let v = rec
                            .fields
                            .iter()
                            .find(|f| f.label == "owner")
                            .or_else(|| {
                                rec.fields.get(1usize).filter(|f| f.label.is_empty())
                            })
                            .and_then(|f| f.value.as_ref())?;
                        <DamlParty as ::daml_codegen_runtime::daml_type_rep::lapi_access::LapiAccess>::from_lapi_value(
                            v,
                        )?
                    },
                })
            }
        }
        impl ::daml_codegen_runtime::daml_type_rep::lapi_access::ToCreateArguments
        for TicketAgreement {
            fn to_create_arguments(
                &self,
            ) -> ::daml_codegen_runtime::ledger_api::v2::Record {
                ::daml_codegen_runtime::ledger_api::v2::Record {
                    record_id: ::core::option::Option::None,
                    fields: ::std::vec![
                        ::daml_codegen_runtime::ledger_api::v2::RecordField { label :
                        "organizer".to_string(), value :
                        ::core::option::Option::Some(::daml_codegen_runtime::daml_type_rep::lapi_access::LapiAccess::to_lapi_value(&
                        self.organizer)), },
                        ::daml_codegen_runtime::ledger_api::v2::RecordField { label :
                        "owner".to_string(), value :
                        ::core::option::Option::Some(::daml_codegen_runtime::daml_type_rep::lapi_access::LapiAccess::to_lapi_value(&
                        self.owner)), },
                    ],
                }
            }
        }
        impl ::daml_codegen_runtime::HasTypeId for TicketAgreement {
            const TYPE_ID: ::daml_codegen_runtime::TypeId = ::daml_codegen_runtime::TypeId {
                package_id: "0b0b8b6242e4f0f58cf46d549bc47d5bd18627921bfa320fcbfa063c10d80738",
                package_name: "daml-ticketoffer",
                package_version: "0.0.1",
                module_name: "Main",
                entity_name: "TicketAgreement",
            };
        }
        impl ::daml_codegen_runtime::Template for TicketAgreement {}
        impl TicketAgreement {
            ///The `Archive` choice (consuming).
            #[allow(non_upper_case_globals)]
            pub const CHOICE_Archive: ::daml_codegen_runtime::Choice<
                Self,
                super::super::ghc_stdlib_da_internal_template::da::internal::template::Archive,
                DamlUnit,
            > = ::daml_codegen_runtime::Choice::new("Archive", true);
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
        pub struct Transfer {
            #[serde(rename = "newOwner")]
            pub new_owner: DamlParty,
        }
        impl ::daml_codegen_runtime::daml_type_rep::built_in_types::DamlValue
        for Transfer {}
        impl ::daml_codegen_runtime::daml_type_rep::lapi_access::LapiAccess
        for Transfer {
            fn to_lapi_value(&self) -> ::daml_codegen_runtime::ledger_api::v2::Value {
                ::daml_codegen_runtime::ledger_api::v2::Value {
                    sum: ::core::option::Option::Some(
                        ::daml_codegen_runtime::ledger_api::v2::value::Sum::Record(::daml_codegen_runtime::ledger_api::v2::Record {
                            record_id: ::core::option::Option::None,
                            fields: ::std::vec![
                                ::daml_codegen_runtime::ledger_api::v2::RecordField { label
                                : "newOwner".to_string(), value :
                                ::core::option::Option::Some(::daml_codegen_runtime::daml_type_rep::lapi_access::LapiAccess::to_lapi_value(&
                                self.new_owner)), },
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
                    ::daml_codegen_runtime::ledger_api::v2::value::Sum::Record(rec),
                ) = &value.sum else {
                    return ::core::option::Option::None;
                };
                ::core::option::Option::Some(Self {
                    new_owner: {
                        let v = rec
                            .fields
                            .iter()
                            .find(|f| f.label == "newOwner")
                            .or_else(|| {
                                rec.fields.get(0usize).filter(|f| f.label.is_empty())
                            })
                            .and_then(|f| f.value.as_ref())?;
                        <DamlParty as ::daml_codegen_runtime::daml_type_rep::lapi_access::LapiAccess>::from_lapi_value(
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
        pub struct Cash {
            pub issuer: DamlParty,
            pub owner: DamlParty,
            pub amount: DamlDecimal,
        }
        impl ::daml_codegen_runtime::daml_type_rep::built_in_types::DamlValue for Cash {}
        impl ::daml_codegen_runtime::daml_type_rep::lapi_access::LapiAccess for Cash {
            fn to_lapi_value(&self) -> ::daml_codegen_runtime::ledger_api::v2::Value {
                ::daml_codegen_runtime::ledger_api::v2::Value {
                    sum: ::core::option::Option::Some(
                        ::daml_codegen_runtime::ledger_api::v2::value::Sum::Record(::daml_codegen_runtime::ledger_api::v2::Record {
                            record_id: ::core::option::Option::None,
                            fields: ::std::vec![
                                ::daml_codegen_runtime::ledger_api::v2::RecordField { label
                                : "issuer".to_string(), value :
                                ::core::option::Option::Some(::daml_codegen_runtime::daml_type_rep::lapi_access::LapiAccess::to_lapi_value(&
                                self.issuer)), },
                                ::daml_codegen_runtime::ledger_api::v2::RecordField { label
                                : "owner".to_string(), value :
                                ::core::option::Option::Some(::daml_codegen_runtime::daml_type_rep::lapi_access::LapiAccess::to_lapi_value(&
                                self.owner)), },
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
                    ::daml_codegen_runtime::ledger_api::v2::value::Sum::Record(rec),
                ) = &value.sum else {
                    return ::core::option::Option::None;
                };
                ::core::option::Option::Some(Self {
                    issuer: {
                        let v = rec
                            .fields
                            .iter()
                            .find(|f| f.label == "issuer")
                            .or_else(|| {
                                rec.fields.get(0usize).filter(|f| f.label.is_empty())
                            })
                            .and_then(|f| f.value.as_ref())?;
                        <DamlParty as ::daml_codegen_runtime::daml_type_rep::lapi_access::LapiAccess>::from_lapi_value(
                            v,
                        )?
                    },
                    owner: {
                        let v = rec
                            .fields
                            .iter()
                            .find(|f| f.label == "owner")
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
        for Cash {
            fn to_create_arguments(
                &self,
            ) -> ::daml_codegen_runtime::ledger_api::v2::Record {
                ::daml_codegen_runtime::ledger_api::v2::Record {
                    record_id: ::core::option::Option::None,
                    fields: ::std::vec![
                        ::daml_codegen_runtime::ledger_api::v2::RecordField { label :
                        "issuer".to_string(), value :
                        ::core::option::Option::Some(::daml_codegen_runtime::daml_type_rep::lapi_access::LapiAccess::to_lapi_value(&
                        self.issuer)), },
                        ::daml_codegen_runtime::ledger_api::v2::RecordField { label :
                        "owner".to_string(), value :
                        ::core::option::Option::Some(::daml_codegen_runtime::daml_type_rep::lapi_access::LapiAccess::to_lapi_value(&
                        self.owner)), },
                        ::daml_codegen_runtime::ledger_api::v2::RecordField { label :
                        "amount".to_string(), value :
                        ::core::option::Option::Some(::daml_codegen_runtime::daml_type_rep::lapi_access::LapiAccess::to_lapi_value(&
                        self.amount)), },
                    ],
                }
            }
        }
        impl ::daml_codegen_runtime::HasTypeId for Cash {
            const TYPE_ID: ::daml_codegen_runtime::TypeId = ::daml_codegen_runtime::TypeId {
                package_id: "0b0b8b6242e4f0f58cf46d549bc47d5bd18627921bfa320fcbfa063c10d80738",
                package_name: "daml-ticketoffer",
                package_version: "0.0.1",
                module_name: "Main",
                entity_name: "Cash",
            };
        }
        impl ::daml_codegen_runtime::Template for Cash {}
        impl Cash {
            ///The `Archive` choice (consuming).
            #[allow(non_upper_case_globals)]
            pub const CHOICE_Archive: ::daml_codegen_runtime::Choice<
                Self,
                super::super::ghc_stdlib_da_internal_template::da::internal::template::Archive,
                DamlUnit,
            > = ::daml_codegen_runtime::Choice::new("Archive", true);
            ///The `Transfer` choice (non-consuming).
            #[allow(non_upper_case_globals)]
            pub const CHOICE_Transfer: ::daml_codegen_runtime::Choice<
                Self,
                Transfer,
                DamlUnit,
            > = ::daml_codegen_runtime::Choice::new("Transfer", false);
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
        pub struct Accept {
            #[serde(rename = "cashId")]
            pub cash_id: ::daml_codegen_runtime::ContractId<Cash>,
        }
        impl ::daml_codegen_runtime::daml_type_rep::built_in_types::DamlValue
        for Accept {}
        impl ::daml_codegen_runtime::daml_type_rep::lapi_access::LapiAccess for Accept {
            fn to_lapi_value(&self) -> ::daml_codegen_runtime::ledger_api::v2::Value {
                ::daml_codegen_runtime::ledger_api::v2::Value {
                    sum: ::core::option::Option::Some(
                        ::daml_codegen_runtime::ledger_api::v2::value::Sum::Record(::daml_codegen_runtime::ledger_api::v2::Record {
                            record_id: ::core::option::Option::None,
                            fields: ::std::vec![
                                ::daml_codegen_runtime::ledger_api::v2::RecordField { label
                                : "cashId".to_string(), value :
                                ::core::option::Option::Some(::daml_codegen_runtime::daml_type_rep::lapi_access::LapiAccess::to_lapi_value(&
                                self.cash_id)), },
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
                    ::daml_codegen_runtime::ledger_api::v2::value::Sum::Record(rec),
                ) = &value.sum else {
                    return ::core::option::Option::None;
                };
                ::core::option::Option::Some(Self {
                    cash_id: {
                        let v = rec
                            .fields
                            .iter()
                            .find(|f| f.label == "cashId")
                            .or_else(|| {
                                rec.fields.get(0usize).filter(|f| f.label.is_empty())
                            })
                            .and_then(|f| f.value.as_ref())?;
                        <::daml_codegen_runtime::ContractId<
                            Cash,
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
        pub struct TicketOffer {
            pub organizer: DamlParty,
            pub buyer: DamlParty,
            pub price: DamlDecimal,
        }
        impl ::daml_codegen_runtime::daml_type_rep::built_in_types::DamlValue
        for TicketOffer {}
        impl ::daml_codegen_runtime::daml_type_rep::lapi_access::LapiAccess
        for TicketOffer {
            fn to_lapi_value(&self) -> ::daml_codegen_runtime::ledger_api::v2::Value {
                ::daml_codegen_runtime::ledger_api::v2::Value {
                    sum: ::core::option::Option::Some(
                        ::daml_codegen_runtime::ledger_api::v2::value::Sum::Record(::daml_codegen_runtime::ledger_api::v2::Record {
                            record_id: ::core::option::Option::None,
                            fields: ::std::vec![
                                ::daml_codegen_runtime::ledger_api::v2::RecordField { label
                                : "organizer".to_string(), value :
                                ::core::option::Option::Some(::daml_codegen_runtime::daml_type_rep::lapi_access::LapiAccess::to_lapi_value(&
                                self.organizer)), },
                                ::daml_codegen_runtime::ledger_api::v2::RecordField { label
                                : "buyer".to_string(), value :
                                ::core::option::Option::Some(::daml_codegen_runtime::daml_type_rep::lapi_access::LapiAccess::to_lapi_value(&
                                self.buyer)), },
                                ::daml_codegen_runtime::ledger_api::v2::RecordField { label
                                : "price".to_string(), value :
                                ::core::option::Option::Some(::daml_codegen_runtime::daml_type_rep::lapi_access::LapiAccess::to_lapi_value(&
                                self.price)), },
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
                    ::daml_codegen_runtime::ledger_api::v2::value::Sum::Record(rec),
                ) = &value.sum else {
                    return ::core::option::Option::None;
                };
                ::core::option::Option::Some(Self {
                    organizer: {
                        let v = rec
                            .fields
                            .iter()
                            .find(|f| f.label == "organizer")
                            .or_else(|| {
                                rec.fields.get(0usize).filter(|f| f.label.is_empty())
                            })
                            .and_then(|f| f.value.as_ref())?;
                        <DamlParty as ::daml_codegen_runtime::daml_type_rep::lapi_access::LapiAccess>::from_lapi_value(
                            v,
                        )?
                    },
                    buyer: {
                        let v = rec
                            .fields
                            .iter()
                            .find(|f| f.label == "buyer")
                            .or_else(|| {
                                rec.fields.get(1usize).filter(|f| f.label.is_empty())
                            })
                            .and_then(|f| f.value.as_ref())?;
                        <DamlParty as ::daml_codegen_runtime::daml_type_rep::lapi_access::LapiAccess>::from_lapi_value(
                            v,
                        )?
                    },
                    price: {
                        let v = rec
                            .fields
                            .iter()
                            .find(|f| f.label == "price")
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
        for TicketOffer {
            fn to_create_arguments(
                &self,
            ) -> ::daml_codegen_runtime::ledger_api::v2::Record {
                ::daml_codegen_runtime::ledger_api::v2::Record {
                    record_id: ::core::option::Option::None,
                    fields: ::std::vec![
                        ::daml_codegen_runtime::ledger_api::v2::RecordField { label :
                        "organizer".to_string(), value :
                        ::core::option::Option::Some(::daml_codegen_runtime::daml_type_rep::lapi_access::LapiAccess::to_lapi_value(&
                        self.organizer)), },
                        ::daml_codegen_runtime::ledger_api::v2::RecordField { label :
                        "buyer".to_string(), value :
                        ::core::option::Option::Some(::daml_codegen_runtime::daml_type_rep::lapi_access::LapiAccess::to_lapi_value(&
                        self.buyer)), },
                        ::daml_codegen_runtime::ledger_api::v2::RecordField { label :
                        "price".to_string(), value :
                        ::core::option::Option::Some(::daml_codegen_runtime::daml_type_rep::lapi_access::LapiAccess::to_lapi_value(&
                        self.price)), },
                    ],
                }
            }
        }
        impl ::daml_codegen_runtime::HasTypeId for TicketOffer {
            const TYPE_ID: ::daml_codegen_runtime::TypeId = ::daml_codegen_runtime::TypeId {
                package_id: "0b0b8b6242e4f0f58cf46d549bc47d5bd18627921bfa320fcbfa063c10d80738",
                package_name: "daml-ticketoffer",
                package_version: "0.0.1",
                module_name: "Main",
                entity_name: "TicketOffer",
            };
        }
        impl ::daml_codegen_runtime::Template for TicketOffer {}
        impl TicketOffer {
            ///The `Accept` choice (consuming).
            #[allow(non_upper_case_globals)]
            pub const CHOICE_Accept: ::daml_codegen_runtime::Choice<
                Self,
                Accept,
                ::daml_codegen_runtime::ContractId<TicketAgreement>,
            > = ::daml_codegen_runtime::Choice::new("Accept", true);
            ///The `Archive` choice (consuming).
            #[allow(non_upper_case_globals)]
            pub const CHOICE_Archive: ::daml_codegen_runtime::Choice<
                Self,
                super::super::ghc_stdlib_da_internal_template::da::internal::template::Archive,
                DamlUnit,
            > = ::daml_codegen_runtime::Choice::new("Archive", true);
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
