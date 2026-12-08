//! A method moves between VVP96 and 96SV only when it is a simple stamp
//! (tests/features/import/heads.feature): what makes it stop being one.
mod cycles;
mod flow;
mod folds;
mod quadrants;
mod room;
mod strays;
mod tips;
mod unfolded;

use lynxer::export::export;
use lynxer::import::bundle::plan;
use lynxer::mock::run::{run, Args};
use lynxer::model::install::Install;
use lynxer::model::method::{MM4Method, Step};
use std::path::{Path, PathBuf};
use tempfile::TempDir;

/// A stamp on MK100 (`from`) and a sibling MK200 carrying `to`.
fn pair(from: &str, to: &str) -> (TempDir, PathBuf) {
    seeded(60, from, to)
}

fn seeded(seed: u64, from: &str, to: &str) -> (TempDir, PathBuf) {
    stamped(seed, "", from, to)
}

/// As `seeded`, with more `--with` flags (each ending in a comma).
fn stamped(seed: u64, more: &str, from: &str, to: &str) -> (TempDir, PathBuf) {
    let out = tempfile::tempdir().unwrap();
    let with = format!("runnable,template=stamp,{more}tools={from},sibling-tools={to}");
    let args = Args {
        seed,
        instruments: 2,
        methods: 1,
        out: out.path().to_path_buf(),
        zip: false,
        with: vec![with],
        cover: false,
        seed_name: false,
        fleet: false,
    };
    run(&args).unwrap();
    let method = out
        .path()
        .join(format!("MK100/Methods/Stamp {from} 01.met"));
    (out, method)
}

fn edit(path: &Path, change: impl FnOnce(&mut Vec<Step>)) {
    let mut method = MM4Method::from_file(path).unwrap();
    change(method.steps_mut());
    std::fs::write(path, format!("\u{feff}{}", method.to_xml_string())).unwrap();
}

fn set(step: &mut Step, key: &str, value: &str) {
    let items = &mut step.properties.parameters.as_mut().unwrap().items.items;
    let item = items.iter_mut().find(|i| i.simple[0].value == key);
    item.unwrap_or_else(|| panic!("no {key}")).simple[1].value = value.to_string();
}

fn index(steps: &[Step], name: &str) -> usize {
    let found = steps
        .iter()
        .position(|s| s.command_name().as_deref() == Some(name));
    found.unwrap_or_else(|| panic!("no {name} step"))
}

/// The import of MK100's stamp into MK200, planned.
fn planned(out: &TempDir, method: &Path) -> Install {
    let name = method.file_name().unwrap().to_string_lossy();
    let (bytes, _) = export(&out.path().join("MK100"), &name).unwrap();
    let bundle = out.path().join("bundle.bdl");
    std::fs::write(&bundle, bytes).unwrap();
    plan(&bundle, &out.path().join("MK200")).unwrap()
}

/// What blocks importing MK100's stamp into MK200.
fn blocking(out: &TempDir, method: &Path) -> Vec<String> {
    planned(out, method).blocking
}

#[test]
fn a_plain_stamp_translates_both_ways() {
    for (from, to) in [("VVP96", "96SV"), ("96SV", "VVP96")] {
        let (out, method) = pair(from, to);
        assert_eq!(blocking(&out, &method), Vec::<String>::new(), "{from}");
    }
}

/// (row, column) offset of every Aspirate, Dispense and Mix, as written.
fn offsets(method: &MM4Method) -> Vec<(String, String)> {
    let liquid = |s: &&Step| {
        let name = s.command_name().unwrap_or_default();
        ["Aspirate(", "Dispense(", "Mix("]
            .iter()
            .any(|verb| name.starts_with(verb))
    };
    let held = |s: &Step, key: &str| {
        let items = s.properties.parameters.iter().flat_map(|p| &p.items.items);
        let found = items.filter(|i| i.simple[0].value == key);
        found.map(|i| i.simple[1].value.clone()).collect::<String>()
    };
    let steps = method.steps().iter().filter(liquid);
    steps
        .map(|s| (held(s, "rowOffset"), held(s, "columnOffset")))
        .collect()
}

/// Four quadrant passes written one after the other move step for step:
/// each liquid step keeps the quadrant it lands on.
#[test]
fn quadrant_passes_keep_their_literal_offsets() {
    for (from, to) in [("VVP96", "96SV"), ("96SV", "VVP96")] {
        let (out, method) = stamped(61, "plates=384,", from, to);
        let before = offsets(&MM4Method::from_file(&method).unwrap());
        let quadrants: std::collections::BTreeSet<_> = before.iter().cloned().collect();
        assert_eq!(quadrants.len(), 4, "{from}: {before:?}");
        let install = planned(&out, &method);
        assert_eq!(install.blocking, Vec::<String>::new(), "{from}");
        let name = method.file_name().unwrap().to_string_lossy();
        assert_eq!(
            offsets(&tips::wrote(&install, &name)),
            before,
            "{from} to {to}"
        );
        let lost = install.notes.iter().find(|n| n.contains("Offset"));
        assert_eq!(lost, None, "{from} to {to}");
    }
}

#[test]
fn channels_that_differ_do_not_fit_96sv() {
    let (out, method) = pair("VVP96", "96SV");
    edit(&method, |steps| {
        let at = index(steps, "Aspirate(VVP96)");
        set(&mut steps[at], "H12.volume", "1");
    });
    let found = blocking(&out, &method);
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(found[0].contains("channel H12 differs"), "{found:?}");
    assert!(found[0].contains("Stamp VVP96 01.met step"), "{found:?}");
}

#[test]
fn a_volume_read_from_a_variable_has_no_vvp96_aspirate_slot() {
    let (out, method) = pair("96SV", "VVP96");
    edit(&method, |steps| {
        let at = index(steps, "Aspirate(96SV)");
        set(&mut steps[at], "A01.volumeVariable", "run.volume");
    });
    let found = blocking(&out, &method);
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(found[0].contains("the variable 'run.volume'"), "{found:?}");
}

#[test]
fn tips_held_across_a_run_sub_do_not_move_to_96sv() {
    let (out, method) = pair("VVP96", "96SV");
    edit(&method, |steps| {
        let sub = steps.remove(index(steps, "Run Sub"));
        let at = index(steps, "Aspirate(VVP96)");
        steps.insert(at, sub);
    });
    let found = blocking(&out, &method);
    assert!(
        found
            .iter()
            .any(|f| f.contains("Run Sub while holding tips")),
        "{found:?}"
    );
}

/// Does any step of the method give its channels different volumes?
fn varied(path: &Path) -> bool {
    let method = MM4Method::from_file(path).unwrap();
    method.steps().iter().any(|step| {
        let items = step.properties.parameters.iter();
        let volumes: std::collections::BTreeSet<&str> = items
            .flat_map(|p| &p.items.items)
            .filter(|i| i.simple[0].value.ends_with(".volume"))
            .map(|i| i.simple[1].value.as_str())
            .collect();
        volumes.len() > 1
    })
}

#[test]
fn random_methods_block_only_for_channels_that_differ() {
    let out = tempfile::tempdir().unwrap();
    let with = "runnable,branches,varied-channels,locations=60,tools=VVP96,sibling-tools=96SV";
    let args = Args {
        seed: 63,
        instruments: 2,
        methods: 6,
        out: out.path().to_path_buf(),
        zip: false,
        with: vec![with.to_string()],
        cover: false,
        seed_name: false,
        fleet: false,
    };
    run(&args).unwrap();
    let methods = out.path().join("MK100/Methods");
    let (mut blocked, mut moved) = (0, 0);
    for entry in std::fs::read_dir(&methods).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_none_or(|e| e != "met") {
            continue;
        }
        let found = blocking(&out, &path);
        for finding in &found {
            assert!(finding.contains("differs from the others"), "{finding}");
            let label = finding.split(" step ").next().unwrap();
            assert!(varied(&methods.join(label)), "{finding}");
        }
        assert!(!varied(&path) || !found.is_empty(), "{path:?} moved");
        match found.is_empty() {
            true => moved += 1,
            false => blocked += 1,
        }
    }
    assert!(blocked > 0 && moved > 0, "{blocked} blocked, {moved} moved");
}
