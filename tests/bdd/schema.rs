//! Steps about step identities and parameter schemas.
use crate::methods::{params, remember, remembered};
use crate::LynxerWorld;
use cucumber::then;
use lynxer::mock::catalog::command;
use lynxer::model::catalog::grid;
use lynxer::model::traits::MM4File;
use lynxer::model::workspace::MM4Workspace;
use std::collections::BTreeSet;

#[then(
    regex = r#"^every step in the methods under "([^"]+)" has a CommandId equal to the catalog id for its CommandName$"#
)]
fn command_ids(world: &mut LynxerWorld, dir: String) {
    for (path, method) in remember(world, &dir) {
        for step in method.steps() {
            let name = step.command_name().expect("CommandName");
            let cmd = command(&name)
                .unwrap_or_else(|| panic!("{}: {name} not in catalog", path.display()));
            assert_eq!(
                step.command_id().map(|u| u.to_string()).as_deref(),
                Some(cmd.id),
                "{}: {name}",
                path.display()
            );
        }
    }
}

#[then(
    regex = r#"^every (Logic|Lynx) step's DeviceId is the (?:Core|Liquid Handler) device id of "([^"]+)"$"#
)]
fn device_ids(world: &mut LynxerWorld, device: String, workspace: String) {
    let ws = MM4Workspace::from_file(world.path(&workspace)).expect("Workspace.config");
    let id = ws
        .devices
        .device
        .iter()
        .find(|d| d.name == device)
        .map(|d| d.id.to_lowercase())
        .expect("device");
    for (path, method) in remembered(world) {
        for step in method.steps() {
            let cmd = step
                .command_name()
                .and_then(|n| command(&n))
                .expect("catalog command");
            if cmd.device == device {
                assert_eq!(
                    step.device_id().map(|u| u.to_string()),
                    Some(id.clone()),
                    "{}: {}",
                    path.display(),
                    cmd.name
                );
            }
        }
    }
}

#[then("every step's VID parameter equals its CommandId")]
fn vid_equals_command_id(world: &mut LynxerWorld) {
    for (path, method) in remembered(world) {
        for step in method.steps() {
            if let Some((_, vid)) = params(step).into_iter().find(|(n, _)| n == "VID") {
                assert_eq!(
                    Some(vid),
                    step.command_id().map(|u| u.to_string()),
                    "{}",
                    path.display()
                );
            }
        }
    }
}

#[then(
    regex = r#"^every liquid-handling step in the methods under "([^"]+)" is named with suffix "\(([^)]+)\)"$"#
)]
fn head_suffix(world: &mut LynxerWorld, dir: String, head: String) {
    for (path, method) in remember(world, &dir) {
        for step in method.steps() {
            let name = step.command_name().expect("CommandName");
            if command(&name).is_some_and(|c| c.device == "Lynx") {
                assert!(
                    name.ends_with(&format!("({head})")),
                    "{}: {name}",
                    path.display()
                );
            }
        }
    }
}

#[then("the parameter schema of each step matches the catalog schema for that command")]
fn schema_matches(world: &mut LynxerWorld) {
    for (path, method) in remembered(world) {
        for step in method.steps() {
            let cmd = step
                .command_name()
                .and_then(|n| command(&n))
                .expect("catalog command");
            let expected: Vec<String> = cmd.expanded_params().into_iter().map(|(n, _)| n).collect();
            let actual: Vec<String> = params(step).into_iter().map(|(n, _)| n).collect();
            assert_eq!(actual, expected, "{}: {}", path.display(), cmd.name);
        }
    }
}

#[then(regex = r#"^every Aspirate step has parameters "([^"]+)" through "([^"]+)"$"#)]
fn aspirate_channels(world: &mut LynxerWorld, first: String, last: String) {
    let (a, field) = first.split_once('.').expect("A01.volume");
    let (z, _) = last.split_once('.').expect("H12.volume");
    let default_dir = world.path("~/out/MK100/Methods");
    world.methods_dir.get_or_insert(default_dir);
    for (path, method) in remembered(world) {
        for step in method
            .steps()
            .iter()
            .filter(|s| s.command_name().is_some_and(|n| n.starts_with("Aspirate(")))
        {
            let names: BTreeSet<String> = params(step).into_iter().map(|(n, _)| n).collect();
            for channel in grid(a, z) {
                assert!(
                    names.contains(&format!("{channel}.{field}")),
                    "{}: missing {channel}.{field}",
                    path.display()
                );
            }
        }
    }
}

#[then(regex = r#"^every Aspirate step under "([^"]+)" has parameter "([^"]+)" and no "([^"]+)"$"#)]
fn aspirate_single_block(world: &mut LynxerWorld, dir: String, present: String, absent: String) {
    for (path, method) in remember(world, &dir) {
        for step in method
            .steps()
            .iter()
            .filter(|s| s.command_name().is_some_and(|n| n.starts_with("Aspirate(")))
        {
            let names: BTreeSet<String> = params(step).into_iter().map(|(n, _)| n).collect();
            assert!(
                names.contains(&present) && !names.contains(&absent),
                "{}: {names:?}",
                path.display()
            );
        }
    }
}
