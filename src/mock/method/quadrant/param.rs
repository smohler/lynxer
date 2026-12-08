//! Parameters the catalog's schemas mostly lack: where a liquid step lands
//! on a 384-well plate, and the variable a tip step reads its tipbox from.
//! They sit where the fleet writes them, right after the plate.
use crate::model::catalog::Command;
use crate::model::method::{ParameterItem, SimpleParameter, Step};

pub(super) const INT: &str = "System.Int32, mscorlib";
pub(super) const TEXT: &str = "System.String, mscorlib";
const OFFSETS: [&str; 4] = [
    "rowOffset",
    "rowOffsetVariable",
    "columnOffset",
    "columnOffsetVariable",
];

/// Leave `step` with exactly the `wanted` row and column offsets (name,
/// type, value), in order after `plate`/`plateVariable`; none wanted, none
/// carried.
pub(super) fn offsets(step: &mut Step, wanted: &[(&str, &str, String)]) {
    let Some(items) = items(step) else {
        return;
    };
    items.retain(|i| !OFFSETS.contains(&i.simple[0].value.as_str()));
    let after = items
        .iter()
        .rposition(|i| matches!(i.simple[0].value.as_str(), "plate" | "plateVariable"))
        .map_or(items.len(), |at| at + 1);
    let new = wanted.iter().map(|(name, ty, value)| item(name, ty, value));
    items.splice(after..after, new);
}

/// Have a tip step take its tipbox from `var`, as the fleet writes it: an
/// SV step names only the variable (`plateVariable` in place of `plate`), a
/// VVP96 step keeps the tipbox and names the variable beside it.
pub(super) fn by_variable(step: &mut Step, cmd: &Command, var: &str) {
    let alone = !cmd.name.ends_with("(VVP96)");
    let Some(items) = items(step) else {
        return;
    };
    let at =
        |items: &[ParameterItem], name: &str| items.iter().position(|i| i.simple[0].value == name);
    match (at(items, "plateVariable"), at(items, "plate")) {
        (Some(i), _) => items[i].simple[1].value = var.to_string(),
        (None, Some(i)) if alone => {
            items[i].simple[0].value = "plateVariable".to_string();
            items[i].simple[1].value = var.to_string();
        }
        (None, Some(i)) => items.insert(i + 1, item("plateVariable", TEXT, var)),
        (None, None) => {}
    }
}

fn items(step: &mut Step) -> Option<&mut Vec<ParameterItem>> {
    Some(&mut step.properties.parameters.as_mut()?.items.items)
}

fn item(name: &str, ty: &str, value: &str) -> ParameterItem {
    let simple = |value: &str, ty: Option<&str>| SimpleParameter {
        value: value.to_string(),
        param_type: ty.map(str::to_string),
        is_null: false,
    };
    ParameterItem {
        simple: vec![simple(name, None), simple(value, Some(ty))],
    }
}
