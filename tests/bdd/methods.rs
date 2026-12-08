//! Steps about generated methods: identities, schemas, bindings, variables.
use crate::{tree, LynxerWorld};
use cucumber::then;
use lynxer::mock::catalog::command;
use lynxer::model::method::{MM4Method, Step};
use lynxer::model::traits::MM4File;
use lynxer::model::user::motion::{
    AxisSpeedCollection, GripperSpeedCollection, MotionProfileCollection,
};
use lynxer::model::user::pipette::PipetteSchemeCollection;
use lynxer::model::user::plate::Plates;
use lynxer::model::user::pressure::VVPPressureCollection;
use lynxer::model::user::tips::TipboxCollection;
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

/// Every `.met` below `dir`, top-level first, with its path.
pub fn methods(dir: &Path) -> Vec<(PathBuf, MM4Method)> {
    let mut out: Vec<(PathBuf, MM4Method)> = tree(dir)
        .into_iter()
        .filter(|(name, _)| name.ends_with(".met"))
        .map(|(name, bytes)| {
            let text = String::from_utf8(bytes).expect("utf-8 method");
            (
                dir.join(&name),
                MM4Method::from_str(&text).unwrap_or_else(|e| panic!("{name}: {e}")),
            )
        })
        .collect();
    out.sort_by_key(|(p, _)| (p.components().count(), p.clone()));
    assert!(!out.is_empty(), "no methods under {}", dir.display());
    out
}

pub fn remember(world: &mut LynxerWorld, dir: &str) -> Vec<(PathBuf, MM4Method)> {
    let dir = world.path(dir);
    world.methods_dir = Some(dir.clone());
    methods(&dir)
}

pub fn remembered(world: &LynxerWorld) -> Vec<(PathBuf, MM4Method)> {
    methods(
        world
            .methods_dir
            .as_ref()
            .expect("a 'methods under' step first"),
    )
}

/// (name, value) of every parameter of a step.
pub fn params(step: &Step) -> Vec<(String, String)> {
    step.properties
        .parameters
        .iter()
        .flat_map(|d| &d.items.items)
        .filter_map(|item| {
            Some((
                item.simple.first()?.value.clone(),
                item.simple.get(1)?.value.clone(),
            ))
        })
        .collect()
}

/// Values of parameters whose catalog reference is `kind`, across steps.
pub fn referenced(steps: &[Step], kind: &str) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    for step in steps {
        let Some(cmd) = step.command_name().and_then(|n| command(&n)) else {
            continue;
        };
        let refs: Vec<(String, Option<&str>)> = cmd
            .expanded_params()
            .into_iter()
            .map(|(n, p)| (n, p.reference))
            .collect();
        for (name, value) in params(step) {
            if refs.iter().any(|(n, r)| *n == name && *r == Some(kind)) && !value.is_empty() {
                out.insert(value);
            }
        }
    }
    out
}

/// Labware ids an instrument folder defines: user plates, user tipboxes,
/// and the vendor tipboxes beside it under `ProgramData/Labware`.
pub fn labware_ids(instrument: &Path) -> BTreeSet<String> {
    let mut ids: BTreeSet<String> = Plates::from_file(instrument.join("User.Labware.config"))
        .expect("User.Labware.config")
        .plates
        .into_iter()
        .flatten()
        .map(|p| p.id)
        .collect();
    let mut boxes: Vec<PathBuf> = vec![instrument.join("User.TipboxType.config")];
    if let Ok(dir) = std::fs::read_dir(instrument.parent().unwrap().join("ProgramData/Labware")) {
        boxes.extend(dir.flatten().map(|e| e.path()).filter(|p| {
            let n = p.file_name().unwrap().to_string_lossy();
            n.ends_with(".TipboxType.config") && !n.contains("old")
        }));
    }
    for path in boxes {
        let c = TipboxCollection::from_file(&path)
            .unwrap_or_else(|e| panic!("{}: {e}", path.display()));
        ids.extend(c.tipboxes.into_iter().flatten().map(|b| b.id));
    }
    ids
}

#[then(regex = r#"^the archive "([^"]+)" contains (\d+) methods? under "Methods/"$"#)]
fn archive_methods(world: &mut LynxerWorld, path: String, count: usize) {
    let archive =
        zip::ZipArchive::new(std::fs::File::open(world.path(&path)).expect("zip")).expect("zip");
    let n = archive
        .file_names()
        .filter(|n| n.ends_with(".met") && n.matches('/').count() == 2 && n.contains("/Methods/"))
        .count();
    assert_eq!(n, count);
}

#[then(regex = r#"^every method under "([^"]+)" parses and round-trips unchanged$"#)]
fn methods_roundtrip(world: &mut LynxerWorld, dir: String) {
    for (path, method) in remember(world, &dir) {
        let again = MM4Method::from_str(method.to_xml_string()).expect("re-parse");
        assert!(
            again == method,
            "{}: round trip changed the method",
            path.display()
        );
    }
}

#[then("the method round-trips unchanged")]
fn method_roundtrips(world: &mut LynxerWorld) {
    for (path, method) in remembered(world) {
        assert!(
            MM4Method::from_str(method.to_xml_string()).expect("re-parse") == method,
            "{}",
            path.display()
        );
    }
}

#[then(
    regex = r#"^every labware id in the methods under "([^"]+)" is defined in the labware definitions of "([^"]+)"$"#
)]
fn labware_defined(world: &mut LynxerWorld, dir: String, instrument: String) {
    let ids = labware_ids(&world.path(&instrument));
    for (path, method) in remember(world, &dir) {
        for map in &method.resource_maps {
            for id in map.labware_ids() {
                assert!(
                    ids.contains(id),
                    "{}: labware id {id} undefined",
                    path.display()
                );
            }
        }
        for id in referenced(method.steps(), "labware-id") {
            assert!(
                ids.contains(&id),
                "{}: labware id {id} undefined",
                path.display()
            );
        }
    }
}

#[then(
    regex = r#"^every (pipette scheme|pressure profile|motion profile|axis speed|gripper speed) named in those methods is defined in "([^"]+)"$"#
)]
fn profiles_defined(world: &mut LynxerWorld, kind: String, file: String) {
    let text = std::fs::read_to_string(world.path(&file)).expect("profile config");
    let (reference, defined): (&str, BTreeSet<String>) = match kind.as_str() {
        "pipette scheme" => (
            "scheme",
            PipetteSchemeCollection::from_str(&text)
                .unwrap()
                .schemes
                .into_iter()
                .map(|s| s.name)
                .collect(),
        ),
        "pressure profile" => (
            "pressure",
            VVPPressureCollection::from_str(&text)
                .unwrap()
                .pressures
                .into_iter()
                .map(|s| s.name)
                .collect(),
        ),
        "motion profile" => (
            "motion",
            MotionProfileCollection::from_str(&text)
                .unwrap()
                .profiles
                .into_iter()
                .map(|s| s.name)
                .collect(),
        ),
        "axis speed" => (
            "axis-speed",
            AxisSpeedCollection::from_str(&text)
                .unwrap()
                .speeds
                .into_iter()
                .map(|s| s.name)
                .collect(),
        ),
        _ => (
            "gripper-speed",
            GripperSpeedCollection::from_str(&text)
                .unwrap()
                .speeds
                .into_iter()
                .map(|s| s.name)
                .collect(),
        ),
    };
    for (path, method) in remembered(world) {
        for name in referenced(method.steps(), reference) {
            assert!(
                defined.contains(&name),
                "{}: {kind} {name:?} undefined",
                path.display()
            );
        }
    }
}
