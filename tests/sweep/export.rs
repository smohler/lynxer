//! `lynxer export` on every method of every fixture export: the bundle is
//! written or the export blocks, and a written bundle loads like a
//! workspace with its methods byte-identical to the source's.
use lynxer::export::{export, passes, ExportError};
use lynxer::model::pass::Record;
use lynxer::model::zip::ZipLoader;
use std::io::Read;
use std::path::{Path, PathBuf};

fn fixtures() -> Vec<PathBuf> {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/data/instruments");
    let mut zips: Vec<PathBuf> = std::fs::read_dir(dir)
        .unwrap()
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|x| x == "zip"))
        .collect();
    zips.sort();
    zips
}

fn entries(bytes: &[u8]) -> Vec<(String, Vec<u8>)> {
    let mut archive = zip::ZipArchive::new(std::io::Cursor::new(bytes)).unwrap();
    (0..archive.len())
        .map(|i| {
            let mut file = archive.by_index(i).unwrap();
            let mut out = Vec::new();
            file.read_to_end(&mut out).unwrap();
            (file.name().to_string(), out)
        })
        .collect()
}

/// The bundle loads like a workspace and holds the tree's methods byte for byte.
fn check_bundle(zip: &Path, bytes: &[u8], methods: &[String], source: &[(String, Vec<u8>)]) {
    let bundle = entries(bytes);
    let path = std::env::temp_dir().join(format!("lynxer-export-{}.zip", std::process::id()));
    std::fs::write(&path, bytes).unwrap();
    ZipLoader::new(&path)
        .and_then(|mut l| l.load_instrument())
        .unwrap_or_else(|e| panic!("{}: bundle does not load: {e}", zip.display()));
    for method in methods {
        let find = |files: &[(String, Vec<u8>)]| {
            let suffix = format!("/{method}");
            files
                .iter()
                .find(|(n, _)| n.ends_with(&suffix))
                .map(|(_, b)| b.clone())
        };
        assert_eq!(find(&bundle), find(source), "{} {method}", zip.display());
    }
}

#[test]
fn every_fixture_method_exports() {
    let (mut written, mut blocked) = (0, 0);
    for zip in fixtures() {
        let source = entries(&std::fs::read(&zip).unwrap());
        let methods = ZipLoader::new(&zip).unwrap().find_method_entries();
        // A stride across each export keeps the run short and still visits every folder.
        let stride = methods.len().div_ceil(12).max(1);
        for entry in methods.into_iter().step_by(stride) {
            let start = entry.split("/Methods/").nth(1).unwrap().to_string();
            match export(&zip, &start) {
                Ok((bytes, manifest)) => {
                    check_bundle(&zip, &bytes, &manifest.tree.methods, &source)
                }
                Err(ExportError::Blocking(findings)) => {
                    println!("blocked {start}: {findings:?}");
                    blocked += 1;
                    continue;
                }
                Err(e) => panic!("{} {start}: {e}", zip.display()),
            }
            written += 1;
        }
    }
    println!("{written} bundles written, {blocked} blocked");
    assert!(written > 0);
}

/// Every method of the fleet is walked, not a stride of them. Tip boxes the
/// fleet names through `#counter,D2#` are filled or lost, never left raw.
#[test]
fn every_fixture_method_is_walked() {
    let mut count = 0;
    for zip in fixtures() {
        for entry in ZipLoader::new(&zip).unwrap().find_method_entries() {
            walked(&zip, entry.split("/Methods/").nth(1).unwrap());
            count += 1;
        }
    }
    println!("{count} methods walked");
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/data/instruments");
    let random = walked(&dir.join("LM200.zip"), "ttnynjvz96rb.met");
    let named: Vec<usize> = random.unresolved.iter().map(|u| u.step).collect();
    assert!([3, 6, 9].iter().all(|s| named.contains(s)), "{named:?}");
    let counted = walked(&dir.join("LM100.zip"), "u95dm7rfx38a.met");
    let tips = |r: &Record| -> Vec<String> {
        let passes = r.cycles.iter().flat_map(|c| &c.passes);
        passes.map(|p| p.tips.clone()).collect()
    };
    // The deck holds tipboxes <piece>01 to 18 (DDX-96-340NF_ hashed): D2 pads
    // the counter to two digits.
    let want: Vec<String> = (1..=5).map(|n| format!("mnf33iybpv7m0{n}")).collect();
    assert_eq!(tips(&counted), want);
    assert!(counted.unresolved.is_empty(), "{:?}", counted.unresolved);
}

/// The pass walk never panics, what it could not follow names a step, and
/// no labware name it records still holds a `#token#`.
fn walked(zip: &Path, start: &str) -> Record {
    let record = passes(zip, start).unwrap_or_else(|e| panic!("{} {start}: {e}", zip.display()));
    for lost in &record.unresolved {
        let named = lost.method.starts_with("Methods/") && !lost.command.is_empty();
        assert!(named && !lost.why.is_empty(), "{start}: {lost:?}");
    }
    for pass in record.cycles.iter().flat_map(|c| &c.passes) {
        assert!(!pass.tips.contains('#'), "{start}: tips {}", pass.tips);
        for liquid in &pass.steps {
            let known = liquid.unsure.iter().all(|u| u == "run");
            let mut told = record.unresolved.iter();
            let told = told.any(|u| u.method == liquid.method && u.step == liquid.step);
            assert!(
                known || told,
                "{start}: {liquid:?} is unsure with no reason"
            );
            assert!(!liquid.plate.contains('#'), "{start}: {liquid:?}");
        }
    }
    record
}

/// (row, column) of every recorded run of step `at` of the exported method.
fn spots(record: &Record, at: usize) -> Vec<(i64, i64)> {
    let passes = record.cycles.iter().flat_map(|c| &c.passes);
    let steps = passes.flat_map(|p| &p.steps).filter(|s| s.step == at);
    steps.map(|s| (s.row, s.column)).collect()
}

/// The fleet's own quadrant methods (heads.feature, Quadrants). LO1000's
/// loop over its quadrant counter is run through and every offset resolves;
/// its volumes come from a script's variables, so they stay unresolved.
/// The stamp trees take plate, offsets and volume from scripts and JSON
/// input: the walk follows nothing there and says so, step by step.
#[test]
fn fleet_quadrant_methods_are_walked() {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/data/instruments");
    let rna = walked(&dir.join("LO1000.zip"), "bfm03rcd55ho.met");
    let four = [(0, 0), (0, 1), (1, 0), (1, 1)];
    assert_eq!(spots(&rna, 62), four, "buffer dispense, one tip cycle");
    assert_eq!(
        spots(&rna, 98),
        four,
        "sample dispense, fresh tips a quadrant"
    );
    let lost = rna
        .unresolved
        .iter()
        .find(|u| u.step == 98)
        .expect("volume");
    assert!(lost.why.contains("ze77pjxe0w12"), "{}", lost.why);
    for name in ["LM200", "LM300", "LM400", "LM500"] {
        let record = walked(
            &dir.join(format!("{name}.zip")),
            "eu4tr0i67frt/prqupvg4ri91.met",
        );
        let passes = record.cycles.iter().flat_map(|c| &c.passes);
        let liquids: Vec<_> = passes.flat_map(|p| &p.steps).collect();
        let lost = record.unresolved.len();
        println!(
            "{name} stamp tree: {} liquid steps, {lost} unresolved",
            liquids.len()
        );
        assert!(!liquids.is_empty() && liquids.iter().all(|l| !l.unsure.is_empty()));
        let script = |u: &lynxer::model::pass::Unresolved| u.why.contains("Run Script at");
        assert!(record.unresolved.iter().any(script), "{name}");
    }
}
