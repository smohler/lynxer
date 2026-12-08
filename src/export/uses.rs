//! What a method tree uses, read through the command catalog's notion of
//! what each parameter value names.
use crate::mock::catalog::{command, COMMANDS};
use crate::model::bundle::Uses;
use crate::model::catalog::{Command, Param};
use crate::model::method::{MM4Method, Step};
use std::collections::BTreeSet;

/// Parameters that write their variable rather than read it (MM4 ran each in
/// the tour: TimeStamp then Time past, Info, ForEach, ListParser, User Input).
const WRITES: &[(&str, &str)] = &[
    ("Begin Loop", "VariableName"),
    ("TimeStamp", "VariableName"),
    ("Time past", "_resultVariable"),
    ("Info", "OutputVariable"),
    ("Begin ForEach", "_elementVariable"),
    ("Begin ForEach", "_indexVariable"),
    ("ListParser", "OutputVariable"),
    ("User Input", "VariableName"),
];

/// Whether parameter `name` of `command` assigns its variable.
pub(super) fn writes(command: &str, name: &str) -> bool {
    name == "AssignToVariable" || WRITES.contains(&(command, name))
}

pub fn uses<'a>(methods: impl IntoIterator<Item = &'a MM4Method>) -> Uses {
    let mut uses = Uses::default();
    for method in methods {
        maps(method, &mut uses);
        let mut assigned = BTreeSet::new();
        for step in method.steps() {
            step_uses(step, &mut assigned, &mut uses);
        }
    }
    uses.tiptypes.retain(|t| t != "None");
    for set in [
        &mut uses.labware_ids,
        &mut uses.labware_names,
        &mut uses.locations,
    ] {
        set.retain(|v| !v.is_empty());
    }
    uses
}

fn maps(method: &MM4Method, uses: &mut Uses) {
    for map in &method.resource_maps {
        uses.worktables.insert(map.worktable_name.clone());
        uses.devices.insert(map.device_name.clone());
        for stack in &map.stacks {
            uses.locations.insert(stack.location_name.clone());
            for elem in &stack.elements {
                uses.labware_ids.insert(elem.labware_id.clone());
                uses.labware_names.insert(elem.labware_name.clone());
            }
        }
    }
}

fn step_uses(step: &Step, assigned: &mut BTreeSet<String>, uses: &mut Uses) {
    if let Some(id) = step.device_id() {
        uses.devices.insert(id.to_string());
    }
    let Some(name) = step.command_name() else {
        return;
    };
    let Some(cmd) = command(&name) else {
        unknown_uses(step, assigned, uses);
        uses.heads.extend(pipetting(&name));
        uses.unknown.insert(name);
        return;
    };
    uses.heads.extend(cmd.head().map(str::to_string));
    let schema = cmd.expanded_params();
    for (name, value) in parameters(step) {
        let embedded = tokens(&value).into_iter().filter(|t| !assigned.contains(t));
        uses.variables.extend(embedded.collect::<Vec<_>>());
        let param = schema.iter().find(|(n, _)| *n == name).map(|(_, p)| *p);
        let Some(reference) = param.and_then(reference) else {
            continue;
        };
        let set = match reference {
            "location" => &mut uses.locations,
            "labware-name" => &mut uses.labware_names,
            "labware-id" => &mut uses.labware_ids,
            "tiptype" => &mut uses.tiptypes,
            "scheme" | "pressure" | "motion" | "axis-speed" | "gripper-speed" => &mut uses.profiles,
            "variable" if writes(cmd.name, &name) => {
                uses.assigned.insert(value.clone());
                &mut *assigned
            }
            "variable" if assigned.contains(&value) => continue,
            "variable" => &mut uses.variables,
            _ => continue,
        };
        set.insert(value);
    }
}

/// The variables a command the catalog does not know reads and assigns,
/// by [`unknown`]. Without them a bundle missed the lock a station waits on
/// (`Wait For Variable`), and MM4 stopped it at its first step (smohler/lynxer-archive#61).
fn unknown_uses(step: &Step, assigned: &mut BTreeSet<String>, uses: &mut Uses) {
    for (key, value) in parameters(step) {
        let embedded = tokens(&value).into_iter().filter(|t| !assigned.contains(t));
        uses.variables.extend(embedded.collect::<Vec<_>>());
        match unknown(&key, &value) {
            Some("assigns") => {
                uses.assigned.insert(value.clone());
                assigned.insert(value);
            }
            Some(_) if !assigned.contains(&value) => {
                uses.variables.insert(value);
            }
            _ => {}
        }
    }
}

/// What a parameter of a command the catalog does not know names, by
/// MM4's key naming: `AssignToVariable` assigns a variable (`assigns`); a
/// key ending in `Variable` or `VariableName` (`_variableName`,
/// `rowOffsetVariable`) reads one, unless its value is a flag or a number
/// (`UseValueVariable=True`, `ClearVariable=False`).
pub fn unknown(key: &str, value: &str) -> Option<&'static str> {
    let key = key.to_lowercase();
    if key == "assigntovariable" {
        return Some("assigns");
    }
    let named = key.ends_with("variable") || key.ends_with("variablename");
    let flag = value.eq_ignore_ascii_case("true") || value.eq_ignore_ascii_case("false");
    (named && !flag && value.parse::<f64>().is_err()).then_some("variable")
}

/// The head a command the catalog does not know names when it is a
/// pipetting command on another tool (`Aspirate(24SV_Six)`, #21): its
/// parenthetical, where the catalog knows the command on a Lynx head. A
/// gripper or device named otherwise (`Grip(GripperLeft)`) is no head.
fn pipetting(name: &str) -> Option<String> {
    let (base, rest) = name.split_once('(')?;
    let head = rest.strip_suffix(')')?;
    let lynx = ["VVP96", "96SV", "384SV", "24SV"];
    let on = |c: &&Command| c.head().is_some_and(|h| lynx.contains(&h));
    let known = COMMANDS
        .iter()
        .filter(on)
        .any(|c| c.name.starts_with(&format!("{base}(")));
    known.then(|| head.to_string())
}

/// (key, value) of every non-empty step parameter.
pub(super) fn parameters(step: &Step) -> Vec<(String, String)> {
    step.properties
        .parameters
        .iter()
        .flat_map(|d| &d.items.items)
        .filter_map(|i| {
            Some((
                i.simple.first()?.value.clone(),
                i.simple.get(1)?.value.clone(),
            ))
        })
        .filter(|(_, v)| !v.is_empty())
        .collect()
}

/// What a parameter's value names: the catalog's tag, or a variable for a
/// String parameter MethodManager pairs with a literal (`volume` and
/// `volumeVariable`, `LocationName` and `LocationNameVar`). The catalog
/// tags only parameters whose fleet values mostly match table variables,
/// and most fleet methods set these variables themselves.
pub fn reference(param: &Param) -> Option<&'static str> {
    let pair = param.name.ends_with("Variable") || param.name.ends_with("Var");
    let string = param.ty.starts_with("System.String");
    param.reference.or((pair && string).then_some("variable"))
}

/// Variable names a text value embeds as `#name#` (`-1*#TIPS.shift.d#`).
pub fn tokens(value: &str) -> Vec<String> {
    let name =
        |s: &str| !s.is_empty() && s.chars().all(|c| c.is_alphanumeric() || "._".contains(c));
    value
        .split('#')
        .enumerate()
        .filter(|(i, s)| i % 2 == 1 && name(s))
        .map(|(_, s)| s.to_string())
        .collect()
}

#[cfg(test)]
mod tests {
    #[test]
    fn finds_embedded_variables() {
        assert_eq!(
            super::tokens("-1*#TIPS.shift.d# + #b_2#"),
            ["TIPS.shift.d", "b_2"]
        );
        assert!(super::tokens("plate #1 of 3").is_empty());
    }

    #[test]
    fn unknown_keys_name_variables_by_mm4_naming() {
        use super::unknown;
        assert_eq!(unknown("_variableName", "Lock.Left"), Some("variable"));
        assert_eq!(unknown("rowOffsetVariable", "Tips.row"), Some("variable"));
        assert_eq!(unknown("AssignToVariable", "n"), Some("assigns"));
        assert_eq!(unknown("UseValueVariable", "True"), None);
        assert_eq!(unknown("ClearVariable", "False"), None);
        assert_eq!(unknown("volume", "Lock.Left"), None);
    }

    #[test]
    fn a_pipetting_command_on_another_tool_names_its_head() {
        use super::pipetting;
        assert_eq!(pipetting("Aspirate(24SV_Six)").as_deref(), Some("24SV_Six"));
        assert_eq!(
            pipetting("Load Tips(VVP96_Right)").as_deref(),
            Some("VVP96_Right")
        );
        assert_eq!(pipetting("Grip(GripperLeft)"), None);
        assert_eq!(pipetting("Wait For Variable"), None);
    }
}
