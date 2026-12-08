//! Steps about composed workflows (tests/features/tool/workflow.feature).
use crate::binding::methods;
use crate::LynxerWorld;
use cucumber::then;
use std::collections::BTreeSet;
use std::path::Path;

/// Every command name used by a method under `dir`, parenthetical dropped.
fn used(dir: &Path) -> BTreeSet<String> {
    methods(dir)
        .iter()
        .flat_map(|(_, m)| m.steps().iter().filter_map(|s| s.command_name()))
        .map(|n| n.split('(').next().unwrap_or_default().to_string())
        .collect()
}

#[then(regex = r#"^the methods under "([^"]+)" use at least (\d+) distinct commands$"#)]
fn at_least(world: &mut LynxerWorld, dir: String, most: usize) {
    let used = used(&world.path(&dir));
    assert!(used.len() >= most, "{} commands: {used:?}", used.len());
}

#[then(regex = r#"^the methods under "([^"]+)" include (.+)$"#)]
fn include(world: &mut LynxerWorld, dir: String, list: String) {
    let used = used(&world.path(&dir));
    let missing: Vec<&str> = list
        .split(", ")
        .map(|n| n.trim_matches('"'))
        .filter(|n| !used.contains(*n))
        .collect();
    assert!(missing.is_empty(), "missing {missing:?} from {used:?}");
}
