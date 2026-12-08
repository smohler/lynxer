//! Steps about methods an MM4 test-mode run can resolve
//! (tests/features/tool/runnable.feature).
use crate::binding::{methods, params};
use crate::hardware::{hardware, instruments};
use crate::reads::variable_reads;
use crate::LynxerWorld;
use cucumber::then;
use lynxer::model::traits::MM4File;
use lynxer::model::user::tips::TipCollection;
use lynxer::model::workspace::variables::WorkspaceVariables;
use std::collections::BTreeSet;
use std::path::Path;

#[then(regex = r#"^no method under "([^"]+)" runs a script$"#)]
fn no_scripts(world: &mut LynxerWorld, dir: String) {
    for (path, method) in methods(&world.path(&dir)) {
        let scripted = method
            .steps()
            .iter()
            .any(|s| s.command_name().as_deref() == Some("Run Script"));
        assert!(!scripted, "{} runs a script", path.display());
    }
}

#[then(
    regex = r#"^every variable a method under "([^"]+)" reads is defined in its workspace or assigned earlier$"#
)]
fn reads_resolve(world: &mut LynxerWorld, dir: String) {
    for inst in instruments(&world.path(&dir)) {
        let defined: BTreeSet<String> =
            WorkspaceVariables::from_file(inst.join("WorkspaceVariables.config"))
                .expect("variables")
                .variables
                .variable
                .into_iter()
                .map(|v| v.name)
                .collect();
        for (path, method) in methods(&inst.join("Methods")) {
            for (var, earlier) in variable_reads(&method).0 {
                // `Lynx.<arm>.CurrentTool` and friends come from the device.
                let ok = earlier || defined.contains(&var) || var.starts_with("Lynx.");
                assert!(ok, "{} reads undefined {var}", path.display());
            }
        }
    }
}

/// Smallest tip volume the instrument defines, in ul.
fn smallest_tip(inst: &Path) -> f64 {
    TipCollection::from_file(inst.join("User.TipType.config"))
        .expect("tip types")
        .tips
        .iter()
        .flatten()
        .map(|t| t.volume)
        .fold(f64::MAX, f64::min)
}

fn tool_max(inst: &Path, tool: &str) -> f64 {
    hardware(inst)
        .pipette_tools
        .iter()
        .find(|t| t.get("Name").map(String::as_str) == Some(tool))
        .and_then(|t| t.get("MaxVolume")?.parse().ok())
        .unwrap_or_else(|| panic!("{}: no MaxVolume for {tool}", inst.display()))
}

#[then(
    regex = r#"^every channel volume in a method under "([^"]+)" fits the tip types and pipette tool of its instrument$"#
)]
fn volumes_fit(world: &mut LynxerWorld, dir: String) {
    for inst in instruments(&world.path(&dir)) {
        let tip = smallest_tip(&inst);
        for (path, method) in methods(&inst.join("Methods")) {
            for step in method.steps() {
                let name = step.command_name().unwrap_or_default();
                let Some(tool) = name.rsplit_once('(').map(|(_, t)| t.trim_end_matches(')')) else {
                    continue;
                };
                for (param, value) in params(step).iter().filter(|(p, _)| p.ends_with(".volume")) {
                    let v: f64 = value.parse().unwrap_or(0.0);
                    let cap = tip.min(tool_max(&inst, tool));
                    assert!(v <= cap, "{}: {name} {param}={v} > {cap}", path.display());
                }
            }
        }
    }
}

#[then(
    regex = r#"^every load and unload method a Lynx.config under "([^"]+)" names exists in its Methods folder$"#
)]
fn tool_methods_exist(world: &mut LynxerWorld, dir: String) {
    for inst in instruments(&world.path(&dir)) {
        for tool in &hardware(&inst).pipette_tools {
            for key in ["LoadToolMethod", "UnloadToolMethod"] {
                let Some(stem) = tool.get(key).filter(|s| !s.is_empty()) else {
                    continue;
                };
                let rel = format!("{}.met", stem.replace('\\', "/"));
                let path = inst.join("Methods").join(rel);
                assert!(
                    path.is_file(),
                    "{} names missing {stem}.met",
                    inst.display()
                );
            }
        }
    }
}

/// Get Lid keeps the lid in the gripper until Put Lid, so a Move Plate in
/// between fails (tests/data/mm4/MK6129760292619971758-lid-gripper.log).
#[then(regex = r#"^no method under "([^"]+)" moves a plate while its gripper holds a lid$"#)]
fn gripper_free(world: &mut LynxerWorld, dir: String) {
    for inst in instruments(&world.path(&dir)) {
        for (path, method) in methods(&inst.join("Methods")) {
            let mut lid = false;
            for name in method.steps().iter().filter_map(|s| s.command_name()) {
                lid = match name.split('(').next() {
                    Some("Get Lid") => true,
                    Some("Put Lid") => false,
                    Some("Move Plate") if lid => {
                        panic!("{} moves a lidded gripper", path.display())
                    }
                    _ => lid,
                };
            }
        }
    }
}
