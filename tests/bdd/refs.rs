//! Steps about values a step takes literally or from a variable
//! (tests/features/tool/references.feature).
use crate::binding::{methods, params};
use crate::LynxerWorld;
use cucumber::then;
use lynxer::model::method::MM4Method;
use lynxer::model::traits::MM4File;
use lynxer::model::workspace::variables::WorkspaceVariables;
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

/// One referenced value: the variable, the literal beside it, and what the
/// method assigned the variable before that step (`None`: the table's).
type Ref = (String, String, Option<String>);

/// Every reference in `method`, in step order.
fn references(method: &MM4Method) -> Vec<Ref> {
    let mut assigned: BTreeMap<String, String> = BTreeMap::new();
    let mut out = Vec::new();
    for step in method.steps() {
        let p: BTreeMap<String, String> = params(step).into_iter().collect();
        let mut found: Vec<(String, String)> = p
            .iter()
            .filter_map(|(name, var)| {
                let base = name
                    .strip_suffix("Variable")
                    .or_else(|| name.strip_suffix("Var"))?;
                let literal = percent(base, p.get(base)?);
                (!var.is_empty() && !literal.is_empty()).then(|| (var.clone(), literal))
            })
            .collect();
        if p.get("UseValueVariable").map(String::as_str) == Some("True") {
            found.push((p["ValueVariable"].clone(), p["VariableValue"].clone()));
        }
        for (var, literal) in found {
            let held = assigned.get(&var).cloned();
            out.push((var, literal, held));
        }
        if let (Some(var), Some(value)) = (p.get("AssignToVariable"), p.get("Expression")) {
            assigned.insert(var.clone(), value.clone());
        }
    }
    out
}

/// MM4 reads a tip-load force variable as a percent, its literal as a
/// fraction: 0.3 and 30 load with the same force.
fn percent(base: &str, literal: &str) -> String {
    match literal.parse::<f64>() {
        Ok(v) if base == "loadZForceFraction" => format!("{}", (v * 100.0).round()),
        _ => literal.to_string(),
    }
}

fn table(inst: &Path) -> BTreeMap<String, String> {
    WorkspaceVariables::from_file(inst.join("WorkspaceVariables.config"))
        .expect("variables")
        .variables
        .variable
        .into_iter()
        .map(|v| (v.name, v.value))
        .collect()
}

/// A reference must give the step exactly what its literal says, so a run
/// is the same whichever field MM4 reads.
#[then(regex = r#"^every referenced variable under "([^"]+)" holds its literal's value$"#)]
fn refs_hold_literals(world: &mut LynxerWorld, inst: String) {
    let inst = world.path(&inst);
    let table = table(&inst);
    for (path, method) in methods(&inst.join("Methods")) {
        for (var, literal, assigned) in references(&method) {
            let held = assigned.or_else(|| table.get(&var).cloned());
            assert_eq!(held, Some(literal), "{} references {var}", path.display());
        }
    }
}

#[then(
    regex = r#"^the methods under "([^"]+)" mix literal and referenced values, from the table and from the method$"#
)]
fn refs_mixed(world: &mut LynxerWorld, inst: String) {
    let inst = world.path(&inst);
    let all: Vec<Vec<Ref>> = methods(&inst.join("Methods"))
        .iter()
        .map(|(_, m)| references(m))
        .collect();
    let refs: Vec<&Ref> = all.iter().flatten().collect();
    assert!(
        refs.iter().any(|r| r.2.is_some()),
        "no method-assigned reference"
    );
    assert!(
        refs.iter().any(|r| r.2.is_none()),
        "no reference to the table"
    );
    let mut users: BTreeMap<&str, usize> = BTreeMap::new();
    for method in &all {
        let names: BTreeSet<&str> = method
            .iter()
            .filter(|r| r.2.is_none())
            .map(|r| r.0.as_str())
            .collect();
        for n in names {
            *users.entry(n).or_default() += 1;
        }
    }
    assert!(
        users.values().any(|n| *n > 1),
        "no table variable shared by two methods"
    );
}

/// Value of every variable `method` can read: the workspace table at `inst`,
/// overridden by what the method assigns itself.
pub fn visible(inst: &Path, method: &MM4Method) -> BTreeMap<String, String> {
    let mut out = table(inst);
    for step in method.steps() {
        let p: BTreeMap<String, String> = params(step).into_iter().collect();
        if let (Some(var), Some(value)) = (p.get("AssignToVariable"), p.get("Expression")) {
            out.insert(var.clone(), value.clone());
        }
    }
    out
}

/// A plate a step takes from a variable must be a labware instance the
/// method places, as the literal `plate` would have named.
#[then(regex = r#"^every plate variable under "([^"]+)" holds a placed instance$"#)]
fn plate_vars_placed(world: &mut LynxerWorld, inst: String) {
    let inst = world.path(&inst);
    for (path, method) in methods(&inst.join("Methods")) {
        let vars = visible(&inst, &method);
        let placed: BTreeSet<&str> = method
            .resource_maps
            .iter()
            .flat_map(|m| &m.stacks)
            .flat_map(|s| &s.elements)
            .map(|e| e.name.as_str())
            .collect();
        for step in method.steps() {
            let p: BTreeMap<String, String> = params(step).into_iter().collect();
            let Some(var) = p.get("plateVariable").filter(|v| !v.is_empty()) else {
                continue;
            };
            let held = vars.get(var).map(String::as_str);
            assert!(
                held.is_some_and(|h| placed.contains(h)),
                "{} plateVariable {var} holds {held:?}",
                path.display()
            );
        }
    }
}
