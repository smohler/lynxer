//! Steps that push generated output through the real loaders.
use crate::LynxerWorld;
use cucumber::then;
use lynxer::model::configuration::worktable::Worktable;
use lynxer::model::traits::MM4File;
use lynxer::model::user::plate::Plates;
use lynxer::model::user::tips::{TipCollection, TipboxCollection};
use lynxer::model::workspace::MM4Workspace;
use lynxer::model::zip::{InstrumentData, ZipLoader};
use std::path::{Path, PathBuf};

fn load(path: &Path) -> InstrumentData {
    ZipLoader::new(path)
        .and_then(|mut l| l.load_instrument())
        .unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

fn entries(path: &Path) -> Vec<String> {
    let archive = zip::ZipArchive::new(std::fs::File::open(path).expect("open zip")).expect("zip");
    archive.file_names().map(String::from).collect()
}

fn root_folder(path: &Path) -> String {
    entries(path)
        .iter()
        .filter(|n| !n.starts_with("ProgramData/"))
        .map(|n| n.split('/').next().unwrap().to_string())
        .next()
        .expect("root folder")
}

fn archives(dir: &Path) -> Vec<PathBuf> {
    let mut out: Vec<PathBuf> = std::fs::read_dir(dir)
        .expect("read dir")
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|x| x == "zip"))
        .collect();
    out.sort();
    assert!(!out.is_empty(), "no archives under {}", dir.display());
    out
}

/// Parse every loader-relevant config in a live folder.
fn folder_loads(dir: &Path) {
    MM4Workspace::from_file(dir.join("Workspace.config")).expect("Workspace.config");
    Plates::from_file(dir.join("User.Labware.config")).expect("User.Labware.config");
    TipCollection::from_file(dir.join("User.TipType.config")).expect("User.TipType.config");
    TipboxCollection::from_file(dir.join("User.TipboxType.config"))
        .expect("User.TipboxType.config");
    let worktables: Vec<Worktable> = std::fs::read_dir(dir.join("Configuration"))
        .expect("Configuration/")
        .flatten()
        .filter(|e| {
            e.file_name()
                .to_string_lossy()
                .ends_with(".Worktable.config")
        })
        .map(|e| Worktable::from_file(e.path()).expect("worktable"))
        .collect();
    assert!(!worktables.is_empty(), "no worktables in {}", dir.display());
}

#[then(regex = r#"^the archive "([^"]+)" loads as an instrument with (\d+) worktables?$"#)]
fn archive_worktables(world: &mut LynxerWorld, path: String, count: usize) {
    assert_eq!(load(&world.path(&path)).worktables.len(), count);
}

#[then(regex = r#"^the archive "([^"]+)" loads as an instrument named "([^"]+)"$"#)]
fn archive_named(world: &mut LynxerWorld, path: String, name: String) {
    assert_eq!(load(&world.path(&path)).name(), name);
}

#[then(
    regex = r#"^the archive "([^"]+)" loads as an instrument whose tipboxes come from system definitions$"#
)]
fn archive_system_tipboxes(world: &mut LynxerWorld, path: String) {
    let inst = load(&world.path(&path));
    assert!(inst
        .system_tipboxes
        .tipboxes
        .as_ref()
        .is_some_and(|t| !t.is_empty()));
}

#[then(regex = r#"^the archive "([^"]+)" has root folder "([^"]+)"$"#)]
fn archive_root(world: &mut LynxerWorld, path: String, root: String) {
    assert_eq!(root_folder(&world.path(&path)), root);
}

#[then(regex = r#"^the archive "([^"]+)" contains "([^"]+)"$"#)]
fn archive_contains(world: &mut LynxerWorld, path: String, entry: String) {
    let names = entries(&world.path(&path));
    assert!(
        names
            .iter()
            .any(|n| n == &entry || n.ends_with(&format!("/{entry}"))),
        "{entry} not in {names:?}"
    );
}

#[then(regex = r#"^the archive "([^"]+)" contains a nested zip under "([^"]+)"$"#)]
fn archive_nested_zip(world: &mut LynxerWorld, path: String, dir: String) {
    let names = entries(&world.path(&path));
    assert!(
        names
            .iter()
            .any(|n| n.contains(&format!("/{dir}")) && n.ends_with(".zip")),
        "{names:?}"
    );
}

#[then(regex = r#"^the archive "([^"]+)" contains "([^"]+)" and "([^"]+)" and "([^"]+)"$"#)]
fn archive_contains_dirs(world: &mut LynxerWorld, path: String, a: String, b: String, c: String) {
    let names = entries(&world.path(&path));
    for dir in [a, b, c] {
        assert!(
            names.iter().any(|n| n.contains(&format!("/{dir}"))),
            "{dir} not in {names:?}"
        );
    }
}

#[then(regex = r#"^the workspace "([^"]+)" lists devices "([^"]+)"$"#)]
fn workspace_devices(world: &mut LynxerWorld, dir: String, devices: String) {
    let ws = MM4Workspace::from_file(world.path(&dir).join("Workspace.config"))
        .expect("Workspace.config");
    let names: Vec<&str> = ws.devices.device.iter().map(|d| d.name.as_str()).collect();
    assert_eq!(names.join(", "), devices);
}

#[then(regex = r#"^the folder "([^"]+)" still loads through the real loaders$"#)]
fn folder_still_loads(world: &mut LynxerWorld, dir: String) {
    folder_loads(&world.path(&dir));
}

#[then("the archive or folder still loads through the real loaders")]
fn output_still_loads(world: &mut LynxerWorld) {
    let out = world.path("~/out");
    if out.join("MK100").is_dir() {
        folder_loads(&out.join("MK100"));
    } else {
        load(&archives(&out)[0]);
    }
}

#[then(regex = r#"^every archive under "([^"]+)" loads through the real zip loader$"#)]
fn every_archive_loads(world: &mut LynxerWorld, dir: String) {
    for zip in archives(&world.path(&dir)) {
        load(&zip);
    }
}

#[then(regex = r#"^at least one archive under "([^"]+)" loads with (\d+) worktables$"#)]
fn some_archive_worktables(world: &mut LynxerWorld, dir: String, count: usize) {
    assert!(archives(&world.path(&dir))
        .iter()
        .any(|z| load(z).worktables.len() == count));
}

#[then(regex = r#"^at least one archive under "([^"]+)" lists device "([^"]+)"$"#)]
fn some_archive_device(world: &mut LynxerWorld, dir: String, device: String) {
    assert!(archives(&world.path(&dir)).iter().any(|z| load(z)
        .workspace
        .devices
        .device
        .iter()
        .any(|d| d.name == device)));
}

#[then(regex = r#"^at least one archive under "([^"]+)" has a root folder unequal to its stem$"#)]
fn some_archive_root_differs(world: &mut LynxerWorld, dir: String) {
    assert!(archives(&world.path(&dir))
        .iter()
        .any(|z| root_folder(z) != z.file_stem().unwrap().to_string_lossy()));
}
