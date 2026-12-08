//! Steps about `lynxer import --bundle` (tests/features/import/carryover.feature).
use crate::binding::methods;
use crate::bundles::{kind, load, named, workspace};
use crate::reads::variable_reads;
use crate::run::lynxer;
use crate::slices::{dangling_axis_speeds, profile_names};
use crate::LynxerWorld;
use cucumber::{given, then, when};
use lynxer::model::traits::MM4File;
use lynxer::model::workspace::variables::WorkspaceVariables;
use std::collections::BTreeSet;
use std::path::Path;

/// A sibling pair whose first method imports into the second without
/// blocking (seed 44: a VVP96 workflow tree of three methods).
#[given(regex = r#"^a mock pair "MK100" and "MK200" with one method on "MK100"$"#)]
fn mock_pair(world: &mut LynxerWorld) {
    lynxer(
        world,
        "mock --seed 44 --instruments 2 --methods 1 --with runnable --out ~/pair",
        "",
    );
    assert!(world.output().status.success(), "mock failed");
}

#[given(regex = r#"^"([^"]+)" and "([^"]+)" are aliases for their workspaces$"#)]
fn aliases(world: &mut LynxerWorld, a: String, b: String) {
    for name in [a, b] {
        alias(world, name);
    }
}

#[given(regex = r#"^"([^"]+)" is an alias for its workspace$"#)]
fn alias(world: &mut LynxerWorld, name: String) {
    let path = workspace(world, &name);
    lynxer(
        world,
        &format!("alias --name {name} --instrument '{}'", path.display()),
        "",
    );
    assert!(world.output().status.success(), "alias {name} failed");
}

/// The workspace's top-level method: the first `.met` directly under
/// `Methods/` that is not a tool load or unload method.
pub fn top_method(dir: &Path) -> String {
    let mut names: Vec<String> = std::fs::read_dir(dir.join("Methods"))
        .expect("Methods/")
        .flatten()
        .map(|e| e.file_name().to_string_lossy().to_string())
        .filter(|n| n.ends_with(".met") && !n.starts_with("Load") && !n.starts_with("Unload"))
        .collect();
    names.sort();
    names.into_iter().next().expect("a top-level method")
}

#[given(regex = r#"^the method of "([^"]+)" is exported to "([^"]+)"$"#)]
#[when(regex = r#"^the method of "([^"]+)" is exported to "([^"]+)"$"#)]
fn exported(world: &mut LynxerWorld, name: String, bundle: String) {
    let method = top_method(&workspace(world, &name));
    lynxer(
        world,
        &format!("export --method '{method}' --instrument {name} --out {bundle}"),
        "",
    );
    assert!(
        world.output().status.success(),
        "export failed: {:?}",
        world.output()
    );
}

#[when(regex = r#"^I import "([^"]+)" into "([^"]+)" answering every prompt (yes|no)$"#)]
fn import_answering(world: &mut LynxerWorld, bundle: String, into: String, answer: String) {
    let answers = format!("{answer}\n").repeat(500);
    lynxer(
        world,
        &format!("import --bundle {bundle} --instrument {into}"),
        &answers,
    );
}

#[when(regex = r#"^I import "([^"]+)" into "([^"]+)" with (--yes|--dry-run)$"#)]
fn import_flag(world: &mut LynxerWorld, bundle: String, into: String, flag: String) {
    lynxer(
        world,
        &format!("import --bundle {bundle} --instrument {into} {flag}"),
        "",
    );
}

#[then(
    regex = r#"^every "Run Sub" Filename in the methods installed on "([^"]+)" resolves to a \.met on "[^"]+"$"#
)]
fn subs_resolve(world: &mut LynxerWorld, name: String) {
    let root = workspace(world, &name);
    for (path, method) in methods(&root.join("Methods")) {
        for step in method.find_steps_by_command("Run Sub") {
            let file = step
                .get_parameter("Filename")
                .unwrap_or_default()
                .replace('\\', "/");
            let found = root.join("Methods").join(&file).is_file() || root.join(&file).is_file();
            assert!(found, "{} runs {file}", path.display());
        }
    }
}

#[then(regex = r#"^every "Run Script" Filename resolves to a \.cs on "([^"]+)"$"#)]
fn scripts_resolve(world: &mut LynxerWorld, name: String) {
    let root = workspace(world, &name);
    for (path, method) in methods(&root.join("Methods")) {
        for step in method.find_steps_by_command("Run Script") {
            let file = step.get_parameter("Filename").unwrap_or_default();
            assert!(
                root.join("Scripts").join(&file).is_file(),
                "{} runs {file}",
                path.display()
            );
        }
    }
}

#[then(
    regex = r#"^every resource-map LocationName in the installed methods exists on that "([^"]+)" worktable$"#
)]
fn locations_exist(world: &mut LynxerWorld, name: String) {
    let root = workspace(world, &name);
    let data = load(&root);
    for (path, method) in methods(&root.join("Methods")) {
        for map in &method.resource_maps {
            let kind = lynxer::model::configuration::worktable::WorktableKind::from_name(
                &map.worktable_name,
            );
            let wt = kind
                .and_then(|k| data.worktable(k))
                .expect("bound worktable");
            for stack in &map.stacks {
                let found = wt.location(&stack.location_name).is_some();
                assert!(found, "{}: no nest {}", path.display(), stack.location_name);
            }
        }
    }
}

#[then(regex = r#"^every name the installed methods use is defined on "([^"]+)"$"#)]
fn names_defined(world: &mut LynxerWorld, name: String) {
    let root = workspace(world, &name);
    let (data, named) = (load(&root), named(&methods(&root.join("Methods"))));
    let dangling = dangling_axis_speeds(&root);
    assert!(
        dangling.is_empty(),
        "motion profiles on {name} name missing axis speeds {dangling:?}"
    );
    for id in kind(&named, &["labware-id"]) {
        assert!(
            data.plate(id).is_some() || data.tipbox(id).is_some(),
            "labware {id} undefined"
        );
    }
    for tip in kind(&named, &["tiptype"])
        .into_iter()
        .filter(|t| *t != "None")
    {
        assert!(data.tiptype(tip).is_some(), "tip type {tip} undefined");
    }
    let source = workspace(world, "MK100");
    let kinds = [
        "scheme",
        "pressure",
        "motion",
        "axis-speed",
        "gripper-speed",
    ];
    let (theirs, ours) = (profile_names(&root), profile_names(&source));
    for profile in kind(&named, &kinds)
        .into_iter()
        .filter(|p| ours.contains(*p))
    {
        assert!(theirs.contains(profile), "profile {profile} undefined");
    }
    let table = |dir: &Path| -> BTreeSet<String> {
        let vars = WorkspaceVariables::from_file(dir.join("WorkspaceVariables.config")).unwrap();
        vars.variables
            .variable
            .into_iter()
            .map(|v| v.name)
            .collect()
    };
    let (theirs, ours) = (table(&root), table(&source));
    for (_, method) in methods(&root.join("Methods")) {
        for (var, _) in variable_reads(&method)
            .0
            .into_iter()
            .filter(|(_, assigned)| !assigned)
        {
            assert!(
                !ours.contains(&var) || theirs.contains(&var),
                "variable {var} undefined"
            );
        }
    }
}
