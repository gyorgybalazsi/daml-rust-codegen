#[allow(non_snake_case, non_camel_case_types, unused_imports, dead_code)]
pub mod shadowing {
    #[allow(non_snake_case, non_camel_case_types, unused_imports, dead_code)]
    pub mod prelude {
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
        pub struct Option {
            pub value: DamlOptional<DamlInt>,
        }
        impl ::daml_codegen_runtime::daml_type_rep::built_in_types::DamlValue
        for Option {}
        impl ::daml_codegen_runtime::daml_type_rep::lapi_access::LapiAccess for Option {
            fn to_lapi_value(&self) -> ::daml_codegen_runtime::ledger_api::v2::Value {
                ::daml_codegen_runtime::ledger_api::v2::Value {
                    sum: ::core::option::Option::Some(
                        ::daml_codegen_runtime::ledger_api::v2::value::Sum::Record(::daml_codegen_runtime::ledger_api::v2::Record {
                            record_id: ::core::option::Option::None,
                            fields: ::std::vec![
                                ::daml_codegen_runtime::ledger_api::v2::RecordField { label
                                : "value".to_string(), value :
                                ::core::option::Option::Some(::daml_codegen_runtime::daml_type_rep::lapi_access::LapiAccess::to_lapi_value(&
                                self.value)), },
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
                    value: match rec
                        .fields
                        .iter()
                        .find(|f| f.label == "value")
                        .or_else(|| {
                            rec.fields.get(0usize).filter(|f| f.label.is_empty())
                        })
                        .and_then(|f| f.value.as_ref())
                    {
                        ::core::option::Option::Some(v) => {
                            <DamlOptional<
                                DamlInt,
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
        pub struct Box {
            pub label: Option,
            pub inner: Vec,
        }
        impl ::daml_codegen_runtime::daml_type_rep::built_in_types::DamlValue for Box {}
        impl ::daml_codegen_runtime::daml_type_rep::lapi_access::LapiAccess for Box {
            fn to_lapi_value(&self) -> ::daml_codegen_runtime::ledger_api::v2::Value {
                ::daml_codegen_runtime::ledger_api::v2::Value {
                    sum: ::core::option::Option::Some(
                        ::daml_codegen_runtime::ledger_api::v2::value::Sum::Record(::daml_codegen_runtime::ledger_api::v2::Record {
                            record_id: ::core::option::Option::None,
                            fields: ::std::vec![
                                ::daml_codegen_runtime::ledger_api::v2::RecordField { label
                                : "label".to_string(), value :
                                ::core::option::Option::Some(::daml_codegen_runtime::daml_type_rep::lapi_access::LapiAccess::to_lapi_value(&
                                self.label)), },
                                ::daml_codegen_runtime::ledger_api::v2::RecordField { label
                                : "inner".to_string(), value :
                                ::core::option::Option::Some(::daml_codegen_runtime::daml_type_rep::lapi_access::LapiAccess::to_lapi_value(&
                                self.inner)), },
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
                    label: {
                        let v = rec
                            .fields
                            .iter()
                            .find(|f| f.label == "label")
                            .or_else(|| {
                                rec.fields.get(0usize).filter(|f| f.label.is_empty())
                            })
                            .and_then(|f| f.value.as_ref())?;
                        <Option as ::daml_codegen_runtime::daml_type_rep::lapi_access::LapiAccess>::from_lapi_value(
                            v,
                        )?
                    },
                    inner: {
                        let v = rec
                            .fields
                            .iter()
                            .find(|f| f.label == "inner")
                            .or_else(|| {
                                rec.fields.get(1usize).filter(|f| f.label.is_empty())
                            })
                            .and_then(|f| f.value.as_ref())?;
                        <Vec as ::daml_codegen_runtime::daml_type_rep::lapi_access::LapiAccess>::from_lapi_value(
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
        pub struct Some {
            pub x: DamlInt,
        }
        impl ::daml_codegen_runtime::daml_type_rep::built_in_types::DamlValue for Some {}
        impl ::daml_codegen_runtime::daml_type_rep::lapi_access::LapiAccess for Some {
            fn to_lapi_value(&self) -> ::daml_codegen_runtime::ledger_api::v2::Value {
                ::daml_codegen_runtime::ledger_api::v2::Value {
                    sum: ::core::option::Option::Some(
                        ::daml_codegen_runtime::ledger_api::v2::value::Sum::Record(::daml_codegen_runtime::ledger_api::v2::Record {
                            record_id: ::core::option::Option::None,
                            fields: ::std::vec![
                                ::daml_codegen_runtime::ledger_api::v2::RecordField { label
                                : "x".to_string(), value :
                                ::core::option::Option::Some(::daml_codegen_runtime::daml_type_rep::lapi_access::LapiAccess::to_lapi_value(&
                                self.x)), },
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
                    x: {
                        let v = rec
                            .fields
                            .iter()
                            .find(|f| f.label == "x")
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
        pub enum Vec {
            Boxed(::std::boxed::Box<Box>),
            Empty,
        }
        impl ::daml_codegen_runtime::daml_type_rep::built_in_types::DamlValue for Vec {}
        impl ::daml_codegen_runtime::daml_type_rep::lapi_access::LapiAccess for Vec {
            fn to_lapi_value(&self) -> ::daml_codegen_runtime::ledger_api::v2::Value {
                let (
                    constructor,
                    value,
                ): (&str, ::daml_codegen_runtime::ledger_api::v2::Value) = match self {
                    Self::Boxed(payload) => {
                        (
                            "Boxed",
                            ::daml_codegen_runtime::daml_type_rep::lapi_access::LapiAccess::to_lapi_value(
                                &**payload,
                            ),
                        )
                    }
                    Self::Empty => {
                        (
                            "Empty",
                            ::daml_codegen_runtime::ledger_api::v2::Value {
                                sum: ::core::option::Option::Some(
                                    ::daml_codegen_runtime::ledger_api::v2::value::Sum::Unit(()),
                                ),
                            },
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
                    ::daml_codegen_runtime::ledger_api::v2::value::Sum::Variant(var),
                ) = &value.sum else {
                    return ::core::option::Option::None;
                };
                match var.constructor.as_str() {
                    "Boxed" => {
                        let payload = var.value.as_deref()?;
                        ::core::option::Option::Some(
                            Self::Boxed(
                                ::std::boxed::Box::new(
                                    <Box as ::daml_codegen_runtime::daml_type_rep::lapi_access::LapiAccess>::from_lapi_value(
                                        payload,
                                    )?,
                                ),
                            ),
                        )
                    }
                    "Empty" => ::core::option::Option::Some(Self::Empty),
                    _ => ::core::option::Option::None,
                }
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
        pub enum None {
            A,
            B,
        }
        impl ::daml_codegen_runtime::daml_type_rep::built_in_types::DamlValue for None {}
        impl ::daml_codegen_runtime::daml_type_rep::lapi_access::LapiAccess for None {
            fn to_lapi_value(&self) -> ::daml_codegen_runtime::ledger_api::v2::Value {
                let constructor = match self {
                    Self::A => "A",
                    Self::B => "B",
                };
                ::daml_codegen_runtime::ledger_api::v2::Value {
                    sum: ::core::option::Option::Some(
                        ::daml_codegen_runtime::ledger_api::v2::value::Sum::Enum(::daml_codegen_runtime::ledger_api::v2::Enum {
                            enum_id: ::core::option::Option::None,
                            constructor: constructor.to_string(),
                        }),
                    ),
                }
            }
            fn from_lapi_value(
                value: &::daml_codegen_runtime::ledger_api::v2::Value,
            ) -> ::core::option::Option<Self> {
                let ::core::option::Option::Some(
                    ::daml_codegen_runtime::ledger_api::v2::value::Sum::Enum(e),
                ) = &value.sum else {
                    return ::core::option::Option::None;
                };
                match e.constructor.as_str() {
                    "A" => ::core::option::Option::Some(Self::A),
                    "B" => ::core::option::Option::Some(Self::B),
                    _ => ::core::option::Option::None,
                }
            }
        }
    }
}
