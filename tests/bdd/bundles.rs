//! Steps about `lynxer export` bundles (tests/features/import/export.feature).
//! The oracle reads the bundle with the test's own helpers and the command
//! catalog, never through `lynxer::export`.
use crate::binding::{methods, params};
use crate::{tree, LynxerWorld};
use cucumber::{given, then};
use lynxer::mock::catalog::command;
use lynxer::model::method::MM4Method;
use lynxer::model::zip::{InstrumentData, ZipLoader};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

/// The bundle unpacked under the home; returns its workspace root folder.
pub fn unpack(world: &LynxerWorld, bundle: &str) -> PathBuf {
    let zip = world.path(bundle);
    let stem = zip.file_stem().unwrap().to_string_lossy().to_string();
    let dir = world.home().join(".unpacked").join(stem);
    let _ = std::fs::remove_dir_all(&dir);
    let file = std::fs::File::open(&zip).unwrap_or_else(|e| panic!("{}: {e}", zip.display()));
    zip::ZipArchive::new(file).unwrap().extract(&dir).unwrap();
    std::fs::read_dir(&dir)
        .unwrap()
        .flatten()
        .map(|e| e.path())
        .find(|p| p.join("Workspace.config").exists())
        .expect("bundle root")
}

/// The workspace folder named `name` somewhere under the home.
pub fn workspace(world: &LynxerWorld, name: &str) -> PathBuf {
    walkdir::WalkDir::new(world.home())
        .into_iter()
        .flatten()
        .map(|e| e.into_path())
        .filter(|p| !p.components().any(|c| c.as_os_str() == ".unpacked"))
        .find(|p| p.ends_with(name) && p.join("Workspace.config").exists())
        .unwrap_or_else(|| panic!("no workspace {name} under the home"))
}

pub fn load(path: &Path) -> InstrumentData {
    ZipLoader::new(path).unwrap().load_instrument().unwrap()
}

/// Values by what they name (`location`, `scheme`, ...), over every step.
pub fn named(methods: &[(PathBuf, MM4Method)]) -> BTreeMap<String, BTreeSet<String>> {
    let mut out: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for step in methods.iter().flat_map(|(_, m)| m.steps()) {
        let Some(cmd) = step.command_name().and_then(|n| command(&n)) else {
            continue;
        };
        let schema = cmd.expanded_params();
        for (name, value) in params(step).into_iter().filter(|(_, v)| !v.is_empty()) {
            if let Some(r) = schema
                .iter()
                .find(|(n, _)| *n == name)
                .and_then(|(_, p)| crate::variables::reference(p))
            {
                out.entry(r.to_string()).or_default().insert(value);
            }
        }
        if let Some(head) = cmd.head() {
            out.entry("head".into()).or_default().insert(head.into());
        }
        if let Some(id) = step.device_id() {
            out.entry("device".into())
                .or_default()
                .insert(id.to_string());
        }
    }
    for map in methods.iter().flat_map(|(_, m)| &m.resource_maps) {
        out.entry("device".into())
            .or_default()
            .insert(map.device_name.clone());
        for elem in map.stacks.iter().flat_map(|s| &s.elements) {
            out.entry("labware-id".into())
                .or_default()
                .insert(elem.labware_id.clone());
            out.entry("labware-name".into())
                .or_default()
                .insert(elem.labware_name.clone());
        }
    }
    out
}

pub fn kind<'a>(
    named: &'a BTreeMap<String, BTreeSet<String>>,
    kinds: &[&str],
) -> BTreeSet<&'a String> {
    kinds
        .iter()
        .flat_map(|k| named.get(*k).into_iter().flatten())
        .collect()
}

fn run_subs(method: &MM4Method) -> Vec<String> {
    method
        .find_steps_by_command("Run Sub")
        .into_iter()
        .filter_map(|s| s.get_parameter("Filename"))
        .map(|f| f.replace('\\', "/").to_lowercase())
        .collect()
}

#[then(
    regex = r#"^the bundle "([^"]+)" holds "([^"]+)" and every method it runs, at their paths under Methods/$"#
)]
fn holds_tree(world: &mut LynxerWorld, bundle: String, start: String) {
    let root = unpack(world, &bundle);
    assert!(root.join("Methods").join(&start).is_file(), "no {start}");
    let have: BTreeSet<String> = tree(&root.join("Methods"))
        .into_iter()
        .map(|(p, _)| p.to_lowercase())
        .collect();
    for (path, method) in methods(&root.join("Methods")) {
        for sub in run_subs(&method) {
            assert!(
                have.contains(&sub),
                "{} runs {sub}, not in the bundle: {have:?}",
                path.display()
            );
        }
    }
}

#[then(
    regex = r#"^every "Run Script" Filename in the bundle "([^"]+)" resolves to a \.cs in the bundle$"#
)]
fn scripts_bundled(world: &mut LynxerWorld, bundle: String) {
    let root = unpack(world, &bundle);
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

#[then(regex = r#"^every method in the bundle "([^"]+)" parses and round-trips unchanged$"#)]
fn bundle_round_trips(world: &mut LynxerWorld, bundle: String) {
    let root = unpack(world, &bundle);
    for (path, method) in methods(&root.join("Methods")) {
        let again = MM4Method::from_str(method.to_xml_string()).unwrap();
        assert_eq!(again, method, "{}", path.display());
    }
}

/// The folder a snapshot step names: a `~/` path, or a workspace by name.
fn folder(world: &LynxerWorld, dir: &str) -> PathBuf {
    match dir.starts_with("~/") {
        true => world.path(dir),
        false => workspace(world, dir),
    }
}

#[given(regex = r#"^a snapshot of "([^"]+)"$"#)]
fn snapshot(world: &mut LynxerWorld, dir: String) {
    let files = tree(&folder(world, &dir));
    assert!(!files.is_empty(), "no files under {dir}");
    world.snapshots.insert(dir, files);
}

#[then(regex = r#"^"([^"]+)" matches its snapshot$"#)]
fn matches_snapshot(world: &mut LynxerWorld, dir: String) {
    let now = tree(&folder(world, &dir));
    assert!(!now.is_empty(), "no files under {dir}");
    assert!(world.snapshots.get(&dir) == Some(&now), "{dir} changed");
}

#[then(regex = r#"^the files "([^"]+)" and "([^"]+)" are byte-identical$"#)]
fn files_identical(world: &mut LynxerWorld, a: String, b: String) {
    let read = |p: &str| std::fs::read(world.path(p)).unwrap_or_else(|e| panic!("{p}: {e}"));
    assert!(read(&a) == read(&b), "{a} and {b} differ");
}

#[then(regex = r#"^no file exists at "([^"]+)"$"#)]
fn no_file(world: &mut LynxerWorld, path: String) {
    assert!(!world.path(&path).exists(), "{path} exists");
}

#[given(
    regex = r#"^the method "([^"]+)" of "([^"]+)" references a labware id the workspace does not define$"#
)]
fn plant_unknown_labware(world: &mut LynxerWorld, method: String, dir: String) {
    let path = world.path(&dir).join("Methods").join(method);
    let mut met = MM4Method::from_file(&path).unwrap();
    let elem = met
        .resource_maps
        .iter_mut()
        .flat_map(|m| m.stacks.iter_mut())
        .flat_map(|s| s.elements.iter_mut())
        .next()
        .expect("a placed labware");
    elem.labware_id = "00000000-0000-0000-0000-00000000beef".to_string();
    std::fs::write(&path, format!("\u{feff}{}", met.to_xml_string())).unwrap();
}
