//! A bundle method renamed for where it lands: the nests, labware, table
//! variables and called files the import renamed, wherever a step names them.
use crate::export::uses::{reference, unknown};
use crate::mock::catalog::command;
use crate::model::install::Rewrites;
use crate::model::method::{MM4Method, Step};
use std::collections::BTreeMap;

/// Rename nests, labware, variables and called files (`files`: Run Sub /
/// Run Script Filename values, lowercase with `/`, to their new value)
/// wherever the method names them.
pub(super) fn rewrite(method: &mut MM4Method, rw: &Rewrites, files: &BTreeMap<String, String>) {
    for stack in method
        .resource_maps
        .iter_mut()
        .flat_map(|m| m.stacks.iter_mut())
    {
        swap(&mut stack.location_name, &rw.locations);
        for elem in &mut stack.elements {
            swap(&mut elem.labware_id, &rw.labware_ids);
            swap(&mut elem.labware_name, &rw.labware_names);
        }
    }
    for step in method.steps_mut() {
        one(step, rw, files);
    }
}

/// Rename what one step's parameters name. A command the catalog does not
/// know names variables by MM4's key naming ([`unknown`]), and only those.
fn one(step: &mut Step, rw: &Rewrites, files: &BTreeMap<String, String>) {
    let cmd = step.command_name().and_then(|n| command(&n));
    let schema = cmd.map(|c| c.expanded_params()).unwrap_or_default();
    let calls = cmd.is_some_and(|c| matches!(c.name, "Run Sub" | "Run Script"));
    let items = step
        .properties
        .parameters
        .iter_mut()
        .flat_map(|d| d.items.items.iter_mut());
    for item in items.filter(|i| i.simple.len() > 1) {
        let key = item.simple[0].value.clone();
        let value = &mut item.simple[1].value;
        *value = retoken(value, &rw.variables);
        let named = match cmd {
            Some(_) => schema
                .iter()
                .find(|(n, _)| *n == key)
                .and_then(|(_, p)| reference(p)),
            None => unknown(&key, value),
        };
        match named {
            Some("location") => swap(value, &rw.locations),
            Some("labware-id") => swap(value, &rw.labware_ids),
            Some("labware-name") => swap(value, &rw.labware_names),
            Some("variable" | "assigns") => swap(value, &rw.variables),
            _ if calls && key == "Filename" => {
                if let Some(new) = files.get(&value.replace('\\', "/").to_lowercase()) {
                    *value = new.clone();
                }
            }
            _ => {}
        }
    }
}

fn swap(value: &mut String, map: &BTreeMap<String, String>) {
    if let Some(new) = map.get(value.as_str()) {
        *value = new.clone();
    }
}

/// `#old#` tokens in a text value renamed to `#new#`.
fn retoken(value: &str, renamed: &BTreeMap<String, String>) -> String {
    let mut out = value.to_string();
    for (old, new) in renamed {
        out = out.replace(&format!("#{old}#"), &format!("#{new}#"));
    }
    out
}

#[cfg(test)]
mod tests {
    use crate::model::install::Rewrites;
    use crate::model::method::{
        MM4Method, ParameterDictionary, ParameterItem, ParameterItems, SimpleParameter, Step,
        StepProperties, StepSimpleProperty,
    };

    /// A `Wait For Variable` step (a command the catalog does not know).
    fn wait(params: &[(&str, &str)]) -> Step {
        let simple = |v: &str| SimpleParameter {
            value: v.to_string(),
            param_type: Some("System.String, mscorlib".to_string()),
            is_null: false,
        };
        let items = params.iter().map(|(k, v)| ParameterItem {
            simple: vec![simple(k), simple(v)],
        });
        Step {
            properties: StepProperties {
                simple_properties: vec![StepSimpleProperty {
                    name: "CommandName".to_string(),
                    value: "Wait For Variable".to_string(),
                }],
                parameters: Some(ParameterDictionary {
                    items: ParameterItems {
                        items: items.collect(),
                    },
                }),
            },
        }
    }

    /// smohler/lynxer-archive#61: export ships what a command the catalog does not know reads, and
    /// import renames it there as anywhere else.
    #[test]
    fn unknown_commands_ship_and_follow_their_variables() {
        let mut method = MM4Method::default();
        method.steps_mut().push(wait(&[
            ("_variableName", "Lock.Left"),
            ("_compareWith", "Lock.Left"),
            ("_timestampVariable", "#Lock.Left#"),
            ("UseValueVariable", "True"),
        ]));
        method.steps_mut().push(wait(&[
            ("AssignToVariable", "Got"),
            ("_variableName", "Got"),
        ]));
        let uses = crate::export::uses::uses([&method]);
        assert!(uses.variables.contains("Lock.Left"));
        assert!(!uses.variables.contains("True"));
        assert!(uses.assigned.contains("Got") && !uses.variables.contains("Got"));
        assert!(uses.unknown.contains("Wait For Variable"));
        let mut rw = Rewrites::default();
        rw.variables
            .insert("Lock.Left".to_string(), "Lock.Left_MK100".to_string());
        super::rewrite(&mut method, &rw, &Default::default());
        let step = &method.steps()[0];
        let got = |k: &str| step.get_parameter(k).unwrap();
        assert_eq!(got("_variableName"), "Lock.Left_MK100");
        assert_eq!(got("_compareWith"), "Lock.Left", "not a variable key");
        assert_eq!(got("_timestampVariable"), "#Lock.Left_MK100#");
        assert_eq!(got("UseValueVariable"), "True");
    }
}
