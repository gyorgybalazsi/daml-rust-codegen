#[allow(non_snake_case, non_camel_case_types, unused_imports, dead_code)]
pub mod daml_e2e {
    #[allow(non_snake_case, non_camel_case_types, unused_imports, dead_code)]
    pub mod main {
        use daml_type_rep::built_in_types::*;
        use daml_type_rep::lapi_access::LapiAccess as _;
        use daml_type_rep::lapi_access::ToCreateArguments as _;
        #[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, serde::Serialize)]
        pub struct Collectible {
            pub owner: DamlParty,
            pub name: DamlText,
        }
        impl ::daml_type_rep::built_in_types::DamlValue for Collectible {}
        impl ::daml_type_rep::lapi_access::LapiAccess for Collectible {
            fn to_lapi_value(&self) -> ::ledger_api::v2::Value {
                ::ledger_api::v2::Value {
                    sum: ::core::option::Option::Some(
                        ::ledger_api::v2::value::Sum::Record(::ledger_api::v2::Record {
                            record_id: ::core::option::Option::None,
                            fields: ::std::vec![
                                ::ledger_api::v2::RecordField { label : "owner".to_string(),
                                value :
                                ::core::option::Option::Some(::daml_type_rep::lapi_access::LapiAccess::to_lapi_value(&
                                self.owner)), }, ::ledger_api::v2::RecordField { label :
                                "name".to_string(), value :
                                ::core::option::Option::Some(::daml_type_rep::lapi_access::LapiAccess::to_lapi_value(&
                                self.name)), },
                            ],
                        }),
                    ),
                }
            }
            #[allow(unused_variables)]
            fn from_lapi_value(
                value: &::ledger_api::v2::Value,
            ) -> ::core::option::Option<Self> {
                let ::core::option::Option::Some(
                    ::ledger_api::v2::value::Sum::Record(rec),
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
                        <DamlParty as ::daml_type_rep::lapi_access::LapiAccess>::from_lapi_value(
                            v,
                        )?
                    },
                    name: {
                        let v = rec
                            .fields
                            .iter()
                            .find(|f| f.label == "name")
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
        impl ::daml_type_rep::lapi_access::ToCreateArguments for Collectible {
            fn to_create_arguments(&self) -> ::ledger_api::v2::Record {
                ::ledger_api::v2::Record {
                    record_id: ::core::option::Option::None,
                    fields: ::std::vec![
                        ::ledger_api::v2::RecordField { label : "owner".to_string(),
                        value :
                        ::core::option::Option::Some(::daml_type_rep::lapi_access::LapiAccess::to_lapi_value(&
                        self.owner)), }, ::ledger_api::v2::RecordField { label : "name"
                        .to_string(), value :
                        ::core::option::Option::Some(::daml_type_rep::lapi_access::LapiAccess::to_lapi_value(&
                        self.name)), },
                    ],
                }
            }
        }
        impl ::daml_codegen_runtime::HasTypeId for Collectible {
            const TYPE_ID: ::daml_codegen_runtime::TypeId = ::daml_codegen_runtime::TypeId {
                package_id: "e5bacc3cc0d6a1daa54b8d7eecfe93faecb78888e14abb5786aea5b1c67a7119",
                package_name: "daml-e2e",
                package_version: "1.0.0",
                module_name: "Main",
                entity_name: "Collectible",
            };
        }
        impl ::daml_codegen_runtime::Template for Collectible {}
        impl Collectible {
            ///The `Archive` choice (consuming).
            #[allow(non_upper_case_globals)]
            pub const CHOICE_Archive: ::daml_codegen_runtime::Choice<
                Self,
                super::super::ghc_stdlib_da_internal_template::da::internal::template::Archive,
                DamlUnit,
            > = ::daml_codegen_runtime::Choice::new("Archive", true);
        }
        impl ::daml_codegen_runtime::Implements<
            super::super::daml_e2e_interfaces::asset::Asset,
        > for Collectible {}
        #[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, serde::Serialize)]
        pub struct Freeze {}
        impl ::daml_type_rep::built_in_types::DamlValue for Freeze {}
        impl ::daml_type_rep::lapi_access::LapiAccess for Freeze {
            fn to_lapi_value(&self) -> ::ledger_api::v2::Value {
                ::ledger_api::v2::Value {
                    sum: ::core::option::Option::Some(
                        ::ledger_api::v2::value::Sum::Record(::ledger_api::v2::Record {
                            record_id: ::core::option::Option::None,
                            fields: ::std::vec![],
                        }),
                    ),
                }
            }
            #[allow(unused_variables)]
            fn from_lapi_value(
                value: &::ledger_api::v2::Value,
            ) -> ::core::option::Option<Self> {
                let ::core::option::Option::Some(
                    ::ledger_api::v2::value::Sum::Record(rec),
                ) = &value.sum else {
                    return ::core::option::Option::None;
                };
                ::core::option::Option::Some(Self {})
            }
        }
        #[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, serde::Serialize)]
        pub struct Inspect {
            pub verbose: DamlBool,
        }
        impl ::daml_type_rep::built_in_types::DamlValue for Inspect {}
        impl ::daml_type_rep::lapi_access::LapiAccess for Inspect {
            fn to_lapi_value(&self) -> ::ledger_api::v2::Value {
                ::ledger_api::v2::Value {
                    sum: ::core::option::Option::Some(
                        ::ledger_api::v2::value::Sum::Record(::ledger_api::v2::Record {
                            record_id: ::core::option::Option::None,
                            fields: ::std::vec![
                                ::ledger_api::v2::RecordField { label : "verbose"
                                .to_string(), value :
                                ::core::option::Option::Some(::daml_type_rep::lapi_access::LapiAccess::to_lapi_value(&
                                self.verbose)), },
                            ],
                        }),
                    ),
                }
            }
            #[allow(unused_variables)]
            fn from_lapi_value(
                value: &::ledger_api::v2::Value,
            ) -> ::core::option::Option<Self> {
                let ::core::option::Option::Some(
                    ::ledger_api::v2::value::Sum::Record(rec),
                ) = &value.sum else {
                    return ::core::option::Option::None;
                };
                ::core::option::Option::Some(Self {
                    verbose: {
                        let v = rec
                            .fields
                            .iter()
                            .find(|f| f.label == "verbose")
                            .or_else(|| {
                                rec.fields.get(0usize).filter(|f| f.label.is_empty())
                            })
                            .and_then(|f| f.value.as_ref())?;
                        <DamlBool as ::daml_type_rep::lapi_access::LapiAccess>::from_lapi_value(
                            v,
                        )?
                    },
                })
            }
        }
        #[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, serde::Serialize)]
        pub struct Split {
            #[serde(rename = "splitQuantity")]
            pub split_quantity: DamlDecimal,
        }
        impl ::daml_type_rep::built_in_types::DamlValue for Split {}
        impl ::daml_type_rep::lapi_access::LapiAccess for Split {
            fn to_lapi_value(&self) -> ::ledger_api::v2::Value {
                ::ledger_api::v2::Value {
                    sum: ::core::option::Option::Some(
                        ::ledger_api::v2::value::Sum::Record(::ledger_api::v2::Record {
                            record_id: ::core::option::Option::None,
                            fields: ::std::vec![
                                ::ledger_api::v2::RecordField { label : "splitQuantity"
                                .to_string(), value :
                                ::core::option::Option::Some(::daml_type_rep::lapi_access::LapiAccess::to_lapi_value(&
                                self.split_quantity)), },
                            ],
                        }),
                    ),
                }
            }
            #[allow(unused_variables)]
            fn from_lapi_value(
                value: &::ledger_api::v2::Value,
            ) -> ::core::option::Option<Self> {
                let ::core::option::Option::Some(
                    ::ledger_api::v2::value::Sum::Record(rec),
                ) = &value.sum else {
                    return ::core::option::Option::None;
                };
                ::core::option::Option::Some(Self {
                    split_quantity: {
                        let v = rec
                            .fields
                            .iter()
                            .find(|f| f.label == "splitQuantity")
                            .or_else(|| {
                                rec.fields.get(0usize).filter(|f| f.label.is_empty())
                            })
                            .and_then(|f| f.value.as_ref())?;
                        <DamlDecimal as ::daml_type_rep::lapi_access::LapiAccess>::from_lapi_value(
                            v,
                        )?
                    },
                })
            }
        }
        #[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, serde::Serialize)]
        pub struct Token {
            pub issuer: DamlParty,
            pub owner: DamlParty,
            pub label: DamlText,
            pub quantity: DamlDecimal,
            pub price: DamlDecimal,
            pub tags: DamlList<DamlText>,
            pub note: DamlOptional<DamlText>,
            pub status: Status,
            pub detail: Detail,
            pub count: DamlInt,
            pub flag: DamlBool,
            #[serde(rename = "issuedAt")]
            pub issued_at: DamlTimestamp,
            pub due: DamlDate,
            pub attributes: DamlTextMap<DamlText>,
            pub scores: DamlMap<DamlText, DamlInt>,
        }
        impl ::daml_type_rep::built_in_types::DamlValue for Token {}
        impl ::daml_type_rep::lapi_access::LapiAccess for Token {
            fn to_lapi_value(&self) -> ::ledger_api::v2::Value {
                ::ledger_api::v2::Value {
                    sum: ::core::option::Option::Some(
                        ::ledger_api::v2::value::Sum::Record(::ledger_api::v2::Record {
                            record_id: ::core::option::Option::None,
                            fields: ::std::vec![
                                ::ledger_api::v2::RecordField { label : "issuer"
                                .to_string(), value :
                                ::core::option::Option::Some(::daml_type_rep::lapi_access::LapiAccess::to_lapi_value(&
                                self.issuer)), }, ::ledger_api::v2::RecordField { label :
                                "owner".to_string(), value :
                                ::core::option::Option::Some(::daml_type_rep::lapi_access::LapiAccess::to_lapi_value(&
                                self.owner)), }, ::ledger_api::v2::RecordField { label :
                                "label".to_string(), value :
                                ::core::option::Option::Some(::daml_type_rep::lapi_access::LapiAccess::to_lapi_value(&
                                self.label)), }, ::ledger_api::v2::RecordField { label :
                                "quantity".to_string(), value :
                                ::core::option::Option::Some(::daml_type_rep::lapi_access::LapiAccess::to_lapi_value(&
                                self.quantity)), }, ::ledger_api::v2::RecordField { label :
                                "price".to_string(), value :
                                ::core::option::Option::Some(::daml_type_rep::lapi_access::LapiAccess::to_lapi_value(&
                                self.price)), }, ::ledger_api::v2::RecordField { label :
                                "tags".to_string(), value :
                                ::core::option::Option::Some(::daml_type_rep::lapi_access::LapiAccess::to_lapi_value(&
                                self.tags)), }, ::ledger_api::v2::RecordField { label :
                                "note".to_string(), value :
                                ::core::option::Option::Some(::daml_type_rep::lapi_access::LapiAccess::to_lapi_value(&
                                self.note)), }, ::ledger_api::v2::RecordField { label :
                                "status".to_string(), value :
                                ::core::option::Option::Some(::daml_type_rep::lapi_access::LapiAccess::to_lapi_value(&
                                self.status)), }, ::ledger_api::v2::RecordField { label :
                                "detail".to_string(), value :
                                ::core::option::Option::Some(::daml_type_rep::lapi_access::LapiAccess::to_lapi_value(&
                                self.detail)), }, ::ledger_api::v2::RecordField { label :
                                "count".to_string(), value :
                                ::core::option::Option::Some(::daml_type_rep::lapi_access::LapiAccess::to_lapi_value(&
                                self.count)), }, ::ledger_api::v2::RecordField { label :
                                "flag".to_string(), value :
                                ::core::option::Option::Some(::daml_type_rep::lapi_access::LapiAccess::to_lapi_value(&
                                self.flag)), }, ::ledger_api::v2::RecordField { label :
                                "issuedAt".to_string(), value :
                                ::core::option::Option::Some(::daml_type_rep::lapi_access::LapiAccess::to_lapi_value(&
                                self.issued_at)), }, ::ledger_api::v2::RecordField { label :
                                "due".to_string(), value :
                                ::core::option::Option::Some(::daml_type_rep::lapi_access::LapiAccess::to_lapi_value(&
                                self.due)), }, ::ledger_api::v2::RecordField { label :
                                "attributes".to_string(), value :
                                ::core::option::Option::Some(::daml_type_rep::lapi_access::LapiAccess::to_lapi_value(&
                                self.attributes)), }, ::ledger_api::v2::RecordField { label
                                : "scores".to_string(), value :
                                ::core::option::Option::Some(::daml_type_rep::lapi_access::LapiAccess::to_lapi_value(&
                                self.scores)), },
                            ],
                        }),
                    ),
                }
            }
            #[allow(unused_variables)]
            fn from_lapi_value(
                value: &::ledger_api::v2::Value,
            ) -> ::core::option::Option<Self> {
                let ::core::option::Option::Some(
                    ::ledger_api::v2::value::Sum::Record(rec),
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
                        <DamlParty as ::daml_type_rep::lapi_access::LapiAccess>::from_lapi_value(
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
                        <DamlParty as ::daml_type_rep::lapi_access::LapiAccess>::from_lapi_value(
                            v,
                        )?
                    },
                    label: {
                        let v = rec
                            .fields
                            .iter()
                            .find(|f| f.label == "label")
                            .or_else(|| {
                                rec.fields.get(2usize).filter(|f| f.label.is_empty())
                            })
                            .and_then(|f| f.value.as_ref())?;
                        <DamlText as ::daml_type_rep::lapi_access::LapiAccess>::from_lapi_value(
                            v,
                        )?
                    },
                    quantity: {
                        let v = rec
                            .fields
                            .iter()
                            .find(|f| f.label == "quantity")
                            .or_else(|| {
                                rec.fields.get(3usize).filter(|f| f.label.is_empty())
                            })
                            .and_then(|f| f.value.as_ref())?;
                        <DamlDecimal as ::daml_type_rep::lapi_access::LapiAccess>::from_lapi_value(
                            v,
                        )?
                    },
                    price: {
                        let v = rec
                            .fields
                            .iter()
                            .find(|f| f.label == "price")
                            .or_else(|| {
                                rec.fields.get(4usize).filter(|f| f.label.is_empty())
                            })
                            .and_then(|f| f.value.as_ref())?;
                        <DamlDecimal as ::daml_type_rep::lapi_access::LapiAccess>::from_lapi_value(
                            v,
                        )?
                    },
                    tags: {
                        let v = rec
                            .fields
                            .iter()
                            .find(|f| f.label == "tags")
                            .or_else(|| {
                                rec.fields.get(5usize).filter(|f| f.label.is_empty())
                            })
                            .and_then(|f| f.value.as_ref())?;
                        <DamlList<
                            DamlText,
                        > as ::daml_type_rep::lapi_access::LapiAccess>::from_lapi_value(
                            v,
                        )?
                    },
                    note: match rec
                        .fields
                        .iter()
                        .find(|f| f.label == "note")
                        .or_else(|| {
                            rec.fields.get(6usize).filter(|f| f.label.is_empty())
                        })
                        .and_then(|f| f.value.as_ref())
                    {
                        ::core::option::Option::Some(v) => {
                            <DamlOptional<
                                DamlText,
                            > as ::daml_type_rep::lapi_access::LapiAccess>::from_lapi_value(
                                v,
                            )?
                        }
                        ::core::option::Option::None => {
                            ::daml_type_rep::built_in_types::DamlOptional::new(
                                ::core::option::Option::None,
                            )
                        }
                    },
                    status: {
                        let v = rec
                            .fields
                            .iter()
                            .find(|f| f.label == "status")
                            .or_else(|| {
                                rec.fields.get(7usize).filter(|f| f.label.is_empty())
                            })
                            .and_then(|f| f.value.as_ref())?;
                        <Status as ::daml_type_rep::lapi_access::LapiAccess>::from_lapi_value(
                            v,
                        )?
                    },
                    detail: {
                        let v = rec
                            .fields
                            .iter()
                            .find(|f| f.label == "detail")
                            .or_else(|| {
                                rec.fields.get(8usize).filter(|f| f.label.is_empty())
                            })
                            .and_then(|f| f.value.as_ref())?;
                        <Detail as ::daml_type_rep::lapi_access::LapiAccess>::from_lapi_value(
                            v,
                        )?
                    },
                    count: {
                        let v = rec
                            .fields
                            .iter()
                            .find(|f| f.label == "count")
                            .or_else(|| {
                                rec.fields.get(9usize).filter(|f| f.label.is_empty())
                            })
                            .and_then(|f| f.value.as_ref())?;
                        <DamlInt as ::daml_type_rep::lapi_access::LapiAccess>::from_lapi_value(
                            v,
                        )?
                    },
                    flag: {
                        let v = rec
                            .fields
                            .iter()
                            .find(|f| f.label == "flag")
                            .or_else(|| {
                                rec.fields.get(10usize).filter(|f| f.label.is_empty())
                            })
                            .and_then(|f| f.value.as_ref())?;
                        <DamlBool as ::daml_type_rep::lapi_access::LapiAccess>::from_lapi_value(
                            v,
                        )?
                    },
                    issued_at: {
                        let v = rec
                            .fields
                            .iter()
                            .find(|f| f.label == "issuedAt")
                            .or_else(|| {
                                rec.fields.get(11usize).filter(|f| f.label.is_empty())
                            })
                            .and_then(|f| f.value.as_ref())?;
                        <DamlTimestamp as ::daml_type_rep::lapi_access::LapiAccess>::from_lapi_value(
                            v,
                        )?
                    },
                    due: {
                        let v = rec
                            .fields
                            .iter()
                            .find(|f| f.label == "due")
                            .or_else(|| {
                                rec.fields.get(12usize).filter(|f| f.label.is_empty())
                            })
                            .and_then(|f| f.value.as_ref())?;
                        <DamlDate as ::daml_type_rep::lapi_access::LapiAccess>::from_lapi_value(
                            v,
                        )?
                    },
                    attributes: {
                        let v = rec
                            .fields
                            .iter()
                            .find(|f| f.label == "attributes")
                            .or_else(|| {
                                rec.fields.get(13usize).filter(|f| f.label.is_empty())
                            })
                            .and_then(|f| f.value.as_ref())?;
                        <DamlTextMap<
                            DamlText,
                        > as ::daml_type_rep::lapi_access::LapiAccess>::from_lapi_value(
                            v,
                        )?
                    },
                    scores: {
                        let v = rec
                            .fields
                            .iter()
                            .find(|f| f.label == "scores")
                            .or_else(|| {
                                rec.fields.get(14usize).filter(|f| f.label.is_empty())
                            })
                            .and_then(|f| f.value.as_ref())?;
                        <DamlMap<
                            DamlText,
                            DamlInt,
                        > as ::daml_type_rep::lapi_access::LapiAccess>::from_lapi_value(
                            v,
                        )?
                    },
                })
            }
        }
        impl ::daml_type_rep::lapi_access::ToCreateArguments for Token {
            fn to_create_arguments(&self) -> ::ledger_api::v2::Record {
                ::ledger_api::v2::Record {
                    record_id: ::core::option::Option::None,
                    fields: ::std::vec![
                        ::ledger_api::v2::RecordField { label : "issuer".to_string(),
                        value :
                        ::core::option::Option::Some(::daml_type_rep::lapi_access::LapiAccess::to_lapi_value(&
                        self.issuer)), }, ::ledger_api::v2::RecordField { label : "owner"
                        .to_string(), value :
                        ::core::option::Option::Some(::daml_type_rep::lapi_access::LapiAccess::to_lapi_value(&
                        self.owner)), }, ::ledger_api::v2::RecordField { label : "label"
                        .to_string(), value :
                        ::core::option::Option::Some(::daml_type_rep::lapi_access::LapiAccess::to_lapi_value(&
                        self.label)), }, ::ledger_api::v2::RecordField { label :
                        "quantity".to_string(), value :
                        ::core::option::Option::Some(::daml_type_rep::lapi_access::LapiAccess::to_lapi_value(&
                        self.quantity)), }, ::ledger_api::v2::RecordField { label :
                        "price".to_string(), value :
                        ::core::option::Option::Some(::daml_type_rep::lapi_access::LapiAccess::to_lapi_value(&
                        self.price)), }, ::ledger_api::v2::RecordField { label : "tags"
                        .to_string(), value :
                        ::core::option::Option::Some(::daml_type_rep::lapi_access::LapiAccess::to_lapi_value(&
                        self.tags)), }, ::ledger_api::v2::RecordField { label : "note"
                        .to_string(), value :
                        ::core::option::Option::Some(::daml_type_rep::lapi_access::LapiAccess::to_lapi_value(&
                        self.note)), }, ::ledger_api::v2::RecordField { label : "status"
                        .to_string(), value :
                        ::core::option::Option::Some(::daml_type_rep::lapi_access::LapiAccess::to_lapi_value(&
                        self.status)), }, ::ledger_api::v2::RecordField { label :
                        "detail".to_string(), value :
                        ::core::option::Option::Some(::daml_type_rep::lapi_access::LapiAccess::to_lapi_value(&
                        self.detail)), }, ::ledger_api::v2::RecordField { label : "count"
                        .to_string(), value :
                        ::core::option::Option::Some(::daml_type_rep::lapi_access::LapiAccess::to_lapi_value(&
                        self.count)), }, ::ledger_api::v2::RecordField { label : "flag"
                        .to_string(), value :
                        ::core::option::Option::Some(::daml_type_rep::lapi_access::LapiAccess::to_lapi_value(&
                        self.flag)), }, ::ledger_api::v2::RecordField { label :
                        "issuedAt".to_string(), value :
                        ::core::option::Option::Some(::daml_type_rep::lapi_access::LapiAccess::to_lapi_value(&
                        self.issued_at)), }, ::ledger_api::v2::RecordField { label :
                        "due".to_string(), value :
                        ::core::option::Option::Some(::daml_type_rep::lapi_access::LapiAccess::to_lapi_value(&
                        self.due)), }, ::ledger_api::v2::RecordField { label :
                        "attributes".to_string(), value :
                        ::core::option::Option::Some(::daml_type_rep::lapi_access::LapiAccess::to_lapi_value(&
                        self.attributes)), }, ::ledger_api::v2::RecordField { label :
                        "scores".to_string(), value :
                        ::core::option::Option::Some(::daml_type_rep::lapi_access::LapiAccess::to_lapi_value(&
                        self.scores)), },
                    ],
                }
            }
        }
        impl ::daml_codegen_runtime::HasTypeId for Token {
            const TYPE_ID: ::daml_codegen_runtime::TypeId = ::daml_codegen_runtime::TypeId {
                package_id: "e5bacc3cc0d6a1daa54b8d7eecfe93faecb78888e14abb5786aea5b1c67a7119",
                package_name: "daml-e2e",
                package_version: "1.0.0",
                module_name: "Main",
                entity_name: "Token",
            };
        }
        impl ::daml_codegen_runtime::Template for Token {}
        impl Token {
            ///The `Archive` choice (consuming).
            #[allow(non_upper_case_globals)]
            pub const CHOICE_Archive: ::daml_codegen_runtime::Choice<
                Self,
                super::super::ghc_stdlib_da_internal_template::da::internal::template::Archive,
                DamlUnit,
            > = ::daml_codegen_runtime::Choice::new("Archive", true);
            ///The `Freeze` choice (consuming).
            #[allow(non_upper_case_globals)]
            pub const CHOICE_Freeze: ::daml_codegen_runtime::Choice<
                Self,
                Freeze,
                ::daml_codegen_runtime::ContractId<Token>,
            > = ::daml_codegen_runtime::Choice::new("Freeze", true);
            ///The `Inspect` choice (non-consuming).
            #[allow(non_upper_case_globals)]
            pub const CHOICE_Inspect: ::daml_codegen_runtime::Choice<
                Self,
                Inspect,
                Detail,
            > = ::daml_codegen_runtime::Choice::new("Inspect", false);
            ///The `Split` choice (consuming).
            #[allow(non_upper_case_globals)]
            pub const CHOICE_Split: ::daml_codegen_runtime::Choice<
                Self,
                Split,
                super::super::daml_prim_da_types::da::types::Tuple2<
                    ::daml_codegen_runtime::ContractId<Token>,
                    ::daml_codegen_runtime::ContractId<Token>,
                >,
            > = ::daml_codegen_runtime::Choice::new("Split", true);
        }
        impl ::daml_codegen_runtime::Implements<
            super::super::daml_e2e_interfaces::asset::Asset,
        > for Token {}
        #[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, serde::Serialize)]
        pub struct Range {
            pub low: DamlInt,
            pub high: DamlInt,
        }
        impl ::daml_type_rep::built_in_types::DamlValue for Range {}
        impl ::daml_type_rep::lapi_access::LapiAccess for Range {
            fn to_lapi_value(&self) -> ::ledger_api::v2::Value {
                ::ledger_api::v2::Value {
                    sum: ::core::option::Option::Some(
                        ::ledger_api::v2::value::Sum::Record(::ledger_api::v2::Record {
                            record_id: ::core::option::Option::None,
                            fields: ::std::vec![
                                ::ledger_api::v2::RecordField { label : "low".to_string(),
                                value :
                                ::core::option::Option::Some(::daml_type_rep::lapi_access::LapiAccess::to_lapi_value(&
                                self.low)), }, ::ledger_api::v2::RecordField { label :
                                "high".to_string(), value :
                                ::core::option::Option::Some(::daml_type_rep::lapi_access::LapiAccess::to_lapi_value(&
                                self.high)), },
                            ],
                        }),
                    ),
                }
            }
            #[allow(unused_variables)]
            fn from_lapi_value(
                value: &::ledger_api::v2::Value,
            ) -> ::core::option::Option<Self> {
                let ::core::option::Option::Some(
                    ::ledger_api::v2::value::Sum::Record(rec),
                ) = &value.sum else {
                    return ::core::option::Option::None;
                };
                ::core::option::Option::Some(Self {
                    low: {
                        let v = rec
                            .fields
                            .iter()
                            .find(|f| f.label == "low")
                            .or_else(|| {
                                rec.fields.get(0usize).filter(|f| f.label.is_empty())
                            })
                            .and_then(|f| f.value.as_ref())?;
                        <DamlInt as ::daml_type_rep::lapi_access::LapiAccess>::from_lapi_value(
                            v,
                        )?
                    },
                    high: {
                        let v = rec
                            .fields
                            .iter()
                            .find(|f| f.label == "high")
                            .or_else(|| {
                                rec.fields.get(1usize).filter(|f| f.label.is_empty())
                            })
                            .and_then(|f| f.value.as_ref())?;
                        <DamlInt as ::daml_type_rep::lapi_access::LapiAccess>::from_lapi_value(
                            v,
                        )?
                    },
                })
            }
        }
        #[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, serde::Serialize)]
        pub enum Detail {
            Amount(DamlDecimal),
            Memo(DamlText),
            Range(Range),
        }
        impl ::daml_type_rep::built_in_types::DamlValue for Detail {}
        impl ::daml_type_rep::lapi_access::LapiAccess for Detail {
            fn to_lapi_value(&self) -> ::ledger_api::v2::Value {
                let (constructor, value): (&str, ::ledger_api::v2::Value) = match self {
                    Self::Amount(payload) => {
                        (
                            "Amount",
                            ::daml_type_rep::lapi_access::LapiAccess::to_lapi_value(
                                &*payload,
                            ),
                        )
                    }
                    Self::Memo(payload) => {
                        (
                            "Memo",
                            ::daml_type_rep::lapi_access::LapiAccess::to_lapi_value(
                                &*payload,
                            ),
                        )
                    }
                    Self::Range(payload) => {
                        (
                            "Range",
                            ::daml_type_rep::lapi_access::LapiAccess::to_lapi_value(
                                &*payload,
                            ),
                        )
                    }
                };
                ::ledger_api::v2::Value {
                    sum: ::core::option::Option::Some(
                        ::ledger_api::v2::value::Sum::Variant(
                            ::std::boxed::Box::new(::ledger_api::v2::Variant {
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
                value: &::ledger_api::v2::Value,
            ) -> ::core::option::Option<Self> {
                let ::core::option::Option::Some(
                    ::ledger_api::v2::value::Sum::Variant(var),
                ) = &value.sum else {
                    return ::core::option::Option::None;
                };
                match var.constructor.as_str() {
                    "Amount" => {
                        let payload = var.value.as_deref()?;
                        ::core::option::Option::Some(
                            Self::Amount(
                                <DamlDecimal as ::daml_type_rep::lapi_access::LapiAccess>::from_lapi_value(
                                    payload,
                                )?,
                            ),
                        )
                    }
                    "Memo" => {
                        let payload = var.value.as_deref()?;
                        ::core::option::Option::Some(
                            Self::Memo(
                                <DamlText as ::daml_type_rep::lapi_access::LapiAccess>::from_lapi_value(
                                    payload,
                                )?,
                            ),
                        )
                    }
                    "Range" => {
                        let payload = var.value.as_deref()?;
                        ::core::option::Option::Some(
                            Self::Range(
                                <Range as ::daml_type_rep::lapi_access::LapiAccess>::from_lapi_value(
                                    payload,
                                )?,
                            ),
                        )
                    }
                    _ => ::core::option::Option::None,
                }
            }
        }
        #[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, serde::Serialize)]
        pub enum Status {
            Active,
            Frozen,
        }
        impl ::daml_type_rep::built_in_types::DamlValue for Status {}
        impl ::daml_type_rep::lapi_access::LapiAccess for Status {
            fn to_lapi_value(&self) -> ::ledger_api::v2::Value {
                let constructor = match self {
                    Self::Active => "Active",
                    Self::Frozen => "Frozen",
                };
                ::ledger_api::v2::Value {
                    sum: ::core::option::Option::Some(
                        ::ledger_api::v2::value::Sum::Enum(::ledger_api::v2::Enum {
                            enum_id: ::core::option::Option::None,
                            constructor: constructor.to_string(),
                        }),
                    ),
                }
            }
            fn from_lapi_value(
                value: &::ledger_api::v2::Value,
            ) -> ::core::option::Option<Self> {
                let ::core::option::Option::Some(
                    ::ledger_api::v2::value::Sum::Enum(e),
                ) = &value.sum else {
                    return ::core::option::Option::None;
                };
                match e.constructor.as_str() {
                    "Active" => ::core::option::Option::Some(Self::Active),
                    "Frozen" => ::core::option::Option::Some(Self::Frozen),
                    _ => ::core::option::Option::None,
                }
            }
        }
    }
}
#[allow(non_snake_case, non_camel_case_types, unused_imports, dead_code)]
pub mod daml_e2e_interfaces {
    #[allow(non_snake_case, non_camel_case_types, unused_imports, dead_code)]
    pub mod asset {
        use daml_type_rep::built_in_types::*;
        use daml_type_rep::lapi_access::LapiAccess as _;
        use daml_type_rep::lapi_access::ToCreateArguments as _;
        #[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, serde::Serialize)]
        pub struct Relabel {
            #[serde(rename = "newLabel")]
            pub new_label: DamlText,
        }
        impl ::daml_type_rep::built_in_types::DamlValue for Relabel {}
        impl ::daml_type_rep::lapi_access::LapiAccess for Relabel {
            fn to_lapi_value(&self) -> ::ledger_api::v2::Value {
                ::ledger_api::v2::Value {
                    sum: ::core::option::Option::Some(
                        ::ledger_api::v2::value::Sum::Record(::ledger_api::v2::Record {
                            record_id: ::core::option::Option::None,
                            fields: ::std::vec![
                                ::ledger_api::v2::RecordField { label : "newLabel"
                                .to_string(), value :
                                ::core::option::Option::Some(::daml_type_rep::lapi_access::LapiAccess::to_lapi_value(&
                                self.new_label)), },
                            ],
                        }),
                    ),
                }
            }
            #[allow(unused_variables)]
            fn from_lapi_value(
                value: &::ledger_api::v2::Value,
            ) -> ::core::option::Option<Self> {
                let ::core::option::Option::Some(
                    ::ledger_api::v2::value::Sum::Record(rec),
                ) = &value.sum else {
                    return ::core::option::Option::None;
                };
                ::core::option::Option::Some(Self {
                    new_label: {
                        let v = rec
                            .fields
                            .iter()
                            .find(|f| f.label == "newLabel")
                            .or_else(|| {
                                rec.fields.get(0usize).filter(|f| f.label.is_empty())
                            })
                            .and_then(|f| f.value.as_ref())?;
                        <DamlText as ::daml_type_rep::lapi_access::LapiAccess>::from_lapi_value(
                            v,
                        )?
                    },
                })
            }
        }
        #[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, serde::Serialize)]
        pub struct Describe {
            pub prefix: DamlText,
        }
        impl ::daml_type_rep::built_in_types::DamlValue for Describe {}
        impl ::daml_type_rep::lapi_access::LapiAccess for Describe {
            fn to_lapi_value(&self) -> ::ledger_api::v2::Value {
                ::ledger_api::v2::Value {
                    sum: ::core::option::Option::Some(
                        ::ledger_api::v2::value::Sum::Record(::ledger_api::v2::Record {
                            record_id: ::core::option::Option::None,
                            fields: ::std::vec![
                                ::ledger_api::v2::RecordField { label : "prefix"
                                .to_string(), value :
                                ::core::option::Option::Some(::daml_type_rep::lapi_access::LapiAccess::to_lapi_value(&
                                self.prefix)), },
                            ],
                        }),
                    ),
                }
            }
            #[allow(unused_variables)]
            fn from_lapi_value(
                value: &::ledger_api::v2::Value,
            ) -> ::core::option::Option<Self> {
                let ::core::option::Option::Some(
                    ::ledger_api::v2::value::Sum::Record(rec),
                ) = &value.sum else {
                    return ::core::option::Option::None;
                };
                ::core::option::Option::Some(Self {
                    prefix: {
                        let v = rec
                            .fields
                            .iter()
                            .find(|f| f.label == "prefix")
                            .or_else(|| {
                                rec.fields.get(0usize).filter(|f| f.label.is_empty())
                            })
                            .and_then(|f| f.value.as_ref())?;
                        <DamlText as ::daml_type_rep::lapi_access::LapiAccess>::from_lapi_value(
                            v,
                        )?
                    },
                })
            }
        }
        #[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, serde::Serialize)]
        pub struct AssetView {
            pub owner: DamlParty,
            pub label: DamlText,
            pub quantity: DamlDecimal,
            pub kind: Kind,
            pub tags: DamlList<DamlText>,
            pub note: DamlOptional<DamlText>,
        }
        impl ::daml_type_rep::built_in_types::DamlValue for AssetView {}
        impl ::daml_type_rep::lapi_access::LapiAccess for AssetView {
            fn to_lapi_value(&self) -> ::ledger_api::v2::Value {
                ::ledger_api::v2::Value {
                    sum: ::core::option::Option::Some(
                        ::ledger_api::v2::value::Sum::Record(::ledger_api::v2::Record {
                            record_id: ::core::option::Option::None,
                            fields: ::std::vec![
                                ::ledger_api::v2::RecordField { label : "owner".to_string(),
                                value :
                                ::core::option::Option::Some(::daml_type_rep::lapi_access::LapiAccess::to_lapi_value(&
                                self.owner)), }, ::ledger_api::v2::RecordField { label :
                                "label".to_string(), value :
                                ::core::option::Option::Some(::daml_type_rep::lapi_access::LapiAccess::to_lapi_value(&
                                self.label)), }, ::ledger_api::v2::RecordField { label :
                                "quantity".to_string(), value :
                                ::core::option::Option::Some(::daml_type_rep::lapi_access::LapiAccess::to_lapi_value(&
                                self.quantity)), }, ::ledger_api::v2::RecordField { label :
                                "kind".to_string(), value :
                                ::core::option::Option::Some(::daml_type_rep::lapi_access::LapiAccess::to_lapi_value(&
                                self.kind)), }, ::ledger_api::v2::RecordField { label :
                                "tags".to_string(), value :
                                ::core::option::Option::Some(::daml_type_rep::lapi_access::LapiAccess::to_lapi_value(&
                                self.tags)), }, ::ledger_api::v2::RecordField { label :
                                "note".to_string(), value :
                                ::core::option::Option::Some(::daml_type_rep::lapi_access::LapiAccess::to_lapi_value(&
                                self.note)), },
                            ],
                        }),
                    ),
                }
            }
            #[allow(unused_variables)]
            fn from_lapi_value(
                value: &::ledger_api::v2::Value,
            ) -> ::core::option::Option<Self> {
                let ::core::option::Option::Some(
                    ::ledger_api::v2::value::Sum::Record(rec),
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
                        <DamlParty as ::daml_type_rep::lapi_access::LapiAccess>::from_lapi_value(
                            v,
                        )?
                    },
                    label: {
                        let v = rec
                            .fields
                            .iter()
                            .find(|f| f.label == "label")
                            .or_else(|| {
                                rec.fields.get(1usize).filter(|f| f.label.is_empty())
                            })
                            .and_then(|f| f.value.as_ref())?;
                        <DamlText as ::daml_type_rep::lapi_access::LapiAccess>::from_lapi_value(
                            v,
                        )?
                    },
                    quantity: {
                        let v = rec
                            .fields
                            .iter()
                            .find(|f| f.label == "quantity")
                            .or_else(|| {
                                rec.fields.get(2usize).filter(|f| f.label.is_empty())
                            })
                            .and_then(|f| f.value.as_ref())?;
                        <DamlDecimal as ::daml_type_rep::lapi_access::LapiAccess>::from_lapi_value(
                            v,
                        )?
                    },
                    kind: {
                        let v = rec
                            .fields
                            .iter()
                            .find(|f| f.label == "kind")
                            .or_else(|| {
                                rec.fields.get(3usize).filter(|f| f.label.is_empty())
                            })
                            .and_then(|f| f.value.as_ref())?;
                        <Kind as ::daml_type_rep::lapi_access::LapiAccess>::from_lapi_value(
                            v,
                        )?
                    },
                    tags: {
                        let v = rec
                            .fields
                            .iter()
                            .find(|f| f.label == "tags")
                            .or_else(|| {
                                rec.fields.get(4usize).filter(|f| f.label.is_empty())
                            })
                            .and_then(|f| f.value.as_ref())?;
                        <DamlList<
                            DamlText,
                        > as ::daml_type_rep::lapi_access::LapiAccess>::from_lapi_value(
                            v,
                        )?
                    },
                    note: match rec
                        .fields
                        .iter()
                        .find(|f| f.label == "note")
                        .or_else(|| {
                            rec.fields.get(5usize).filter(|f| f.label.is_empty())
                        })
                        .and_then(|f| f.value.as_ref())
                    {
                        ::core::option::Option::Some(v) => {
                            <DamlOptional<
                                DamlText,
                            > as ::daml_type_rep::lapi_access::LapiAccess>::from_lapi_value(
                                v,
                            )?
                        }
                        ::core::option::Option::None => {
                            ::daml_type_rep::built_in_types::DamlOptional::new(
                                ::core::option::Option::None,
                            )
                        }
                    },
                })
            }
        }
        #[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, serde::Serialize)]
        pub enum Kind {
            Fungible,
            Unique,
        }
        impl ::daml_type_rep::built_in_types::DamlValue for Kind {}
        impl ::daml_type_rep::lapi_access::LapiAccess for Kind {
            fn to_lapi_value(&self) -> ::ledger_api::v2::Value {
                let constructor = match self {
                    Self::Fungible => "Fungible",
                    Self::Unique => "Unique",
                };
                ::ledger_api::v2::Value {
                    sum: ::core::option::Option::Some(
                        ::ledger_api::v2::value::Sum::Enum(::ledger_api::v2::Enum {
                            enum_id: ::core::option::Option::None,
                            constructor: constructor.to_string(),
                        }),
                    ),
                }
            }
            fn from_lapi_value(
                value: &::ledger_api::v2::Value,
            ) -> ::core::option::Option<Self> {
                let ::core::option::Option::Some(
                    ::ledger_api::v2::value::Sum::Enum(e),
                ) = &value.sum else {
                    return ::core::option::Option::None;
                };
                match e.constructor.as_str() {
                    "Fungible" => ::core::option::Option::Some(Self::Fungible),
                    "Unique" => ::core::option::Option::Some(Self::Unique),
                    _ => ::core::option::Option::None,
                }
            }
        }
        ///The Daml interface `Asset`. It has no values: hold it as a `ContractId<Asset>` or read its view (`AssetView`).
        #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, serde::Serialize)]
        pub enum Asset {}
        impl ::daml_codegen_runtime::HasTypeId for Asset {
            const TYPE_ID: ::daml_codegen_runtime::TypeId = ::daml_codegen_runtime::TypeId {
                package_id: "a39ab43b2055bf5fcbd5afdab6ede5d3dd42aaa3ebcfd647c98f62c46873f903",
                package_name: "daml-e2e-interfaces",
                package_version: "1.0.0",
                module_name: "Asset",
                entity_name: "Asset",
            };
        }
        impl ::daml_codegen_runtime::Interface for Asset {
            type View = AssetView;
        }
        impl Asset {
            ///The `Archive` choice (consuming).
            #[allow(non_upper_case_globals)]
            pub const CHOICE_Archive: ::daml_codegen_runtime::Choice<
                Self,
                super::super::ghc_stdlib_da_internal_template::da::internal::template::Archive,
                DamlUnit,
            > = ::daml_codegen_runtime::Choice::new("Archive", true);
            ///The `Describe` choice (non-consuming).
            #[allow(non_upper_case_globals)]
            pub const CHOICE_Describe: ::daml_codegen_runtime::Choice<
                Self,
                Describe,
                DamlText,
            > = ::daml_codegen_runtime::Choice::new("Describe", false);
            ///The `Relabel` choice (consuming).
            #[allow(non_upper_case_globals)]
            pub const CHOICE_Relabel: ::daml_codegen_runtime::Choice<
                Self,
                Relabel,
                ::daml_codegen_runtime::ContractId<Asset>,
            > = ::daml_codegen_runtime::Choice::new("Relabel", true);
        }
    }
}
#[allow(non_snake_case, non_camel_case_types, unused_imports, dead_code)]
pub mod daml_prim_da_types {
    #[allow(non_snake_case, non_camel_case_types, unused_imports, dead_code)]
    pub mod da {
        #[allow(non_snake_case, non_camel_case_types, unused_imports, dead_code)]
        pub mod types {
            use daml_type_rep::built_in_types::*;
            use daml_type_rep::lapi_access::LapiAccess as _;
            use daml_type_rep::lapi_access::ToCreateArguments as _;
            #[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, serde::Serialize)]
            pub struct Tuple2<T1, T2> {
                pub _1: T1,
                pub _2: T2,
            }
            impl<T1, T2> ::daml_type_rep::built_in_types::DamlValue for Tuple2<T1, T2> {}
            impl<
                T1: ::daml_type_rep::lapi_access::LapiAccess
                    + ::daml_type_rep::built_in_types::DamlValue,
                T2: ::daml_type_rep::lapi_access::LapiAccess
                    + ::daml_type_rep::built_in_types::DamlValue,
            > ::daml_type_rep::lapi_access::LapiAccess for Tuple2<T1, T2> {
                fn to_lapi_value(&self) -> ::ledger_api::v2::Value {
                    ::ledger_api::v2::Value {
                        sum: ::core::option::Option::Some(
                            ::ledger_api::v2::value::Sum::Record(::ledger_api::v2::Record {
                                record_id: ::core::option::Option::None,
                                fields: ::std::vec![
                                    ::ledger_api::v2::RecordField { label : "_1".to_string(),
                                    value :
                                    ::core::option::Option::Some(::daml_type_rep::lapi_access::LapiAccess::to_lapi_value(&
                                    self._1)), }, ::ledger_api::v2::RecordField { label : "_2"
                                    .to_string(), value :
                                    ::core::option::Option::Some(::daml_type_rep::lapi_access::LapiAccess::to_lapi_value(&
                                    self._2)), },
                                ],
                            }),
                        ),
                    }
                }
                #[allow(unused_variables)]
                fn from_lapi_value(
                    value: &::ledger_api::v2::Value,
                ) -> ::core::option::Option<Self> {
                    let ::core::option::Option::Some(
                        ::ledger_api::v2::value::Sum::Record(rec),
                    ) = &value.sum else {
                        return ::core::option::Option::None;
                    };
                    ::core::option::Option::Some(Self {
                        _1: {
                            let v = rec
                                .fields
                                .iter()
                                .find(|f| f.label == "_1")
                                .or_else(|| {
                                    rec.fields.get(0usize).filter(|f| f.label.is_empty())
                                })
                                .and_then(|f| f.value.as_ref())?;
                            <T1 as ::daml_type_rep::lapi_access::LapiAccess>::from_lapi_value(
                                v,
                            )?
                        },
                        _2: {
                            let v = rec
                                .fields
                                .iter()
                                .find(|f| f.label == "_2")
                                .or_else(|| {
                                    rec.fields.get(1usize).filter(|f| f.label.is_empty())
                                })
                                .and_then(|f| f.value.as_ref())?;
                            <T2 as ::daml_type_rep::lapi_access::LapiAccess>::from_lapi_value(
                                v,
                            )?
                        },
                    })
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
                use daml_type_rep::built_in_types::*;
                use daml_type_rep::lapi_access::LapiAccess as _;
                use daml_type_rep::lapi_access::ToCreateArguments as _;
                #[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, serde::Serialize)]
                pub struct Archive {}
                impl ::daml_type_rep::built_in_types::DamlValue for Archive {}
                impl ::daml_type_rep::lapi_access::LapiAccess for Archive {
                    fn to_lapi_value(&self) -> ::ledger_api::v2::Value {
                        ::ledger_api::v2::Value {
                            sum: ::core::option::Option::Some(
                                ::ledger_api::v2::value::Sum::Record(::ledger_api::v2::Record {
                                    record_id: ::core::option::Option::None,
                                    fields: ::std::vec![],
                                }),
                            ),
                        }
                    }
                    #[allow(unused_variables)]
                    fn from_lapi_value(
                        value: &::ledger_api::v2::Value,
                    ) -> ::core::option::Option<Self> {
                        let ::core::option::Option::Some(
                            ::ledger_api::v2::value::Sum::Record(rec),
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
