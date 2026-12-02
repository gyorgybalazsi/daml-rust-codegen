//! Templates, choices and interfaces: the parts of a package that the
//! generated API layer (IDs, choices, interface conversions) is built from.

use crate::daml_custom_data_type_reps::record::{module_path, resolve_interned_dotted_name};
use crate::lf_protobuf::com::daml::daml_lf_2::{
    DefInterface, DefTemplate, Module, Package, TemplateChoice,
};
use crate::resolve_type::{
    ResolvedType, TypeResolutionContext, package_name_from_package, resolve_tycon, resolve_type,
};
use anyhow::{Context, Result};

/// The identifier of a template or interface, as the Ledger API names it.
#[derive(Debug, Clone)]
pub struct TypeIdRep {
    pub package_id: String,
    pub package_name: String,
    pub package_version: String,
    /// Dotted Daml module name, e.g. `Splice.Api.Token.HoldingV1`.
    pub module_name: String,
    pub entity_name: String,
}

#[derive(Debug, Clone)]
pub struct ChoiceRep {
    pub name: String,
    pub consuming: bool,
    pub arg: ResolvedType,
    pub ret: ResolvedType,
}

/// Extra information for a record that is a template's payload.
#[derive(Debug, Clone)]
pub struct TemplateInfo {
    pub type_id: TypeIdRep,
    pub choices: Vec<ChoiceRep>,
    /// The interfaces this template implements.
    pub implements: Vec<ResolvedType>,
}

#[derive(Debug, Clone)]
pub struct DamlInterfaceRep {
    /// Package name followed by the module path, like the other reps.
    pub module_path: Vec<String>,
    pub name: String,
    pub type_id: TypeIdRep,
    pub view: ResolvedType,
    pub choices: Vec<ChoiceRep>,
}

fn type_id(
    package_id: &str,
    package: &Package,
    module: &Module,
    entity_name: String,
) -> Result<TypeIdRep> {
    let metadata = package.metadata.as_ref();
    let interned = |i: i32| package.interned_strings.get(i as usize).cloned();
    Ok(TypeIdRep {
        package_id: package_id.to_string(),
        package_name: package_name_from_package(package).unwrap_or_default(),
        package_version: metadata
            .and_then(|m| interned(m.version_interned_str))
            .unwrap_or_default(),
        module_name: module_path(module, package)?.join("."),
        entity_name,
    })
}

fn choice_rep(
    choice: &TemplateChoice,
    package: &Package,
    ctx: &TypeResolutionContext,
) -> Result<ChoiceRep> {
    let name = package
        .interned_strings
        .get(choice.name_interned_str as usize)
        .cloned()
        .context("choice name out of bounds")?;
    let arg = choice
        .arg_binder
        .as_ref()
        .and_then(|b| b.r#type.as_ref())
        .map(|t| resolve_type(t, ctx))
        .context("choice without argument type")?;
    let ret = choice
        .ret_type
        .as_ref()
        .map(|t| resolve_type(t, ctx))
        .context("choice without return type")?;
    Ok(ChoiceRep {
        name,
        consuming: choice.consuming,
        arg,
        ret,
    })
}

fn choices(
    choices: &[TemplateChoice],
    package: &Package,
    ctx: &TypeResolutionContext,
) -> Result<Vec<ChoiceRep>> {
    let mut reps = choices
        .iter()
        .map(|c| choice_rep(c, package, ctx))
        .collect::<Result<Vec<_>>>()?;
    reps.sort_by(|a, b| a.name.cmp(&b.name));
    Ok(reps)
}

/// The template's entity name and its [`TemplateInfo`].
pub fn template_info(
    template: &DefTemplate,
    module: &Module,
    package: &Package,
    package_id: &str,
    ctx: &TypeResolutionContext,
) -> Result<(String, TemplateInfo)> {
    let name = resolve_interned_dotted_name(template.tycon_interned_dname, package)?
        .last()
        .cloned()
        .context("empty template name")?;
    let implements = template
        .implements
        .iter()
        .filter_map(|i| i.interface.as_ref())
        .map(|i| resolve_tycon(i, ctx))
        .collect();
    let info = TemplateInfo {
        type_id: type_id(package_id, package, module, name.clone())?,
        choices: choices(&template.choices, package, ctx)?,
        implements,
    };
    Ok((name, info))
}

pub fn interface_rep(
    interface: &DefInterface,
    module: &Module,
    package: &Package,
    package_id: &str,
    ctx: &TypeResolutionContext,
) -> Result<DamlInterfaceRep> {
    let name = resolve_interned_dotted_name(interface.tycon_interned_dname, package)?
        .last()
        .cloned()
        .context("empty interface name")?;
    let mut mp = vec![ctx.current_package_name.to_string()];
    mp.extend(module_path(module, package)?);
    let view = interface
        .view
        .as_ref()
        .map(|t| resolve_type(t, ctx))
        .context("interface without view type")?;
    Ok(DamlInterfaceRep {
        module_path: mp,
        type_id: type_id(package_id, package, module, name.clone())?,
        name,
        view,
        choices: choices(&interface.choices, package, ctx)?,
    })
}
