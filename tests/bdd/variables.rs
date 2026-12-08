//! Steps about variables a method reads and assigns, and the files it depends on.
use crate::binding::{methods, names, params, remembered, the_method};
use crate::reads::variable_reads;
use crate::{tree, LynxerWorld};
use cucumber::then;
use lynxer::model::method::MM4Method;
use lynxer::model::traits::MM4File;
use lynxer::model::user::tips::TipCollection;
use lynxer::model::workspace::variables::WorkspaceVariables;
use lynxer::model::zip::ZipLoader;
use std::collections::BTreeSet;

#[then(regex = r#"^the file "([^"]+)" exists with at least (\d+) variables$"#)]
fn variables_file(world: &mut LynxerWorld, file: String, min: usize) {
    let vars = WorkspaceVariables::from_file(world.path(&file)).expect("variables");
    assert!(
        vars.variables.variable.len() >= min,
        "{} variables",
        vars.variables.variable.len()
    );
    let default_dir = world.path("~/out/MK100/Methods");
    world.methods_dir.get_or_insert(default_dir);
}

#[then(regex = r#"^some variables read by the methods are defined in "([^"]+)"$"#)]
fn reads_defined(world: &mut LynxerWorld, file: String) {
    let defined: BTreeSet<String> = WorkspaceVariables::from_file(world.path(&file))
        .expect("variables")
        .variables
        .variable
        .into_iter()
        .map(|v| v.name)
        .collect();
    let reads: Vec<String> = remembered(world)
        .iter()
        .flat_map(|(_, m)| variable_reads(m).0)
        .map(|(v, _)| v)
        .collect();
    assert!(reads.iter().any(|v| defined.contains(v)), "{reads:?}");
}

#[then("some variables read by the methods are assigned earlier in the same method")]
fn reads_assigned(world: &mut LynxerWorld) {
    assert!(remembered(world)
        .iter()
        .flat_map(|(_, m)| variable_reads(m).0)
        .any(|(_, earlier)| earlier));
}

#[then(regex = r#"^some variables read by the methods are defined nowhere in "([^"]+)"$"#)]
fn reads_undefined(world: &mut LynxerWorld, instrument: String) {
    let defined: BTreeSet<String> = WorkspaceVariables::from_file(
        world.path(&format!("~/out/{instrument}/WorkspaceVariables.config")),
    )
    .expect("variables")
    .variables
    .variable
    .into_iter()
    .map(|v| v.name)
    .collect();
    let methods = remembered(world);
    let assigned: BTreeSet<String> = methods
        .iter()
        .flat_map(|(_, m)| variable_reads(m).1)
        .collect();
    let reads: Vec<String> = methods
        .iter()
        .flat_map(|(_, m)| variable_reads(m).0)
        .map(|(v, _)| v)
        .collect();
    assert!(
        reads
            .iter()
            .any(|v| !defined.contains(v) && !assigned.contains(v)),
        "{reads:?}"
    );
}

#[then(
    regex = r#"^every "(Run Sub|Run Script)" Filename in the method resolves to a \.(?:met|cs) under "([^"]+)"$"#
)]
fn dependencies_resolve(world: &mut LynxerWorld, cmd: String, dir: String) {
    let dir = world.path(&dir);
    let default_dir = world.path("~/out/MK100/Methods");
    world.methods_dir.get_or_insert(default_dir);
    let mut seen = 0;
    for (_, method) in remembered(world) {
        for step in method
            .steps()
            .iter()
            .filter(|s| s.command_name().as_deref() == Some(cmd.as_str()))
        {
            let file = params(step)
                .into_iter()
                .find(|(n, _)| n == "Filename")
                .map(|(_, v)| v.replace('\\', "/"))
                .expect("Filename");
            assert!(
                dir.join(&file).is_file(),
                "{cmd} {file} missing under {}",
                dir.display()
            );
            seen += 1;
        }
    }
    assert!(seen > 0, "no {cmd} steps");
}

/// A method binds an arm's worktable, Left or Right; MM4 refuses any other
/// (tests/data/mm4/MK101-dual-worktable.log).
#[then(regex = r#"^every method of "([^"]+)" binds the Left or Right worktable$"#)]
fn binds_an_arm(world: &mut LynxerWorld, zip: String) {
    let mut loader = ZipLoader::new(world.path(&zip)).expect("zip");
    for entry in loader.find_method_entries() {
        let method = loader.load_method(&entry).expect("method");
        let names: Vec<&str> = method
            .resource_maps
            .iter()
            .map(|m| m.worktable_name.as_str())
            .collect();
        assert!(
            !names.is_empty() && names.iter().all(|n| matches!(*n, "Left" | "Right")),
            "{entry} binds {names:?}"
        );
    }
}

#[then(regex = r#"^every method under "([^"]+)" has a command named "([^"]+)"$"#)]
fn has_command(world: &mut LynxerWorld, dir: String, name: String) {
    for (path, method) in methods(&world.path(&dir)) {
        assert!(
            method
                .steps()
                .iter()
                .any(|s| s.command_name().as_deref() == Some(name.as_str())),
            "{}",
            path.display()
        );
    }
    world.methods_dir = Some(world.path(&dir));
}

#[then(regex = r#"^every tipTypeName parameter names a tip type defined in "([^"]+)"$"#)]
fn tip_types_defined(world: &mut LynxerWorld, file: String) {
    let defined: BTreeSet<String> = TipCollection::from_file(world.path(&file))
        .expect("tips")
        .tips
        .into_iter()
        .flatten()
        .map(|t| t.name)
        .collect();
    for (path, method) in remembered(world) {
        for tip in method.referenced_tip_types() {
            assert!(
                defined.contains(&tip),
                "{}: tip {tip:?} undefined",
                path.display()
            );
        }
    }
}

#[then(regex = r#"^every method under "([^"]+)" starts with a UTF-8 byte order mark$"#)]
fn methods_have_bom(world: &mut LynxerWorld, dir: String) {
    let files: Vec<_> = tree(&world.path(&dir))
        .into_iter()
        .filter(|(n, _)| n.ends_with(".met"))
        .collect();
    assert!(!files.is_empty());
    for (name, bytes) in files {
        assert!(bytes.starts_with(b"\xEF\xBB\xBF"), "{name} lacks a BOM");
    }
}

/// The catalog's tag, or a variable for a String parameter MethodManager
/// pairs with a literal (`volumeVariable`, `LocationNameVar`).
pub fn reference(p: &lynxer::model::catalog::Param) -> Option<&'static str> {
    let pair = p.name.ends_with("Variable") || p.name.ends_with("Var");
    p.reference
        .or((pair && p.ty.starts_with("System.String")).then_some("variable"))
}
