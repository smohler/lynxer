//! `lynxer import --bundle` over many generated workspaces: export a
//! workspace's top-level method, import it into MK200 taking every default
//! (fleet sweeps import MK100's and MK300's into the same MK200), and check
//! the installed trees bind MK200's nests and labware, read the values they
//! read at home, do the work the export's MIR says, and that importing
//! again adds nothing.
mod checks;
mod flow;

use checks::{check_installed, check_variables};
use lynxer::export::export;
use lynxer::import::bundle::{apply, check, plan};
use lynxer::mock::run::{run, Args};
use lynxer::model::install::Decision;
use std::path::Path;

/// What the plain sweeps generate.
const PLAIN: [&str; 2] = ["runnable", "references"];

fn top_method(dir: &Path) -> String {
    let mut names: Vec<String> = std::fs::read_dir(dir.join("Methods"))
        .unwrap()
        .flatten()
        .map(|e| e.file_name().to_string_lossy().to_string())
        .filter(|n| n.ends_with(".met") && !n.starts_with("Load") && !n.starts_with("Unload"))
        .collect();
    names.sort();
    names.remove(0)
}

/// Every edit the defaults choose: all confirmations, no replacements.
fn defaults(decisions: &[Decision]) -> Vec<lynxer::model::install::Edit> {
    decisions
        .iter()
        .flat_map(|d| match d {
            Decision::Confirm { edits, .. } => edits.clone(),
            Decision::Conflict { .. } | Decision::Remove { .. } => Vec::new(),
        })
        .collect()
}

/// Seeds `seed` generates (`--with` these); import MK100's top-level
/// method into MK200, and for a fleet MK300's too. False when every import
/// blocks.
fn import_seed(seed: u64, fleet: bool, with: &[&str]) -> bool {
    let out = tempfile::tempdir().unwrap();
    let with = with.iter().map(|w| w.to_string()).collect();
    let (methods, zip, cover, seed_name) = (1, false, false, false);
    let instruments = if fleet { 3 } else { 2 };
    let path = out.path().to_path_buf();
    let args = Args {
        seed,
        instruments,
        methods,
        out: path,
        zip,
        with,
        cover,
        seed_name,
        fleet,
    };
    run(&args).unwrap();
    let dest = out.path().join("MK200");
    // A fleet may lack a device; a head exchange refuses what it cannot translate.
    let blocks = fleet || args_exchange(&args.with);
    let sources: &[&str] = if fleet {
        &["MK100", "MK300"]
    } else {
        &["MK100"]
    };
    let landed = sources
        .iter()
        .filter(|s| import_one(seed, blocks, &out.path().join(s), &dest))
        .count();
    if landed > 0 {
        check_installed(seed, &dest);
    }
    landed > 0
}

/// Import `src`'s top-level method into `dest`; false when it blocks (plain
/// siblings only ever block on nests, unless `blocks`).
fn import_one(seed: u64, blocks: bool, src: &Path, dest: &Path) -> bool {
    let (bytes, manifest) = export(src, &top_method(src)).unwrap();
    let tree = manifest.tree;
    let bundle = src.with_extension("zip");
    std::fs::write(&bundle, bytes).unwrap();
    let first = plan(&bundle, dest).unwrap();
    if !first.blocking.is_empty() {
        let nests = first.blocking.iter().all(|b| b.contains("nests"));
        assert!(blocks || nests, "seed {seed}: {:?}", first.blocking);
        return false;
    }
    apply(dest, &defaults(&first.decisions)).unwrap();
    check_variables(src, dest, &tree.methods);
    let (_, _, differences) = check(&bundle, dest, &first).unwrap().unwrap();
    assert!(differences.is_empty(), "seed {seed}: {differences:?}");
    let added = defaults(&plan(&bundle, dest).unwrap().decisions);
    assert!(
        added.is_empty(),
        "seed {seed}: second import adds {added:?}"
    );
    true
}

#[test]
fn sibling_imports_land_and_repeat_as_nothing() {
    let imported = (30..46)
        .filter(|seed| import_seed(*seed, false, &PLAIN))
        .count();
    println!("{imported} of 16 sibling pairs imported, the rest blocked on nests");
    assert!(imported >= 8);
}

#[test]
fn fleet_imports_land_and_repeat_as_nothing() {
    let imported = (30..54)
        .filter(|seed| import_seed(*seed, true, &PLAIN))
        .count();
    println!("{imported} of 24 fleets imported into MK200");
    assert!(imported >= 4);
}

/// A 96SV quadrant stamp folded into one 384SV stamp compares as the same
/// work (#31): the four passes are one op over every well.
#[test]
fn folded_quadrant_stamps_compare_as_the_same_work() {
    let fold = [
        "runnable",
        "template=stamp",
        "plates=384",
        "tools=96SV",
        "sibling-tools=384SV",
    ];
    let imported = (80..88)
        .filter(|seed| import_seed(*seed, false, &fold))
        .count();
    println!("{imported} of 8 quadrant stamps folded into 384SV");
    assert!(imported >= 4);
}

/// Whether `with` gives MK200 other tools, so import exchanges heads.
fn args_exchange(with: &[String]) -> bool {
    with.iter().any(|w| w.starts_with("sibling-tools"))
}
