use crate::daml_custom_data_type_reps::record::{
    DamlEnumRep, DamlRecordRep, DamlTypeAliasRep, DamlVariantRep,
};
use crate::daml_custom_data_type_reps::template::{
    ChoiceRep, DamlInterfaceRep, TemplateInfo, TypeIdRep, interface_rep, template_info,
};
use crate::lf_protobuf::com::daml::daml_lf_2::{Package, def_data_type::DataCons};
use crate::resolve_type::{
    ResolvedType, TypeResolutionContext, package_imports, package_name_from_package,
    package_version_from_package, sanitize_ident, sanitize_ident_str, to_snake_case,
    version_sort_key,
};
use anyhow::{Context, Result};
use proc_macro2::{Ident, TokenStream};
use quote::quote;
use std::cmp::Reverse;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::fs::File;
use std::io::Write;
use tracing::warn;

// --- ModuleTree ---

struct ModuleTree {
    children: BTreeMap<String, ModuleTree>,
    records: Vec<DamlRecordRep>,
    variants: Vec<DamlVariantRep>,
    enums: Vec<DamlEnumRep>,
    type_aliases: Vec<DamlTypeAliasRep>,
    interfaces: Vec<DamlInterfaceRep>,
}

impl ModuleTree {
    fn new() -> Self {
        ModuleTree {
            children: BTreeMap::new(),
            records: Vec::new(),
            variants: Vec::new(),
            enums: Vec::new(),
            type_aliases: Vec::new(),
            interfaces: Vec::new(),
        }
    }

    fn insert_interface(&mut self, interface: DamlInterfaceRep) {
        let path = interface.module_path.clone();
        self.node_at_path(&path).interfaces.push(interface);
    }

    fn node_at_path(&mut self, path: &[String]) -> &mut ModuleTree {
        let mut current = self;
        for segment in path {
            current = current
                .children
                .entry(segment.clone())
                .or_insert_with(ModuleTree::new);
        }
        current
    }

    fn insert_record(&mut self, record: DamlRecordRep) {
        let path = record.module_path.clone();
        self.node_at_path(&path).records.push(record);
    }

    fn insert_variant(&mut self, variant: DamlVariantRep) {
        let path = variant.module_path.clone();
        self.node_at_path(&path).variants.push(variant);
    }

    fn insert_enum(&mut self, e: DamlEnumRep) {
        let path = e.module_path.clone();
        self.node_at_path(&path).enums.push(e);
    }

    fn insert_type_alias(&mut self, alias: DamlTypeAliasRep) {
        let path = alias.module_path.clone();
        self.node_at_path(&path).type_aliases.push(alias);
    }

    fn has_types(&self) -> bool {
        !self.records.is_empty()
            || !self.variants.is_empty()
            || !self.enums.is_empty()
            || !self.type_aliases.is_empty()
            || !self.interfaces.is_empty()
    }

    fn to_token_stream(&self, current_path: &[String]) -> TokenStream {
        let mut tokens = TokenStream::new();

        // Built-in Daml types are glob-imported, so a Daml type with the same
        // name in this module shadows them. Everything else is referenced by
        // its full path, so Daml types named `Record`, `Value`, etc. can't clash.
        if self.has_types() {
            tokens.extend(quote! {
                use ::daml_codegen_runtime::daml_type_rep::built_in_types::*;
                use ::daml_codegen_runtime::daml_type_rep::lapi_access::LapiAccess as _;
                use ::daml_codegen_runtime::daml_type_rep::lapi_access::ToCreateArguments as _;
            });
        }

        for record in &self.records {
            tokens.extend(generate_record_struct(record, current_path));
        }

        for variant in &self.variants {
            tokens.extend(generate_variant_enum(variant, current_path));
        }

        for e in &self.enums {
            tokens.extend(generate_simple_enum(e));
        }

        for alias in &self.type_aliases {
            tokens.extend(generate_type_alias(alias, current_path));
        }

        for interface in &self.interfaces {
            tokens.extend(generate_interface(interface, current_path));
        }

        for (name, child) in &self.children {
            let mod_ident = sanitize_ident(&name.to_lowercase());
            let mut child_path: Vec<String> = current_path.to_vec();
            child_path.push(name.clone());
            let child_tokens = child.to_token_stream(&child_path);
            tokens.extend(quote!(
                #[allow(non_snake_case, non_camel_case_types, unused_imports, dead_code)]
                pub mod #mod_ident {
                    #child_tokens
                }
            ));
        }

        tokens
    }
}

// --- Code generation functions ---

/// `impl<A, B>` generics with the bounds the Ledger API conversions need.
fn lapi_generics(params: &[Ident]) -> TokenStream {
    if params.is_empty() {
        quote!()
    } else {
        quote!(<#(#params: ::daml_codegen_runtime::daml_type_rep::lapi_access::LapiAccess + ::daml_codegen_runtime::daml_type_rep::built_in_types::DamlValue),*>)
    }
}

/// `<A, B>` for naming the type itself.
fn type_generics(params: &[Ident]) -> TokenStream {
    if params.is_empty() {
        quote!()
    } else {
        quote!(<#(#params),*>)
    }
}

/// The field's type without the `Box` that breaks recursive cycles.
fn unboxed_type_tokens(t: &ResolvedType, current_module: &[String]) -> TokenStream {
    let mut inner = t.clone();
    inner.boxed = false;
    inner.to_token_stream(current_module)
}

fn is_optional(t: &ResolvedType) -> bool {
    t.module_path.is_empty() && t.type_name == "DamlOptional"
}

/// Encodes `value_expr` (an expression of the field's Rust type) as a Ledger API value.
fn encode_expr(t: &ResolvedType, value_expr: TokenStream) -> TokenStream {
    if t.boxed {
        quote!(::daml_codegen_runtime::daml_type_rep::lapi_access::LapiAccess::to_lapi_value(&*#value_expr))
    } else {
        quote!(::daml_codegen_runtime::daml_type_rep::lapi_access::LapiAccess::to_lapi_value(&#value_expr))
    }
}

/// Decodes a `&ledger_api::v2::Value` into the field's Rust type, returning
/// `None` from the enclosing function on mismatch.
fn decode_expr(t: &ResolvedType, current_module: &[String], value: TokenStream) -> TokenStream {
    let ty = unboxed_type_tokens(t, current_module);
    let decoded = quote!(<#ty as ::daml_codegen_runtime::daml_type_rep::lapi_access::LapiAccess>::from_lapi_value(#value)?);
    if t.boxed {
        quote!(::std::boxed::Box::new(#decoded))
    } else {
        decoded
    }
}

fn generate_record_struct(record: &DamlRecordRep, current_module: &[String]) -> TokenStream {
    let struct_name = sanitize_ident(&record.record_name);

    let params: Vec<Ident> = record
        .type_params
        .iter()
        .map(|p| sanitize_ident(p))
        .collect();
    let ty_generics = type_generics(&params);
    let impl_generics = lapi_generics(&params);

    let mut field_tokens = Vec::new();
    let mut encode_fields = Vec::new();
    let mut decode_fields = Vec::new();

    for (idx, f) in record.fields.iter().enumerate() {
        let original_name = &f.field_name;
        let snake_name = to_snake_case(original_name);
        let field_ident = sanitize_ident(&snake_name);
        let field_type = f.resolved_type.to_token_stream(current_module);

        field_tokens.push(if snake_name != *original_name {
            quote! {
                #[serde(rename = #original_name)]
                pub #field_ident: #field_type
            }
        } else {
            quote! {
                pub #field_ident: #field_type
            }
        });

        let encoded = encode_expr(&f.resolved_type, quote!(self.#field_ident));
        encode_fields.push(quote! {
            ::daml_codegen_runtime::ledger_api::v2::RecordField {
                label: #original_name.to_string(),
                value: ::core::option::Option::Some(#encoded),
            }
        });

        // Fields are matched by label, or by position when the ledger sends
        // records without labels (non-verbose mode).
        let find = quote! {
            rec.fields
                .iter()
                .find(|f| f.label == #original_name)
                .or_else(|| rec.fields.get(#idx).filter(|f| f.label.is_empty()))
                .and_then(|f| f.value.as_ref())
        };
        let decoded = decode_expr(&f.resolved_type, current_module, quote!(v));
        decode_fields.push(if is_optional(&f.resolved_type) {
            // A missing optional field decodes as None, so records from an
            // older package version (before the field was added) still decode.
            quote! {
                #field_ident: match #find {
                    ::core::option::Option::Some(v) => #decoded,
                    ::core::option::Option::None => ::daml_codegen_runtime::daml_type_rep::built_in_types::DamlOptional::new(::core::option::Option::None),
                }
            }
        } else {
            quote! {
                #field_ident: {
                    let v = #find?;
                    #decoded
                }
            }
        });
    }

    let template_api = record
        .template
        .as_ref()
        .map(|t| generate_template_api(&struct_name, t, current_module))
        .unwrap_or_default();

    let create_args = if record.is_template {
        quote! {
            impl #impl_generics ::daml_codegen_runtime::daml_type_rep::lapi_access::ToCreateArguments for #struct_name #ty_generics {
                fn to_create_arguments(&self) -> ::daml_codegen_runtime::ledger_api::v2::Record {
                    ::daml_codegen_runtime::ledger_api::v2::Record {
                        record_id: ::core::option::Option::None,
                        fields: ::std::vec![#(#encode_fields,)*],
                    }
                }
            }
        }
    } else {
        quote!()
    };

    quote! {
        #[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, ::daml_codegen_runtime::serde::Serialize)]
        #[serde(crate = "::daml_codegen_runtime::serde")]
        pub struct #struct_name #ty_generics {
            #(#field_tokens,)*
        }

        impl #ty_generics ::daml_codegen_runtime::daml_type_rep::built_in_types::DamlValue for #struct_name #ty_generics {}

        impl #impl_generics ::daml_codegen_runtime::daml_type_rep::lapi_access::LapiAccess for #struct_name #ty_generics {
            fn to_lapi_value(&self) -> ::daml_codegen_runtime::ledger_api::v2::Value {
                ::daml_codegen_runtime::ledger_api::v2::Value {
                    sum: ::core::option::Option::Some(::daml_codegen_runtime::ledger_api::v2::value::Sum::Record(::daml_codegen_runtime::ledger_api::v2::Record {
                        record_id: ::core::option::Option::None,
                        fields: ::std::vec![#(#encode_fields,)*],
                    })),
                }
            }

            #[allow(unused_variables)]
            fn from_lapi_value(value: &::daml_codegen_runtime::ledger_api::v2::Value) -> ::core::option::Option<Self> {
                let ::core::option::Option::Some(::daml_codegen_runtime::ledger_api::v2::value::Sum::Record(rec)) = &value.sum else {
                    return ::core::option::Option::None;
                };
                ::core::option::Option::Some(Self {
                    #(#decode_fields,)*
                })
            }
        }

        #create_args

        #template_api
    }
}

// --- Templates, choices and interfaces ---

fn type_id_tokens(id: &TypeIdRep) -> TokenStream {
    let TypeIdRep {
        package_id,
        package_name,
        package_version,
        module_name,
        entity_name,
    } = id;
    quote! {
        ::daml_codegen_runtime::TypeId {
            package_id: #package_id,
            package_name: #package_name,
            package_version: #package_version,
            module_name: #module_name,
            entity_name: #entity_name,
        }
    }
}

/// `pub const CHOICE_<Name>: Choice<Self, Arg, Ret>` for each choice, named
/// after the Daml choice like the Java codegen's constants.
fn choice_consts(choices: &[ChoiceRep], current_module: &[String]) -> Vec<TokenStream> {
    choices
        .iter()
        .map(|c| {
            let const_ident = sanitize_ident(&format!("CHOICE_{}", c.name));
            let name = &c.name;
            let consuming = c.consuming;
            let arg = c.arg.to_token_stream(current_module);
            let ret = c.ret.to_token_stream(current_module);
            let doc = format!(
                "The `{}` choice ({}).",
                name,
                if consuming {
                    "consuming"
                } else {
                    "non-consuming"
                }
            );
            quote! {
                #[doc = #doc]
                #[allow(non_upper_case_globals)]
                pub const #const_ident: ::daml_codegen_runtime::Choice<Self, #arg, #ret> =
                    ::daml_codegen_runtime::Choice::new(#name, #consuming);
            }
        })
        .collect()
}

fn generate_template_api(
    struct_name: &Ident,
    template: &TemplateInfo,
    current_module: &[String],
) -> TokenStream {
    let type_id = type_id_tokens(&template.type_id);
    let consts = choice_consts(&template.choices, current_module);
    let implements: Vec<TokenStream> = template
        .implements
        .iter()
        .map(|i| {
            let iface = i.to_token_stream(current_module);
            quote!(impl ::daml_codegen_runtime::Implements<#iface> for #struct_name {})
        })
        .collect();
    quote! {
        impl ::daml_codegen_runtime::HasTypeId for #struct_name {
            const TYPE_ID: ::daml_codegen_runtime::TypeId = #type_id;
        }

        impl ::daml_codegen_runtime::Template for #struct_name {}

        impl #struct_name {
            #(#consts)*
        }

        #(#implements)*
    }
}

fn generate_interface(interface: &DamlInterfaceRep, current_module: &[String]) -> TokenStream {
    let name = sanitize_ident(&interface.name);
    let type_id = type_id_tokens(&interface.type_id);
    let view = interface.view.to_token_stream(current_module);
    let consts = choice_consts(&interface.choices, current_module);
    let doc = format!(
        "The Daml interface `{}`. It has no values: hold it as a \
         `ContractId<{}>` or read its view (`{}`).",
        interface.name, interface.name, interface.view.type_name
    );
    quote! {
        #[doc = #doc]
        #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, ::daml_codegen_runtime::serde::Serialize)]
        #[serde(crate = "::daml_codegen_runtime::serde")]
        pub enum #name {}

        impl ::daml_codegen_runtime::HasTypeId for #name {
            const TYPE_ID: ::daml_codegen_runtime::TypeId = #type_id;
        }

        impl ::daml_codegen_runtime::Interface for #name {
            type View = #view;
        }

        impl #name {
            #(#consts)*
        }
    }
}

fn is_unit_payload(payload: &ResolvedType) -> bool {
    payload.type_name == "DamlUnit"
        && payload.module_path.is_empty()
        && payload.type_args.is_empty()
}

fn generate_variant_enum(variant: &DamlVariantRep, current_module: &[String]) -> TokenStream {
    let enum_name = sanitize_ident(&variant.variant_name);

    let params: Vec<Ident> = variant
        .type_params
        .iter()
        .map(|p| sanitize_ident(p))
        .collect();
    let ty_generics = type_generics(&params);
    let impl_generics = lapi_generics(&params);

    let mut constructor_tokens = Vec::new();
    let mut encode_arms = Vec::new();
    let mut decode_arms = Vec::new();

    for c in &variant.constructors {
        let ctor_name = sanitize_ident(&c.name);
        let original = &c.name;
        if is_unit_payload(&c.payload) {
            constructor_tokens.push(quote!(#ctor_name));
            encode_arms.push(quote! {
                Self::#ctor_name => (#original, ::daml_codegen_runtime::ledger_api::v2::Value {
                    sum: ::core::option::Option::Some(::daml_codegen_runtime::ledger_api::v2::value::Sum::Unit(())),
                })
            });
            decode_arms.push(quote!(#original => ::core::option::Option::Some(Self::#ctor_name)));
        } else {
            let payload_type = c.payload.to_token_stream(current_module);
            constructor_tokens.push(quote!(#ctor_name(#payload_type)));
            let encoded = encode_expr(&c.payload, quote!(*payload));
            encode_arms.push(quote!(Self::#ctor_name(payload) => (#original, #encoded)));
            let decoded = decode_expr(&c.payload, current_module, quote!(payload));
            decode_arms.push(quote! {
                #original => {
                    let payload = var.value.as_deref()?;
                    ::core::option::Option::Some(Self::#ctor_name(#decoded))
                }
            });
        }
    }

    quote! {
        #[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, ::daml_codegen_runtime::serde::Serialize)]
        #[serde(crate = "::daml_codegen_runtime::serde")]
        pub enum #enum_name #ty_generics {
            #(#constructor_tokens,)*
        }

        impl #ty_generics ::daml_codegen_runtime::daml_type_rep::built_in_types::DamlValue for #enum_name #ty_generics {}

        impl #impl_generics ::daml_codegen_runtime::daml_type_rep::lapi_access::LapiAccess for #enum_name #ty_generics {
            fn to_lapi_value(&self) -> ::daml_codegen_runtime::ledger_api::v2::Value {
                let (constructor, value): (&str, ::daml_codegen_runtime::ledger_api::v2::Value) = match self {
                    #(#encode_arms,)*
                };
                ::daml_codegen_runtime::ledger_api::v2::Value {
                    sum: ::core::option::Option::Some(::daml_codegen_runtime::ledger_api::v2::value::Sum::Variant(::std::boxed::Box::new(
                        ::daml_codegen_runtime::ledger_api::v2::Variant {
                            variant_id: ::core::option::Option::None,
                            constructor: constructor.to_string(),
                            value: ::core::option::Option::Some(::std::boxed::Box::new(value)),
                        },
                    ))),
                }
            }

            fn from_lapi_value(value: &::daml_codegen_runtime::ledger_api::v2::Value) -> ::core::option::Option<Self> {
                let ::core::option::Option::Some(::daml_codegen_runtime::ledger_api::v2::value::Sum::Variant(var)) = &value.sum else {
                    return ::core::option::Option::None;
                };
                match var.constructor.as_str() {
                    #(#decode_arms,)*
                    _ => ::core::option::Option::None,
                }
            }
        }
    }
}

fn generate_simple_enum(e: &DamlEnumRep) -> TokenStream {
    let enum_name = sanitize_ident(&e.enum_name);
    let constructors: Vec<Ident> = e.constructors.iter().map(|c| sanitize_ident(c)).collect();
    let names: Vec<&String> = e.constructors.iter().collect();

    quote! {
        #[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, ::daml_codegen_runtime::serde::Serialize)]
        #[serde(crate = "::daml_codegen_runtime::serde")]
        pub enum #enum_name {
            #(#constructors,)*
        }

        impl ::daml_codegen_runtime::daml_type_rep::built_in_types::DamlValue for #enum_name {}

        impl ::daml_codegen_runtime::daml_type_rep::lapi_access::LapiAccess for #enum_name {
            fn to_lapi_value(&self) -> ::daml_codegen_runtime::ledger_api::v2::Value {
                let constructor = match self {
                    #(Self::#constructors => #names,)*
                };
                ::daml_codegen_runtime::ledger_api::v2::Value {
                    sum: ::core::option::Option::Some(::daml_codegen_runtime::ledger_api::v2::value::Sum::Enum(::daml_codegen_runtime::ledger_api::v2::Enum {
                        enum_id: ::core::option::Option::None,
                        constructor: constructor.to_string(),
                    })),
                }
            }

            fn from_lapi_value(value: &::daml_codegen_runtime::ledger_api::v2::Value) -> ::core::option::Option<Self> {
                let ::core::option::Option::Some(::daml_codegen_runtime::ledger_api::v2::value::Sum::Enum(e)) = &value.sum else {
                    return ::core::option::Option::None;
                };
                match e.constructor.as_str() {
                    #(#names => ::core::option::Option::Some(Self::#constructors),)*
                    _ => ::core::option::Option::None,
                }
            }
        }
    }
}

fn generate_type_alias(alias: &DamlTypeAliasRep, current_module: &[String]) -> TokenStream {
    let alias_ident = sanitize_ident(&alias.alias_name);
    let target = alias.target_type.to_token_stream(current_module);

    let params: Vec<Ident> = alias
        .type_params
        .iter()
        .map(|p| sanitize_ident(p))
        .collect();

    if params.is_empty() {
        quote!(pub type #alias_ident = #target;)
    } else {
        quote!(pub type #alias_ident<#(#params),*> = #target;)
    }
}

// --- Recursive type detection ---

fn resolve_recursive_types(records: &mut [DamlRecordRep], variants: &mut [DamlVariantRep]) {
    // Build a map of type names → index for lookup
    let mut type_keys: HashMap<(Vec<String>, String), usize> = HashMap::new();
    let mut edges: Vec<Vec<(usize, usize)>> = Vec::new(); // (target_node, field_index)

    // Assign indices: records first, then variants
    let num_records = records.len();
    let total = num_records + variants.len();

    for (i, r) in records.iter().enumerate() {
        type_keys.insert((r.module_path.clone(), r.record_name.clone()), i);
    }
    for (i, v) in variants.iter().enumerate() {
        type_keys.insert(
            (v.module_path.clone(), v.variant_name.clone()),
            num_records + i,
        );
    }

    // Build adjacency list
    edges.resize(total, Vec::new());
    for (i, r) in records.iter().enumerate() {
        for (fi, f) in r.fields.iter().enumerate() {
            if let Some(&target) = type_keys.get(&(
                f.resolved_type.module_path.clone(),
                f.resolved_type.type_name.clone(),
            )) {
                edges[i].push((target, fi));
            }
        }
    }
    for (i, v) in variants.iter().enumerate() {
        let node_idx = num_records + i;
        for (ci, c) in v.constructors.iter().enumerate() {
            if let Some(&target) =
                type_keys.get(&(c.payload.module_path.clone(), c.payload.type_name.clone()))
            {
                edges[node_idx].push((target, ci));
            }
        }
    }

    // Find SCCs using iterative Tarjan's algorithm
    let sccs = find_sccs(total, &edges);

    // For each SCC with a cycle, mark the back-edges as boxed
    for scc in &sccs {
        if scc.len() < 2 && !has_self_edge(&edges, scc) {
            continue;
        }
        let scc_set: HashSet<usize> = scc.iter().copied().collect();
        for &node in scc {
            for &(target, field_idx) in &edges[node] {
                if scc_set.contains(&target) {
                    // This edge is part of a cycle — mark as boxed
                    if node < num_records {
                        records[node].fields[field_idx].resolved_type.boxed = true;
                    } else {
                        let vi = node - num_records;
                        variants[vi].constructors[field_idx].payload.boxed = true;
                    }
                }
            }
        }
    }
}

fn has_self_edge(edges: &[Vec<(usize, usize)>], scc: &[usize]) -> bool {
    if scc.len() != 1 {
        return false;
    }
    let node = scc[0];
    edges[node].iter().any(|&(target, _)| target == node)
}

fn find_sccs(n: usize, edges: &[Vec<(usize, usize)>]) -> Vec<Vec<usize>> {
    // Simple iterative Tarjan's SCC algorithm
    let mut index_counter = 0usize;
    let mut stack: Vec<usize> = Vec::new();
    let mut on_stack = vec![false; n];
    let mut index = vec![usize::MAX; n];
    let mut lowlink = vec![0usize; n];
    let mut sccs = Vec::new();

    // Simplified adjacency (just target nodes)
    let adj: Vec<Vec<usize>> = edges
        .iter()
        .map(|e| e.iter().map(|&(t, _)| t).collect())
        .collect();

    for i in 0..n {
        if index[i] == usize::MAX {
            // Iterative strongconnect
            let mut work_stack: Vec<(usize, usize)> = vec![(i, 0)];
            while let Some(&mut (v, ref mut ei)) = work_stack.last_mut() {
                if index[v] == usize::MAX {
                    index[v] = index_counter;
                    lowlink[v] = index_counter;
                    index_counter += 1;
                    stack.push(v);
                    on_stack[v] = true;
                }

                let mut recurse = false;
                while *ei < adj[v].len() {
                    let w = adj[v][*ei];
                    if index[w] == usize::MAX {
                        *ei += 1;
                        work_stack.push((w, 0));
                        recurse = true;
                        break;
                    } else if on_stack[w] {
                        lowlink[v] = lowlink[v].min(index[w]);
                    }
                    *ei += 1;
                }

                if !recurse {
                    if lowlink[v] == index[v] {
                        let mut scc = Vec::new();
                        loop {
                            let w = stack.pop().unwrap();
                            on_stack[w] = false;
                            scc.push(w);
                            if w == v {
                                break;
                            }
                        }
                        sccs.push(scc);
                    }

                    work_stack.pop();
                    if let Some(&mut (parent, _)) = work_stack.last_mut() {
                        lowlink[parent] = lowlink[parent].min(lowlink[v]);
                    }
                }
            }
        }
    }

    sccs
}

// --- SDK package filter ---

fn is_sdk_package(package: &Package) -> bool {
    if let Some(name) = package_name_from_package(package) {
        return name.starts_with("daml-prim")
            || name.starts_with("daml-stdlib")
            || name.starts_with("daml-script")
            || name.starts_with("ghc-");
    }
    false
}

// --- Reachability ---

type TypeKey = (Vec<String>, String);

fn collect_refs(t: &ResolvedType, out: &mut Vec<TypeKey>) {
    if !t.module_path.is_empty() {
        out.push((t.module_path.clone(), t.type_name.clone()));
    }
    for a in &t.type_args {
        collect_refs(a, out);
    }
}

/// A synonym is only worth emitting when its target is a type we can name;
/// non-serializable helpers (structs, functions) resolve to placeholders.
fn resolves_cleanly(t: &ResolvedType) -> bool {
    let bad = t.type_name.starts_with("Unsupported") || t.type_name.starts_with('_');
    !bad && t.type_args.iter().all(resolves_cleanly)
}

/// Collected definitions, with the type keys each one refers to.
#[derive(Default)]
struct Collected {
    records: Vec<(DamlRecordRep, bool)>,
    variants: Vec<(DamlVariantRep, bool)>,
    enums: Vec<(DamlEnumRep, bool)>,
    aliases: Vec<(DamlTypeAliasRep, bool)>,
    interfaces: Vec<(DamlInterfaceRep, bool)>,
}

fn collect_choice_refs(choices: &[ChoiceRep], out: &mut Vec<TypeKey>) {
    for c in choices {
        collect_refs(&c.arg, out);
        collect_refs(&c.ret, out);
    }
}

impl Collected {
    /// Keeps every definition from a user package, plus the SDK definitions
    /// (tuples, `RelTime`, `Set`, `Either`, ...) that those reach. Drops
    /// duplicate definitions of the same type, which appear when a DAR
    /// bundles several versions of a package.
    fn retain_reachable(self) -> Self {
        let mut refs: HashMap<TypeKey, Vec<TypeKey>> = HashMap::new();
        let mut roots: Vec<TypeKey> = Vec::new();
        let mut note = |key: TypeKey, deps: Vec<TypeKey>, is_sdk: bool| {
            if !is_sdk {
                roots.push(key.clone());
            }
            refs.entry(key).or_insert(deps);
        };
        for (r, sdk) in &self.records {
            let mut deps = Vec::new();
            r.fields
                .iter()
                .for_each(|f| collect_refs(&f.resolved_type, &mut deps));
            if let Some(t) = &r.template {
                collect_choice_refs(&t.choices, &mut deps);
                t.implements.iter().for_each(|i| collect_refs(i, &mut deps));
            }
            note((r.module_path.clone(), r.record_name.clone()), deps, *sdk);
        }
        for (v, sdk) in &self.variants {
            let mut deps = Vec::new();
            v.constructors
                .iter()
                .for_each(|c| collect_refs(&c.payload, &mut deps));
            note((v.module_path.clone(), v.variant_name.clone()), deps, *sdk);
        }
        for (e, sdk) in &self.enums {
            note((e.module_path.clone(), e.enum_name.clone()), vec![], *sdk);
        }
        for (a, sdk) in &self.aliases {
            let mut deps = Vec::new();
            collect_refs(&a.target_type, &mut deps);
            note((a.module_path.clone(), a.alias_name.clone()), deps, *sdk);
        }
        for (i, sdk) in &self.interfaces {
            let mut deps = Vec::new();
            collect_refs(&i.view, &mut deps);
            collect_choice_refs(&i.choices, &mut deps);
            note((i.module_path.clone(), i.name.clone()), deps, *sdk);
        }

        let mut reached: HashSet<TypeKey> = HashSet::new();
        let mut stack = roots;
        while let Some(k) = stack.pop() {
            if reached.insert(k.clone())
                && let Some(deps) = refs.get(&k)
            {
                stack.extend(deps.iter().cloned());
            }
        }

        let mut seen: HashSet<TypeKey> = HashSet::new();
        let mut keep = |key: TypeKey| reached.contains(&key) && seen.insert(key);
        Collected {
            records: self
                .records
                .into_iter()
                .filter(|(r, _)| keep((r.module_path.clone(), r.record_name.clone())))
                .collect(),
            variants: self
                .variants
                .into_iter()
                .filter(|(v, _)| keep((v.module_path.clone(), v.variant_name.clone())))
                .collect(),
            enums: self
                .enums
                .into_iter()
                .filter(|(e, _)| keep((e.module_path.clone(), e.enum_name.clone())))
                .collect(),
            aliases: self
                .aliases
                .into_iter()
                .filter(|(a, _)| keep((a.module_path.clone(), a.alias_name.clone())))
                .collect(),
            interfaces: self
                .interfaces
                .into_iter()
                .filter(|(i, _)| keep((i.module_path.clone(), i.name.clone())))
                .collect(),
        }
    }
}

/// The order in which packages are visited, so the output is the same on
/// every run: user packages first, then by name, and for several versions of
/// the same package the newest first. When a type is defined more than once (a
/// DAR that bundles an older version of a package, or DARs of two versions),
/// the first definition visited is the one generated, so the newest version's
/// fields, choices and package ID win.
fn package_visit_order(packages: &HashMap<String, Package>) -> Vec<(&String, &Package, bool)> {
    // (id, package, is_sdk, name, newest-first version key)
    type Entry<'a> = (&'a String, &'a Package, bool, String, Reverse<Vec<u64>>);
    let mut sorted: Vec<Entry> = packages
        .iter()
        .map(|(id, p)| {
            let name = package_name_from_package(p).unwrap_or_else(|| id.clone());
            let version = package_version_from_package(p).unwrap_or_default();
            (
                id,
                p,
                is_sdk_package(p),
                name,
                Reverse(version_sort_key(&version)),
            )
        })
        .collect();
    sorted.sort_by(|a, b| (a.2, &a.3, &a.4, a.0).cmp(&(b.2, &b.3, &b.4, b.0)));

    let mut newest: Option<(&str, String)> = None;
    for (_, p, sdk, name, _) in &sorted {
        let version = package_version_from_package(p).unwrap_or_default();
        match &newest {
            Some((n, kept)) if !*sdk && *n == name.as_str() => warn!(
                "the DARs contain several versions of package {name}: generating {kept}, ignoring {version}"
            ),
            _ => newest = Some((name.as_str(), version)),
        }
    }

    sorted
        .into_iter()
        .map(|(id, p, sdk, _, _)| (id, p, sdk))
        .collect()
}

// --- Main entry points ---

/// Generates Rust code from one or more DAR files.
pub fn generate_rust_code_from_dars(dar_paths: &[&str], output_path: &str) -> Result<()> {
    let code = generate_rust_code_string(dar_paths)?;
    let mut output = File::create(output_path)
        .with_context(|| format!("Failed to create output file '{}'", output_path))?;
    write!(output, "{}", code).with_context(|| "Failed to write generated code to output file")?;
    Ok(())
}

/// Generates the Rust code for one or more DAR files and returns it as a string.
pub fn generate_rust_code_string(dar_paths: &[&str]) -> Result<String> {
    let dar = crate::package::parse_dars(dar_paths)?;

    let packages = package_visit_order(&dar.packages);

    // Phase 1: Collect all serializable type definitions
    let mut collected = Collected::default();

    for (pkg_id, package, is_sdk) in packages {
        let pkg_name = package_name_from_package(package)
            .map(|n| sanitize_ident_str(&n))
            .unwrap_or_else(|| sanitize_ident_str(pkg_id));

        let ctx = TypeResolutionContext {
            current_package_name: &pkg_name,
            parsed_dar: &dar,
            interned_types: &package.interned_types,
            interned_strings: &package.interned_strings,
            interned_dotted_names: &package.interned_dotted_names,
            package_imports: package_imports(package),
        };

        for module in &package.modules {
            use crate::daml_custom_data_type_reps::record::resolve_interned_dotted_name;
            // Template payloads, with their IDs, choices and interfaces
            let mut templates: HashMap<String, TemplateInfo> = module
                .templates
                .iter()
                .filter_map(|t| match template_info(t, module, package, pkg_id, &ctx) {
                    Ok(info) => Some(info),
                    Err(e) => {
                        warn!(
                            "package {pkg_name}: skipping the template API of a template \
                                 (its payload is generated as a plain record): {e:#}"
                        );
                        None
                    }
                })
                .collect();

            for iface in &module.interfaces {
                match interface_rep(iface, module, package, pkg_id, &ctx) {
                    Ok(rep) => collected.interfaces.push((rep, is_sdk)),
                    Err(e) => warn!("package {pkg_name}: skipping an interface: {e:#}"),
                }
            }

            for ddt in &module.data_types {
                // Only serializable types can appear on the ledger.
                if !ddt.serializable {
                    continue;
                }
                match &ddt.data_cons {
                    Some(DataCons::Record(_)) => {
                        let name = resolve_interned_dotted_name(ddt.name_interned_dname, package)
                            .ok()
                            .and_then(|s| s.last().cloned())
                            .unwrap_or_default();
                        let template = templates.remove(&name);
                        if let Ok(mut rep) = DamlRecordRep::try_from_record(
                            ddt,
                            module,
                            package,
                            &ctx,
                            template.is_some(),
                        ) {
                            rep.template = template;
                            collected.records.push((rep, is_sdk));
                        }
                    }
                    Some(DataCons::Variant(_)) => {
                        if let Ok(rep) =
                            DamlVariantRep::try_from_variant(ddt, module, package, &ctx)
                        {
                            collected.variants.push((rep, is_sdk));
                        }
                    }
                    Some(DataCons::Enum(_)) => {
                        if let Ok(rep) = DamlEnumRep::try_from_enum(ddt, module, package, &ctx) {
                            collected.enums.push((rep, is_sdk));
                        }
                    }
                    _ => {} // Interfaces have no data, and None is malformed
                }
            }
            for syn in &module.synonyms {
                if let Ok(rep) = DamlTypeAliasRep::try_from_synonym(syn, module, package, &ctx)
                    && resolves_cleanly(&rep.target_type)
                {
                    collected.aliases.push((rep, is_sdk));
                }
            }
        }
    }

    // Phase 2: Keep user types and the SDK types they use; box recursive fields
    let collected = collected.retain_reachable();
    let mut all_records: Vec<DamlRecordRep> =
        collected.records.into_iter().map(|(r, _)| r).collect();
    let mut all_variants: Vec<DamlVariantRep> =
        collected.variants.into_iter().map(|(v, _)| v).collect();
    resolve_recursive_types(&mut all_records, &mut all_variants);

    // Phase 3: Build ModuleTree and generate tokens
    let mut tree = ModuleTree::new();
    for r in all_records {
        tree.insert_record(r);
    }
    for v in all_variants {
        tree.insert_variant(v);
    }
    for (e, _) in collected.enums {
        tree.insert_enum(e);
    }
    for (a, _) in collected.aliases {
        tree.insert_type_alias(a);
    }
    for (i, _) in collected.interfaces {
        tree.insert_interface(i);
    }

    let tokens = tree.to_token_stream(&[]);
    let syntax_tree =
        syn::parse2(tokens).context("Failed to parse generated tokens into syntax tree")?;
    Ok(prettyplease::unparse(&syntax_tree))
}

/// Backward-compatible wrapper for single DAR.
pub fn generate_rust_code_from_dar(dar_path: &str, output_path: &str) -> Result<()> {
    generate_rust_code_from_dars(&[dar_path], output_path)
}

/// Legacy entry point (kept for existing tests).
pub fn generate_rust_structs_from_dar(dar_path: &str, output_path: &str) -> Result<()> {
    generate_rust_code_from_dar(dar_path, output_path)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn crate_root() -> PathBuf {
        PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").unwrap())
    }

    /// Generates `generated/<output>` from the given DARs (paths relative to
    /// the crate root). The `generated-check` crate compiles every file in
    /// `generated/`, and CI fails if a test run changes one.
    fn generate(dars: &[&str], output: &str) -> String {
        let dar_paths: Vec<PathBuf> = dars
            .iter()
            .map(|d| {
                let p = crate_root().join(d);
                assert!(
                    p.exists(),
                    "{} is missing; build the example DARs first with `just build-dars`",
                    p.display()
                );
                p
            })
            .collect();
        let dar_strs: Vec<&str> = dar_paths
            .iter()
            .map(|p| p.to_str().expect("DAR path is not valid UTF-8"))
            .collect();
        let output_path = crate_root().join("generated").join(output);
        generate_rust_code_from_dars(
            &dar_strs,
            output_path
                .to_str()
                .expect("Output path is not valid UTF-8"),
        )
        .unwrap_or_else(|e| panic!("Failed to generate {output}: {e:#}"));
        let contents = std::fs::read_to_string(output_path).expect("Output file not found");
        assert!(!contents.is_empty(), "Output file is empty");
        contents
    }

    #[test]
    fn test_generate_rust_structs_from_dar() {
        let _ = tracing_subscriber::fmt().with_test_writer().try_init();
        generate(
            &["_daml/daml-ticketoffer/main/.daml/dist/daml-ticketoffer-0.0.1.dar"],
            "ticketoffer_structs.rs",
        );
    }

    #[test]
    fn test_generate_from_nested_dar() {
        generate(
            &["_daml/daml-nested-test/main/.daml/dist/daml-nested-test-0.0.1.dar"],
            "nested_test_structs.rs",
        );
    }

    // The Splice token-standard DARs are checked in (tests/fixtures/splice),
    // so these run without the Daml SDK. They cover interfaces, records
    // inside containers, data-carrying variants, stdlib types (RelTime) and
    // Daml-LF 2.3 package import tables.

    #[test]
    fn test_generate_splice_holding_v1() {
        let code = generate(
            &["tests/fixtures/splice/splice-api-token-holding-v1-1.0.0.dar"],
            "splice_holding_v1.rs",
        );
        // RelTime lives in a stdlib package; it must be generated, not just referenced.
        assert!(code.contains("pub mod daml_stdlib_da_time_types"));
        assert!(code.contains("pub struct RelTime"));
    }

    #[test]
    fn test_generate_splice_dummy_holding() {
        let code = generate(
            &["tests/fixtures/splice/splice-token-test-dummy-holding-0.0.6.dar"],
            "splice_dummy_holding.rs",
        );
        // References to types in other packages must point at the package
        // that defines them, including Daml-LF 2.3 import-table references.
        assert!(
            code.contains(
                "splice_api_token_holding_v1::splice::api::token::holdingv1::InstrumentId"
            )
        );
    }

    fn package(name: &str, version: &str) -> Package {
        use crate::lf_protobuf::com::daml::daml_lf_2::PackageMetadata;
        Package {
            interned_strings: vec![name.to_string(), version.to_string()],
            metadata: Some(PackageMetadata {
                name_interned_str: 0,
                version_interned_str: 1,
                ..Default::default()
            }),
            ..Default::default()
        }
    }

    #[test]
    fn newest_package_version_is_visited_first() {
        // Package IDs ordered opposite to versions, so ID order alone would pick 1.2.0.
        let packages: HashMap<String, Package> = [
            ("aaa".to_string(), package("app", "1.2.0")),
            ("bbb".to_string(), package("app", "1.10.0")),
            ("ccc".to_string(), package("app", "1.9.1")),
            (
                "ddd".to_string(),
                package("daml-stdlib-DA-Time-Types", "3.4.0"),
            ),
            ("eee".to_string(), package("lib", "0.1.0")),
        ]
        .into_iter()
        .collect();
        let order: Vec<&str> = package_visit_order(&packages)
            .into_iter()
            .map(|(id, ..)| id.as_str())
            .collect();
        assert_eq!(order, ["bbb", "ccc", "aaa", "eee", "ddd"]);
    }

    /// Daml types named like Rust prelude items (`Option`, `Box`, `Some`,
    /// `None`) must not break the generated code, which therefore writes
    /// those with full paths. No DAR fixture has such types, so this builds
    /// them directly and writes `generated/shadowing_structs.rs`, which the
    /// `generated-check` crate compiles and round-trips.
    #[test]
    fn generated_code_survives_types_named_like_prelude_items() {
        use crate::daml_custom_data_type_reps::record::{DamlRecordFieldRep, VariantConstructor};
        let module = vec!["shadowing".to_string(), "Prelude".to_string()];
        let local = |name: &str, boxed: bool| ResolvedType {
            module_path: module.clone(),
            type_name: name.to_string(),
            type_args: vec![],
            boxed,
        };
        let builtin = |name: &str, args: Vec<ResolvedType>| ResolvedType {
            module_path: vec![],
            type_name: name.to_string(),
            type_args: args,
            boxed: false,
        };
        let field = |name: &str, t: ResolvedType| DamlRecordFieldRep {
            field_name: name.to_string(),
            resolved_type: t,
        };
        let record = |name: &str, fields| DamlRecordRep {
            module_path: module.clone(),
            record_name: name.to_string(),
            type_params: vec![],
            fields,
            is_template: false,
            template: None,
        };

        let mut tree = ModuleTree::new();
        tree.insert_record(record(
            "Option",
            vec![field(
                "value",
                builtin("DamlOptional", vec![builtin("DamlInt", vec![])]),
            )],
        ));
        // Box -> Vec -> Box, broken by a boxed variant payload.
        tree.insert_record(record(
            "Box",
            vec![
                field("label", local("Option", false)),
                field("inner", local("Vec", false)),
            ],
        ));
        tree.insert_record(record("Some", vec![field("x", builtin("DamlInt", vec![]))]));
        tree.insert_enum(DamlEnumRep {
            module_path: module.clone(),
            enum_name: "None".to_string(),
            constructors: vec!["A".to_string(), "B".to_string()],
        });
        tree.insert_variant(DamlVariantRep {
            module_path: module.clone(),
            variant_name: "Vec".to_string(),
            type_params: vec![],
            constructors: vec![
                VariantConstructor {
                    name: "Boxed".to_string(),
                    payload: local("Box", true),
                },
                VariantConstructor {
                    name: "Empty".to_string(),
                    payload: builtin("DamlUnit", vec![]),
                },
            ],
        });

        let tokens = tree.to_token_stream(&[]);
        let code = prettyplease::unparse(&syn::parse2(tokens).unwrap());
        std::fs::write(
            crate_root().join("generated").join("shadowing_structs.rs"),
            &code,
        )
        .unwrap();
    }
}
