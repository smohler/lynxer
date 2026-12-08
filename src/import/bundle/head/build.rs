//! Steps and parameter items as the catalog shapes them.
use crate::mock::catalog::device;
use crate::model::catalog::{Command, Param};
use crate::model::method::{ParameterItem, SimpleParameter, Step};

/// (name, value) of every parameter a step carries, in order.
pub(super) fn params(step: &Step) -> Vec<(String, &SimpleParameter)> {
    let items = step.properties.parameters.iter();
    items
        .flat_map(|d| &d.items.items)
        .filter(|i| i.simple.len() > 1)
        .map(|i| (i.simple[0].value.clone(), &i.simple[1]))
        .collect()
}

pub(super) fn item(name: &str, value: SimpleParameter) -> ParameterItem {
    let key = SimpleParameter {
        value: name.to_string(),
        param_type: None,
        is_null: false,
    };
    ParameterItem {
        simple: vec![key, value],
    }
}

pub(super) fn typed(ty: &str, value: &str) -> SimpleParameter {
    SimpleParameter {
        value: value.to_string(),
        param_type: Some(ty.to_string()),
        is_null: ty == "Null",
    }
}

/// What a parameter holds when the source step says nothing about it: no
/// variable, else the fleet's usual value.
pub(super) fn usual(name: &str, param: &Param) -> SimpleParameter {
    let variable = name.ends_with("Variable") || name.ends_with("VariableName");
    let value = match (param.ty.starts_with("System.String") && variable, param.ty) {
        (true, _) | (_, "Null") => "",
        _ => param.default.unwrap_or(""),
    };
    typed(param.ty, value)
}

/// `like` turned into a step of `cmd`: its own enabled state and timing,
/// the command's identity, the given parameters.
pub(super) fn retarget(like: &Step, cmd: &Command, items: Vec<ParameterItem>) -> Step {
    let mut step = like.clone();
    let device = device(cmd.device).map(|d| d.id);
    for prop in &mut step.properties.simple_properties {
        match prop.name.as_str() {
            "CommandId" => prop.value = cmd.id.to_string(),
            "CommandName" => prop.value = cmd.name.to_string(),
            // The Lynx keeps the id the workspace gave it; Logic's is fixed.
            "DeviceId" if cmd.device != "Lynx" => {
                prop.value = device.unwrap_or_default().to_string()
            }
            _ => {}
        }
    }
    let dict = step
        .properties
        .parameters
        .get_or_insert_with(Default::default);
    dict.items.items = items;
    step
}

/// A step of `cmd` holding the fleet's usual values, except `overrides`.
pub(in crate::import::bundle) fn plain(
    like: &Step,
    cmd: &Command,
    overrides: &[(&str, &str)],
) -> Step {
    let schema = cmd.expanded_params();
    let items = schema.iter().map(|(name, param)| {
        let value = match overrides.iter().find(|(k, _)| k == name) {
            Some((_, v)) => typed(param.ty, v),
            None if param.reference == Some("vid") => typed(param.ty, cmd.id),
            None => usual(name, param),
        };
        item(name, value)
    });
    retarget(like, cmd, items.collect())
}
