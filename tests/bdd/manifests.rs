//! Steps about a bundle's `manifest.toml` (tests/features/import/export.feature).
//! The oracle reads the file as plain TOML, never through `lynxer::export`.
use crate::bundles::unpack;
use crate::{tree, LynxerWorld};
use cucumber::{given, then, when};
use std::collections::BTreeSet;
use std::io::{Read, Write};

fn manifest(world: &LynxerWorld, bundle: &str) -> toml::Value {
    let path = unpack(world, bundle).join("manifest.toml");
    let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    text.parse().expect("manifest.toml is TOML")
}

fn listed(manifest: &toml::Value) -> BTreeSet<String> {
    let methods = manifest["tree"]["methods"]
        .as_array()
        .expect("tree.methods");
    methods
        .iter()
        .map(|m| m.as_str().unwrap().to_string())
        .collect()
}

#[then(
    regex = r#"^the manifest of "([^"]+)" names the source "([^"]+)" and the method "([^"]+)"$"#
)]
fn names(world: &mut LynxerWorld, bundle: String, source: String, method: String) {
    let manifest = manifest(world, &bundle);
    assert_eq!(manifest["source"].as_str(), Some(source.as_str()));
    assert_eq!(manifest["method"].as_str(), Some(method.as_str()));
    assert!(manifest["lynxer"].as_str().is_some_and(|v| !v.is_empty()));
}

#[then(regex = r#"^the manifest of "([^"]+)" lists exactly the methods in the bundle$"#)]
fn lists_methods(world: &mut LynxerWorld, bundle: String) {
    let root = unpack(world, &bundle);
    let held: BTreeSet<String> = tree(&root.join("Methods"))
        .into_iter()
        .filter(|(name, _)| name.ends_with(".met"))
        .map(|(name, _)| format!("Methods/{name}"))
        .collect();
    assert_eq!(listed(&manifest(world, &bundle)), held);
}

#[given(regex = r#"^a method is removed from the bundle "([^"]+)"$"#)]
#[when(regex = r#"^a method is removed from the bundle "([^"]+)"$"#)]
fn remove_method(world: &mut LynxerWorld, bundle: String) {
    let manifest = manifest(world, &bundle);
    let root = manifest["method"].as_str().unwrap().to_string();
    let drop = listed(&manifest).into_iter().rfind(|m| *m != root);
    let drop = drop.expect("a method besides the exported one");
    let path = world.path(&bundle);
    let mut archive = zip::ZipArchive::new(std::fs::File::open(&path).unwrap()).unwrap();
    let mut writer = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    for i in 0..archive.len() {
        let mut file = archive.by_index(i).unwrap();
        if file.is_dir() || file.name().ends_with(&drop) {
            continue;
        }
        let mut bytes = Vec::new();
        file.read_to_end(&mut bytes).unwrap();
        let options = zip::write::SimpleFileOptions::default();
        writer.start_file(file.name(), options).unwrap();
        writer.write_all(&bytes).unwrap();
    }
    std::fs::write(&path, writer.finish().unwrap().into_inner()).unwrap();
}

#[then(regex = r#"^stdout does not contain "([^"]*)"$"#)]
fn stdout_lacks(world: &mut LynxerWorld, text: String) {
    let stdout = String::from_utf8_lossy(&world.output().stdout);
    assert!(!stdout.contains(&text), "stdout has {text:?}:\n{stdout}");
}

#[then(
    regex = r#"^the manifest of "([^"]+)" holds the SHA-256 of every other file in the bundle$"#
)]
fn pins_files(world: &mut LynxerWorld, bundle: String) {
    use sha2::{Digest, Sha256};
    let root = unpack(world, &bundle);
    let manifest = manifest(world, &bundle);
    let pinned = manifest["files"].as_table().expect("files");
    let top = root.parent().unwrap();
    let mut held = tree(&root);
    held.retain(|(name, _)| name != "manifest.toml");
    let system = tree(&top.join("ProgramData")).into_iter();
    held.extend(system.map(|(name, bytes)| (format!("ProgramData/{name}"), bytes)));
    assert_eq!(pinned.len(), held.len(), "{pinned:?}");
    for (name, bytes) in held {
        let hex: String = Sha256::digest(&bytes)
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect();
        assert_eq!(
            pinned.get(&name).and_then(|v| v.as_str()),
            Some(hex.as_str()),
            "{name}"
        );
    }
}

/// The passes of the one tip cycle the exported method itself runs (in
/// its own steps or its pass method under `Quadrants/`); the methods it
/// reaches through other Run Subs have cycles of their own.
fn own_passes(manifest: &toml::Value) -> Vec<toml::Value> {
    let top = manifest["method"].as_str().expect("method");
    let stem = top.trim_start_matches("Methods/").trim_end_matches(".met");
    let pass = format!("Methods/Quadrants/{stem} Pass.met");
    let cycles = manifest["passes"]["cycles"].as_array().expect("cycles");
    let own = |cycle: &&toml::Value| {
        let load = cycle["passes"][0]["load"]["method"].as_str();
        load == Some(top) || load == Some(pass.as_str())
    };
    let own: Vec<&toml::Value> = cycles.iter().filter(own).collect();
    assert_eq!(own.len(), 1, "one tip cycle of {top}: {cycles:#?}");
    own[0]["passes"].as_array().expect("passes").clone()
}

#[then(regex = r#"^the manifest of "([^"]+)" lists four passes of one tip cycle$"#)]
fn four_passes(world: &mut LynxerWorld, bundle: String) {
    let manifest = manifest(world, &bundle);
    assert_eq!(manifest["format"].as_integer(), Some(2));
    assert_eq!(own_passes(&manifest).len(), 4);
    let lost = manifest["passes"]
        .get("unresolved")
        .and_then(|u| u.as_array());
    assert!(lost.is_none_or(|u| u.is_empty()), "unresolved: {lost:?}");
    world.bundle = Some(bundle);
}

/// Checked against the test's own run of the bundle's method (`passes.rs`).
#[then(
    regex = r"^the passes name row and column offsets 0 0, 0 1, 1 0 and 1 1 on every 384-well plate, with the volume each liquid step moves$"
)]
fn passes_named(world: &mut LynxerWorld) {
    let bundle = world.bundle.clone().expect("a manifest step before");
    let manifest = manifest(world, &bundle);
    let root = unpack(world, &bundle);
    let top = root.join(manifest["method"].as_str().unwrap());
    let method = lynxer::model::method::MM4Method::from_file(&top).expect("the method");
    let ran = crate::passes::cycles(&root.join("Methods"), &method);
    let passes = own_passes(&manifest);
    assert_eq!(ran.len(), passes.len());
    let mut wide = 0;
    for ((pass, cycle), quadrant) in passes
        .iter()
        .zip(&ran)
        .zip([(0, 0), (0, 1), (1, 0), (1, 1)])
    {
        assert_eq!(pass["tips"].as_str(), Some(cycle.tipbox.as_str()));
        let steps = pass["steps"].as_array().expect("steps");
        assert_eq!(steps.len(), cycle.moves.len(), "{pass:#?}");
        for (step, ran) in steps.iter().zip(&cycle.moves) {
            let int = |key: &str| step[key].as_integer().unwrap();
            let on_384 = int("rows") * int("cols") == 384;
            wide += usize::from(on_384);
            let want = if on_384 { quadrant } else { (0, 0) };
            assert_eq!((int("row"), int("column")), want, "{step:#?}");
            assert_eq!((int("row"), int("column")), (ran.row, ran.column));
            assert_eq!(step["plate"].as_str(), Some(ran.plate.as_str()));
            assert!(step["command"].as_str().unwrap().starts_with(&ran.verb));
            let volumes = step["volumes"].as_array().unwrap().iter();
            let volumes: Vec<f64> = volumes.map(|v| v.as_float().unwrap()).collect();
            let moved = ran.volumes.iter().map(|v| v.parse::<f64>().unwrap());
            assert_eq!(volumes, moved.collect::<Vec<_>>(), "{step:#?}");
            assert!(step.get("unsure").is_none(), "{step:#?}");
        }
    }
    assert!(wide >= 4, "no step on a 384-well plate");
}
