//! Which variables a method reads from the table and which it assigns.
use lynxer::model::method::{MM4Method, Step};
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

pub fn table(dir: &Path) -> BTreeMap<String, String> {
    use lynxer::model::traits::MM4File;
    use lynxer::model::workspace::variables::WorkspaceVariables;
    let vars = WorkspaceVariables::from_file(dir.join("WorkspaceVariables.config")).unwrap();
    vars.variables
        .variable
        .into_iter()
        .map(|v| (v.name, v.value))
        .collect()
}

/// The value a method reading `name` gets from `table`: MM4 matches
/// variable names ignoring case, so `Plate` holds what `plate` reads.
pub fn held<'a>(table: &'a BTreeMap<String, String>, name: &str) -> Option<&'a String> {
    let mut found = table.iter().filter(|(t, _)| t.eq_ignore_ascii_case(name));
    found.next().map(|(_, v)| v)
}

/// (command, parameter) pairs that assign their variable, beside every
/// `AssignToVariable` (MM4 tour; If, Else If and Loop Until read `VariableName`).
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

fn writes(step: &Step, name: &str) -> bool {
    let cmd = step.command_name().unwrap_or_default();
    name == "AssignToVariable" || WRITES.contains(&(cmd.as_str(), name))
}

/// Variables one step assigns.
fn assigns(step: &Step) -> Vec<String> {
    let names = WRITES.iter().map(|(_, n)| *n).chain(["AssignToVariable"]);
    let set = names.filter(|n| writes(step, n));
    set.filter_map(|n| step.get_parameter(n)).collect()
}

/// (variables read before the method assigns them, variables it assigns).
pub fn flow(method: &MM4Method) -> (BTreeSet<String>, BTreeSet<String>) {
    let (mut read, mut assigned) = (BTreeSet::new(), BTreeSet::new());
    for step in method.steps() {
        read.extend(reads(step).into_iter().filter(|v| !assigned.contains(v)));
        assigned.extend(assigns(step));
    }
    assigned.retain(|v: &String| !v.is_empty());
    (read, assigned)
}

/// Variable names one step reads: tagged or paired (`volumeVariable`,
/// `LocationNameVar`) parameters, and `#name#` tokens in any text value.
fn reads(step: &Step) -> Vec<String> {
    let Some(cmd) = step
        .command_name()
        .and_then(|n| lynxer::mock::catalog::command(&n))
    else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for (name, param) in cmd.expanded_params() {
        let value = step.get_parameter(&name).unwrap_or_default();
        let pair = name.ends_with("Variable") || name.ends_with("Var");
        let string = param.ty.starts_with("System.String") && !writes(step, &name);
        if param.reference == Some("variable") || (pair && string) {
            out.push(value.clone());
        }
        let tokens = value.split('#').skip(1).step_by(2).map(str::to_string);
        out.extend(tokens.filter(|t| !t.is_empty() && !t.contains(' ')));
    }
    out.retain(|v| !v.is_empty());
    out
}
