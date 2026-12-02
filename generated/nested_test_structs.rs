#[allow(non_snake_case, non_camel_case_types, unused_imports, dead_code)]
pub mod daml_nested_test {
    #[allow(non_snake_case, non_camel_case_types, unused_imports, dead_code)]
    pub mod main {
        use daml_type_rep::built_in_types::*;
        use daml_type_rep::lapi_access::LapiAccess as _;
        use daml_type_rep::lapi_access::ToCreateArguments as _;
        #[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, serde::Serialize)]
        pub struct UpdatePerson {
            #[serde(rename = "newPerson")]
            pub new_person: types::Person,
        }
        impl ::daml_type_rep::built_in_types::DamlValue for UpdatePerson {}
        impl ::daml_type_rep::lapi_access::LapiAccess for UpdatePerson {
            fn to_lapi_value(&self) -> ::ledger_api::v2::Value {
                ::ledger_api::v2::Value {
                    sum: ::core::option::Option::Some(
                        ::ledger_api::v2::value::Sum::Record(::ledger_api::v2::Record {
                            record_id: ::core::option::Option::None,
                            fields: ::std::vec![
                                ::ledger_api::v2::RecordField { label : "newPerson"
                                .to_string(), value :
                                ::core::option::Option::Some(::daml_type_rep::lapi_access::LapiAccess::to_lapi_value(&
                                self.new_person)), },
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
                    new_person: {
                        let v = rec
                            .fields
                            .iter()
                            .find(|f| f.label == "newPerson")
                            .or_else(|| {
                                rec.fields.get(0usize).filter(|f| f.label.is_empty())
                            })
                            .and_then(|f| f.value.as_ref())?;
                        <types::Person as ::daml_type_rep::lapi_access::LapiAccess>::from_lapi_value(
                            v,
                        )?
                    },
                })
            }
        }
        #[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, serde::Serialize)]
        pub struct Registry {
            pub admin: DamlParty,
            pub person: types::Person,
        }
        impl ::daml_type_rep::built_in_types::DamlValue for Registry {}
        impl ::daml_type_rep::lapi_access::LapiAccess for Registry {
            fn to_lapi_value(&self) -> ::ledger_api::v2::Value {
                ::ledger_api::v2::Value {
                    sum: ::core::option::Option::Some(
                        ::ledger_api::v2::value::Sum::Record(::ledger_api::v2::Record {
                            record_id: ::core::option::Option::None,
                            fields: ::std::vec![
                                ::ledger_api::v2::RecordField { label : "admin".to_string(),
                                value :
                                ::core::option::Option::Some(::daml_type_rep::lapi_access::LapiAccess::to_lapi_value(&
                                self.admin)), }, ::ledger_api::v2::RecordField { label :
                                "person".to_string(), value :
                                ::core::option::Option::Some(::daml_type_rep::lapi_access::LapiAccess::to_lapi_value(&
                                self.person)), },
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
                    person: {
                        let v = rec
                            .fields
                            .iter()
                            .find(|f| f.label == "person")
                            .or_else(|| {
                                rec.fields.get(1usize).filter(|f| f.label.is_empty())
                            })
                            .and_then(|f| f.value.as_ref())?;
                        <types::Person as ::daml_type_rep::lapi_access::LapiAccess>::from_lapi_value(
                            v,
                        )?
                    },
                })
            }
        }
        impl ::daml_type_rep::lapi_access::ToCreateArguments for Registry {
            fn to_create_arguments(&self) -> ::ledger_api::v2::Record {
                ::ledger_api::v2::Record {
                    record_id: ::core::option::Option::None,
                    fields: ::std::vec![
                        ::ledger_api::v2::RecordField { label : "admin".to_string(),
                        value :
                        ::core::option::Option::Some(::daml_type_rep::lapi_access::LapiAccess::to_lapi_value(&
                        self.admin)), }, ::ledger_api::v2::RecordField { label : "person"
                        .to_string(), value :
                        ::core::option::Option::Some(::daml_type_rep::lapi_access::LapiAccess::to_lapi_value(&
                        self.person)), },
                    ],
                }
            }
        }
        impl ::daml_codegen_runtime::HasTypeId for Registry {
            const TYPE_ID: ::daml_codegen_runtime::TypeId = ::daml_codegen_runtime::TypeId {
                package_id: "bdc2c1fde76dfc4913c501aef98df44be5d2a4afb6c775ea5708c65c63122561",
                package_name: "daml-nested-test",
                package_version: "0.0.1",
                module_name: "Main",
                entity_name: "Registry",
            };
        }
        impl ::daml_codegen_runtime::Template for Registry {}
        impl Registry {
            ///The `Archive` choice (consuming).
            #[allow(non_upper_case_globals)]
            pub const CHOICE_Archive: ::daml_codegen_runtime::Choice<
                Self,
                super::super::ghc_stdlib_da_internal_template::da::internal::template::Archive,
                DamlUnit,
            > = ::daml_codegen_runtime::Choice::new("Archive", true);
            ///The `UpdatePerson` choice (consuming).
            #[allow(non_upper_case_globals)]
            pub const CHOICE_UpdatePerson: ::daml_codegen_runtime::Choice<
                Self,
                UpdatePerson,
                ::daml_codegen_runtime::ContractId<Registry>,
            > = ::daml_codegen_runtime::Choice::new("UpdatePerson", true);
        }
        pub type RegistryId = ::daml_codegen_runtime::ContractId<Registry>;
        #[allow(non_snake_case, non_camel_case_types, unused_imports, dead_code)]
        pub mod types {
            use daml_type_rep::built_in_types::*;
            use daml_type_rep::lapi_access::LapiAccess as _;
            use daml_type_rep::lapi_access::ToCreateArguments as _;
            #[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, serde::Serialize)]
            pub struct TreeNode<A> {
                pub value: A,
                pub left: ::std::boxed::Box<Tree<A>>,
                pub right: ::std::boxed::Box<Tree<A>>,
            }
            impl<A> ::daml_type_rep::built_in_types::DamlValue for TreeNode<A> {}
            impl<
                A: ::daml_type_rep::lapi_access::LapiAccess
                    + ::daml_type_rep::built_in_types::DamlValue,
            > ::daml_type_rep::lapi_access::LapiAccess for TreeNode<A> {
                fn to_lapi_value(&self) -> ::ledger_api::v2::Value {
                    ::ledger_api::v2::Value {
                        sum: ::core::option::Option::Some(
                            ::ledger_api::v2::value::Sum::Record(::ledger_api::v2::Record {
                                record_id: ::core::option::Option::None,
                                fields: ::std::vec![
                                    ::ledger_api::v2::RecordField { label : "value".to_string(),
                                    value :
                                    ::core::option::Option::Some(::daml_type_rep::lapi_access::LapiAccess::to_lapi_value(&
                                    self.value)), }, ::ledger_api::v2::RecordField { label :
                                    "left".to_string(), value :
                                    ::core::option::Option::Some(::daml_type_rep::lapi_access::LapiAccess::to_lapi_value(&
                                    * self.left)), }, ::ledger_api::v2::RecordField { label :
                                    "right".to_string(), value :
                                    ::core::option::Option::Some(::daml_type_rep::lapi_access::LapiAccess::to_lapi_value(&
                                    * self.right)), },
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
                        value: {
                            let v = rec
                                .fields
                                .iter()
                                .find(|f| f.label == "value")
                                .or_else(|| {
                                    rec.fields.get(0usize).filter(|f| f.label.is_empty())
                                })
                                .and_then(|f| f.value.as_ref())?;
                            <A as ::daml_type_rep::lapi_access::LapiAccess>::from_lapi_value(
                                v,
                            )?
                        },
                        left: {
                            let v = rec
                                .fields
                                .iter()
                                .find(|f| f.label == "left")
                                .or_else(|| {
                                    rec.fields.get(1usize).filter(|f| f.label.is_empty())
                                })
                                .and_then(|f| f.value.as_ref())?;
                            ::std::boxed::Box::new(
                                <Tree<
                                    A,
                                > as ::daml_type_rep::lapi_access::LapiAccess>::from_lapi_value(
                                    v,
                                )?,
                            )
                        },
                        right: {
                            let v = rec
                                .fields
                                .iter()
                                .find(|f| f.label == "right")
                                .or_else(|| {
                                    rec.fields.get(2usize).filter(|f| f.label.is_empty())
                                })
                                .and_then(|f| f.value.as_ref())?;
                            ::std::boxed::Box::new(
                                <Tree<
                                    A,
                                > as ::daml_type_rep::lapi_access::LapiAccess>::from_lapi_value(
                                    v,
                                )?,
                            )
                        },
                    })
                }
            }
            #[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, serde::Serialize)]
            pub struct Circle {
                pub radius: DamlDecimal,
            }
            impl ::daml_type_rep::built_in_types::DamlValue for Circle {}
            impl ::daml_type_rep::lapi_access::LapiAccess for Circle {
                fn to_lapi_value(&self) -> ::ledger_api::v2::Value {
                    ::ledger_api::v2::Value {
                        sum: ::core::option::Option::Some(
                            ::ledger_api::v2::value::Sum::Record(::ledger_api::v2::Record {
                                record_id: ::core::option::Option::None,
                                fields: ::std::vec![
                                    ::ledger_api::v2::RecordField { label : "radius"
                                    .to_string(), value :
                                    ::core::option::Option::Some(::daml_type_rep::lapi_access::LapiAccess::to_lapi_value(&
                                    self.radius)), },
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
                        radius: {
                            let v = rec
                                .fields
                                .iter()
                                .find(|f| f.label == "radius")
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
            pub struct Rectangle {
                pub width: DamlDecimal,
                pub height: DamlDecimal,
            }
            impl ::daml_type_rep::built_in_types::DamlValue for Rectangle {}
            impl ::daml_type_rep::lapi_access::LapiAccess for Rectangle {
                fn to_lapi_value(&self) -> ::ledger_api::v2::Value {
                    ::ledger_api::v2::Value {
                        sum: ::core::option::Option::Some(
                            ::ledger_api::v2::value::Sum::Record(::ledger_api::v2::Record {
                                record_id: ::core::option::Option::None,
                                fields: ::std::vec![
                                    ::ledger_api::v2::RecordField { label : "width".to_string(),
                                    value :
                                    ::core::option::Option::Some(::daml_type_rep::lapi_access::LapiAccess::to_lapi_value(&
                                    self.width)), }, ::ledger_api::v2::RecordField { label :
                                    "height".to_string(), value :
                                    ::core::option::Option::Some(::daml_type_rep::lapi_access::LapiAccess::to_lapi_value(&
                                    self.height)), },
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
                        width: {
                            let v = rec
                                .fields
                                .iter()
                                .find(|f| f.label == "width")
                                .or_else(|| {
                                    rec.fields.get(0usize).filter(|f| f.label.is_empty())
                                })
                                .and_then(|f| f.value.as_ref())?;
                            <DamlDecimal as ::daml_type_rep::lapi_access::LapiAccess>::from_lapi_value(
                                v,
                            )?
                        },
                        height: {
                            let v = rec
                                .fields
                                .iter()
                                .find(|f| f.label == "height")
                                .or_else(|| {
                                    rec.fields.get(1usize).filter(|f| f.label.is_empty())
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
            pub struct Person {
                pub name: DamlText,
                pub age: DamlInt,
                #[serde(rename = "homeAddress")]
                pub home_address: address::Address,
            }
            impl ::daml_type_rep::built_in_types::DamlValue for Person {}
            impl ::daml_type_rep::lapi_access::LapiAccess for Person {
                fn to_lapi_value(&self) -> ::ledger_api::v2::Value {
                    ::ledger_api::v2::Value {
                        sum: ::core::option::Option::Some(
                            ::ledger_api::v2::value::Sum::Record(::ledger_api::v2::Record {
                                record_id: ::core::option::Option::None,
                                fields: ::std::vec![
                                    ::ledger_api::v2::RecordField { label : "name".to_string(),
                                    value :
                                    ::core::option::Option::Some(::daml_type_rep::lapi_access::LapiAccess::to_lapi_value(&
                                    self.name)), }, ::ledger_api::v2::RecordField { label :
                                    "age".to_string(), value :
                                    ::core::option::Option::Some(::daml_type_rep::lapi_access::LapiAccess::to_lapi_value(&
                                    self.age)), }, ::ledger_api::v2::RecordField { label :
                                    "homeAddress".to_string(), value :
                                    ::core::option::Option::Some(::daml_type_rep::lapi_access::LapiAccess::to_lapi_value(&
                                    self.home_address)), },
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
                        name: {
                            let v = rec
                                .fields
                                .iter()
                                .find(|f| f.label == "name")
                                .or_else(|| {
                                    rec.fields.get(0usize).filter(|f| f.label.is_empty())
                                })
                                .and_then(|f| f.value.as_ref())?;
                            <DamlText as ::daml_type_rep::lapi_access::LapiAccess>::from_lapi_value(
                                v,
                            )?
                        },
                        age: {
                            let v = rec
                                .fields
                                .iter()
                                .find(|f| f.label == "age")
                                .or_else(|| {
                                    rec.fields.get(1usize).filter(|f| f.label.is_empty())
                                })
                                .and_then(|f| f.value.as_ref())?;
                            <DamlInt as ::daml_type_rep::lapi_access::LapiAccess>::from_lapi_value(
                                v,
                            )?
                        },
                        home_address: {
                            let v = rec
                                .fields
                                .iter()
                                .find(|f| f.label == "homeAddress")
                                .or_else(|| {
                                    rec.fields.get(2usize).filter(|f| f.label.is_empty())
                                })
                                .and_then(|f| f.value.as_ref())?;
                            <address::Address as ::daml_type_rep::lapi_access::LapiAccess>::from_lapi_value(
                                v,
                            )?
                        },
                    })
                }
            }
            #[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, serde::Serialize)]
            pub enum Tree<A> {
                Leaf,
                Node(::std::boxed::Box<TreeNode<A>>),
            }
            impl<A> ::daml_type_rep::built_in_types::DamlValue for Tree<A> {}
            impl<
                A: ::daml_type_rep::lapi_access::LapiAccess
                    + ::daml_type_rep::built_in_types::DamlValue,
            > ::daml_type_rep::lapi_access::LapiAccess for Tree<A> {
                fn to_lapi_value(&self) -> ::ledger_api::v2::Value {
                    let (constructor, value): (&str, ::ledger_api::v2::Value) = match self {
                        Self::Leaf => {
                            (
                                "Leaf",
                                ::ledger_api::v2::Value {
                                    sum: ::core::option::Option::Some(
                                        ::ledger_api::v2::value::Sum::Unit(()),
                                    ),
                                },
                            )
                        }
                        Self::Node(payload) => {
                            (
                                "Node",
                                ::daml_type_rep::lapi_access::LapiAccess::to_lapi_value(
                                    &**payload,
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
                        "Leaf" => ::core::option::Option::Some(Self::Leaf),
                        "Node" => {
                            let payload = var.value.as_deref()?;
                            ::core::option::Option::Some(
                                Self::Node(
                                    ::std::boxed::Box::new(
                                        <TreeNode<
                                            A,
                                        > as ::daml_type_rep::lapi_access::LapiAccess>::from_lapi_value(
                                            payload,
                                        )?,
                                    ),
                                ),
                            )
                        }
                        _ => ::core::option::Option::None,
                    }
                }
            }
            #[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, serde::Serialize)]
            pub enum ShapeData {
                Circle(Circle),
                Rectangle(Rectangle),
            }
            impl ::daml_type_rep::built_in_types::DamlValue for ShapeData {}
            impl ::daml_type_rep::lapi_access::LapiAccess for ShapeData {
                fn to_lapi_value(&self) -> ::ledger_api::v2::Value {
                    let (constructor, value): (&str, ::ledger_api::v2::Value) = match self {
                        Self::Circle(payload) => {
                            (
                                "Circle",
                                ::daml_type_rep::lapi_access::LapiAccess::to_lapi_value(
                                    &*payload,
                                ),
                            )
                        }
                        Self::Rectangle(payload) => {
                            (
                                "Rectangle",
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
                        "Circle" => {
                            let payload = var.value.as_deref()?;
                            ::core::option::Option::Some(
                                Self::Circle(
                                    <Circle as ::daml_type_rep::lapi_access::LapiAccess>::from_lapi_value(
                                        payload,
                                    )?,
                                ),
                            )
                        }
                        "Rectangle" => {
                            let payload = var.value.as_deref()?;
                            ::core::option::Option::Some(
                                Self::Rectangle(
                                    <Rectangle as ::daml_type_rep::lapi_access::LapiAccess>::from_lapi_value(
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
            pub enum Color {
                Red,
                Green,
                Blue,
            }
            impl ::daml_type_rep::built_in_types::DamlValue for Color {}
            impl ::daml_type_rep::lapi_access::LapiAccess for Color {
                fn to_lapi_value(&self) -> ::ledger_api::v2::Value {
                    let constructor = match self {
                        Self::Red => "Red",
                        Self::Green => "Green",
                        Self::Blue => "Blue",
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
                        "Red" => ::core::option::Option::Some(Self::Red),
                        "Green" => ::core::option::Option::Some(Self::Green),
                        "Blue" => ::core::option::Option::Some(Self::Blue),
                        _ => ::core::option::Option::None,
                    }
                }
            }
            pub type People = DamlList<Person>;
            #[allow(non_snake_case, non_camel_case_types, unused_imports, dead_code)]
            pub mod address {
                use daml_type_rep::built_in_types::*;
                use daml_type_rep::lapi_access::LapiAccess as _;
                use daml_type_rep::lapi_access::ToCreateArguments as _;
                #[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, serde::Serialize)]
                pub struct Address {
                    pub street: DamlText,
                    pub city: DamlText,
                    pub zip: DamlText,
                }
                impl ::daml_type_rep::built_in_types::DamlValue for Address {}
                impl ::daml_type_rep::lapi_access::LapiAccess for Address {
                    fn to_lapi_value(&self) -> ::ledger_api::v2::Value {
                        ::ledger_api::v2::Value {
                            sum: ::core::option::Option::Some(
                                ::ledger_api::v2::value::Sum::Record(::ledger_api::v2::Record {
                                    record_id: ::core::option::Option::None,
                                    fields: ::std::vec![
                                        ::ledger_api::v2::RecordField { label : "street"
                                        .to_string(), value :
                                        ::core::option::Option::Some(::daml_type_rep::lapi_access::LapiAccess::to_lapi_value(&
                                        self.street)), }, ::ledger_api::v2::RecordField { label :
                                        "city".to_string(), value :
                                        ::core::option::Option::Some(::daml_type_rep::lapi_access::LapiAccess::to_lapi_value(&
                                        self.city)), }, ::ledger_api::v2::RecordField { label :
                                        "zip".to_string(), value :
                                        ::core::option::Option::Some(::daml_type_rep::lapi_access::LapiAccess::to_lapi_value(&
                                        self.zip)), },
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
                            street: {
                                let v = rec
                                    .fields
                                    .iter()
                                    .find(|f| f.label == "street")
                                    .or_else(|| {
                                        rec.fields.get(0usize).filter(|f| f.label.is_empty())
                                    })
                                    .and_then(|f| f.value.as_ref())?;
                                <DamlText as ::daml_type_rep::lapi_access::LapiAccess>::from_lapi_value(
                                    v,
                                )?
                            },
                            city: {
                                let v = rec
                                    .fields
                                    .iter()
                                    .find(|f| f.label == "city")
                                    .or_else(|| {
                                        rec.fields.get(1usize).filter(|f| f.label.is_empty())
                                    })
                                    .and_then(|f| f.value.as_ref())?;
                                <DamlText as ::daml_type_rep::lapi_access::LapiAccess>::from_lapi_value(
                                    v,
                                )?
                            },
                            zip: {
                                let v = rec
                                    .fields
                                    .iter()
                                    .find(|f| f.label == "zip")
                                    .or_else(|| {
                                        rec.fields.get(2usize).filter(|f| f.label.is_empty())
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
