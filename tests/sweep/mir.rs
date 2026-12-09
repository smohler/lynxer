//! MIR over generated and real workspaces (tests/features/import/mir.feature):
//! the mock, the known-good baseline, checks clean under every option set
//! it is run with in MM4; the real fleet's findings are pinned, so any
//! change to what the check finds shows here as a diff.
use lynxer::export::mir;
use lynxer::mock::run::{run, Args};
use lynxer::model::zip::ZipLoader;
use std::collections::BTreeSet;
use std::path::Path;

/// Mock option sets: what `just mm4` passes, the tour, quadrant stamps,
/// varied channels, the plain transfer and wild methods.
const WITH: [&str; 9] = [
    "runnable,anything,references,branches",
    "runnable,tour,anything,references,branches",
    "runnable,template=stamp,plates=384",
    "runnable,template=stamp,plates=384,quadrants=looped",
    "runnable,template=stamp,plates=reservoir-to-384",
    "runnable,varied-channels,tools=VVP96",
    "runnable,template=transfer",
    "runnable,wild,anything,references,branches",
    "runnable,wild,varied-channels,tools=VVP96",
];

/// Every finding the check makes of a top-level fleet method, as
/// (export, method, kind, step).
const FLEET: [(&str, &str, &str, usize); 15] = [
    ("LM200", "Methods/utelandmsxom.met", "WellOverflow", 3),
    ("LM400", "Methods/h2ytb6t21eqf.met", "NoTips", 48),
    ("LM400", "Methods/h2ytb6t21eqf.met", "NoTipsToEject", 49),
    ("LM400", "Methods/h2ytb6t21eqf.met", "WellOverflow", 4),
    ("LM400", "Methods/h2ytb6t21eqf.met", "WellOverflow", 6),
    ("LM400", "Methods/h2ytb6t21eqf.met", "WellOverflow", 12),
    ("LM400", "Methods/h2ytb6t21eqf.met", "WellOverflow", 14),
    ("LM400", "Methods/h2ytb6t21eqf.met", "WellOverflow", 23),
    ("LM400", "Methods/h2ytb6t21eqf.met", "WellOverflow", 27),
    ("LM500", "Methods/h2ytb6t21eqf.met", "WellOverflow", 4),
    ("LM500", "Methods/h2ytb6t21eqf.met", "WellOverflow", 6),
    ("LM500", "Methods/h2ytb6t21eqf.met", "WellOverflow", 15),
    ("LM500", "Methods/h2ytb6t21eqf.met", "WellOverflow", 17),
    ("LM500", "Methods/h2ytb6t21eqf.met", "WellOverflow", 25),
    ("LM500", "Methods/h2ytb6t21eqf.met", "WellOverflow", 29),
];

fn findings(workspace: &Path, method: &str) -> Vec<lynx_mir::Finding> {
    let program = mir(workspace, method).unwrap_or_else(|e| panic!("{method}: {e}"));
    lynx_mir::check(&program)
}

#[test]
fn mock_methods_check_clean() {
    let mut found = Vec::new();
    for (k, with) in WITH.iter().enumerate() {
        for seed in (1..=15u64).map(|s| s * 7 + k as u64) {
            let out = tempfile::tempdir().unwrap();
            let args = Args {
                seed,
                instruments: 1,
                methods: 3,
                out: out.path().to_path_buf(),
                zip: false,
                with: vec![with.to_string()],
                cover: false,
                seed_name: false,
                fleet: false,
            };
            run(&args).unwrap();
            let ws = out.path().join("MK100");
            for entry in std::fs::read_dir(ws.join("Methods")).unwrap().flatten() {
                let name = entry.file_name().to_string_lossy().to_string();
                if !name.ends_with(".met") {
                    continue;
                }
                for f in findings(&ws, &name) {
                    found.push(format!("{with} seed {seed} {name}: {}", f.message));
                }
            }
        }
    }
    assert!(found.is_empty(), "{}", found.join("\n"));
}

#[test]
fn fleet_findings_are_pinned() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/instruments");
    let mut found = BTreeSet::new();
    for zip in std::fs::read_dir(&root)
        .unwrap()
        .flatten()
        .map(|e| e.path())
    {
        let export = zip.file_stem().unwrap().to_string_lossy().to_string();
        let mut loader = ZipLoader::new(&zip).unwrap();
        for entry in loader.find_method_entries() {
            let name = entry.rsplit('/').next().unwrap();
            // Sub-methods run under a caller; a name more than one folder holds is ambiguous.
            let Ok(program) = mir(&zip, name) else {
                continue;
            };
            for f in lynx_mir::check(&program) {
                let kind = format!("{:?}", f.kind);
                found.insert((export.clone(), f.at.method, kind, f.at.step));
            }
        }
    }
    let pinned: BTreeSet<_> = FLEET
        .iter()
        .map(|(e, m, k, s)| (e.to_string(), m.to_string(), k.to_string(), *s))
        .collect();
    assert_eq!(found, pinned);
}
