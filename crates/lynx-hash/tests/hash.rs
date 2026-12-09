//! A hashed workspace behaves as the one it came from (#32). Every method
//! lowers to the same MIR program once its replacements are read back to
//! the names they stand for, and a hashed bundle plans the same import
//! into a hashed sibling.
use lynx_hash::model::{Key, Report, Tree};
use lynx_hash::{disk, hash};
use lynxer::export::{export, mir};
use lynxer::import::bundle::plan;
use lynxer::mock::run::{run, Args};
use std::path::{Path, PathBuf};
use tempfile::TempDir;

/// Workspaces from `lynxer mock`: two siblings, as `just mm4` makes them.
fn mocked(seed: u64, with: &str) -> TempDir {
    let out = tempfile::tempdir().unwrap();
    let args = Args {
        seed,
        instruments: 2,
        methods: 3,
        out: out.path().to_path_buf(),
        zip: false,
        with: vec![with.to_string()],
        cover: false,
        seed_name: false,
        fleet: false,
    };
    run(&args).unwrap();
    out
}

/// `inputs` hashed together (stripped too, as the fixtures are) into a new
/// folder.
fn hashed(inputs: &[PathBuf]) -> (TempDir, Key, Report) {
    let trees: Vec<Tree> = inputs.iter().map(|p| disk::read(p).unwrap()).collect();
    let mut key = Key::new("pepper");
    let (out, report) = hash(&trees, &mut key, true);
    let dir = tempfile::tempdir().unwrap();
    for tree in &out {
        disk::write(tree, dir.path()).unwrap();
    }
    (dir, key, report)
}

/// `text` lowercase with each replacement read back to its name.
fn restored(text: &str, key: &Key) -> String {
    let mut text = text.to_lowercase();
    // Names hashed by part first, longest first: a token there can run into
    // the text a method finds it by (`<token>1250f_01`).
    let mut composed: Vec<_> = key.made.iter().filter(|(m, _)| m.len() != 12).collect();
    composed.sort_by_key(|(m, _)| std::cmp::Reverse(m.len()));
    for (made, name) in composed {
        text = text.replace(made.as_str(), name);
    }
    let mut out = String::with_capacity(text.len());
    let mut run = String::new();
    for c in text.chars().chain(['\n']) {
        if c.is_ascii_alphanumeric() {
            run.push(c);
            continue;
        }
        out.push_str(key.made.get(&run).unwrap_or(&run));
        run.clear();
        out.push(c);
    }
    out.pop();
    out
}

/// Every method file of `workspace` (a folder or export zip), relative
/// to its `Methods` folder.
fn methods(workspace: &Path) -> Vec<String> {
    let tree = disk::read(workspace).unwrap();
    let paths = tree.entries.into_iter().map(|e| format!("/{}", e.path));
    let met = paths.filter(|p| p.ends_with(".met"));
    met.filter_map(|p| Some(p.split_once("/Methods/")?.1.to_string()))
        .collect()
}

/// The hashed name of `method`, found by reading names back.
fn renamed(method: &str, hashed: &[String], key: &Key) -> String {
    let found = hashed
        .iter()
        .find(|h| restored(h, key) == method.to_lowercase());
    found
        .unwrap_or_else(|| panic!("no hashed {method}"))
        .clone()
}

/// Each method lowers alike in `from` and in its hashed copy `to`.
fn lowers_alike(from: &Path, to: &Path, key: &Key) -> usize {
    let after = methods(to);
    let mut compared = 0;
    for method in methods(from) {
        let new = renamed(&method, &after, key);
        let (Ok(was), Ok(is)) = (mir(from, &method), mir(to, &new)) else {
            assert_eq!(
                mir(from, &method).is_ok(),
                mir(to, &new).is_ok(),
                "{method}"
            );
            continue;
        };
        let (was, is) = (
            lynx_mir::to_json(&was).to_lowercase(),
            lynx_mir::to_json(&is),
        );
        let is = restored(&is, key);
        let (a, b): (Vec<&str>, Vec<&str>) = (was.lines().collect(), is.lines().collect());
        if let Some(at) = (0..a.len().min(b.len())).find(|&i| a[i] != b[i]) {
            let near = |l: &[&str]| l[at.saturating_sub(3)..(at + 3).min(l.len())].join("\n");
            panic!(
                "{method} lowers otherwise once hashed:\n{}\n-----\n{}",
                near(&a),
                near(&b)
            );
        }
        assert_eq!(is, was, "{method} lowers otherwise once hashed");
        compared += 1;
    }
    compared
}

#[test]
fn a_hashed_mock_fleet_lowers_and_imports_as_before() {
    for (seed, with) in [
        (7, "runnable,tour,anything,references,branches"),
        (
            11,
            "runnable,anything,references,branches,template=workflow",
        ),
        (13, "wild"),
    ] {
        let from = mocked(seed, with);
        let inputs = ["MK100", "MK200", "ProgramData"].map(|w| from.path().join(w));
        let (to, key, report) = hashed(&inputs);
        assert!(report.clean(), "seed {seed}: {report:?}");
        assert!(report.unread.is_empty(), "seed {seed}: {:?}", report.unread);
        let (was, is) = (from.path().join("MK100"), to.path().join("MK100"));
        assert!(lowers_alike(&was, &is, &key) > 0, "seed {seed}");
        imports_alike(from.path(), to.path(), &key);
    }
}

/// Each MK100 method planned into MK200 the same, hashed or not.
fn imports_alike(from: &Path, to: &Path, key: &Key) {
    let after = methods(&to.join("MK100"));
    for method in methods(&from.join("MK100"))
        .iter()
        .filter(|m| !m.contains('/'))
    {
        let new = renamed(method, &after, key);
        let planned = |root: &Path, name: &str| {
            let (bytes, _) = export(&root.join("MK100"), name).unwrap();
            let bundle = root.join(format!("{}.bdl", name.replace('/', "_")));
            std::fs::write(&bundle, bytes).unwrap();
            plan(&bundle, &root.join("MK200")).unwrap()
        };
        let (was, is) = (planned(from, method), planned(to, &new));
        let said = |i: &lynxer::model::install::Install| format!("{:?}{:?}", i.blocking, i.notes);
        assert_eq!(
            restored(&said(&is), key),
            said(&was).to_lowercase(),
            "{method}"
        );
        assert_eq!(is.decisions.len(), was.decisions.len(), "{method}");
    }
}

#[test]
fn hashed_fixtures_load_and_their_top_methods_lower_as_before() {
    let data = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/data");
    let mut inputs: Vec<PathBuf> = std::fs::read_dir(data.join("instruments"))
        .unwrap()
        .map(|e| e.unwrap().path())
        .collect();
    inputs.sort();
    inputs.extend(["workspaces/LM400", "workspaces/LM500"].map(|w| data.join(w)));
    let (to, key, report) = hashed(&inputs);
    assert!(
        report.clean(),
        "{:?}",
        (&report.leaks, &report.traces, &report.clashes)
    );
    assert!(report.unread.is_empty(), "{:?}", report.unread);
    // The fixtures are hashed already: LM1800's six password files are gone.
    assert!(report.dropped.is_empty(), "{:?}", report.dropped);
    for input in &inputs {
        let name = input.file_name().unwrap();
        let mut loader = lynxer::model::zip::ZipLoader::new(to.path().join(name)).unwrap();
        loader.load_instrument().unwrap();
    }
    for zip in inputs
        .iter()
        .filter(|p| p.extension().is_some_and(|e| e == "zip"))
    {
        let hashed = to.path().join(zip.file_name().unwrap());
        let compared = lowers_alike(zip, &hashed, &key);
        let all = methods(zip).len();
        println!("{}: {compared} of {all} methods lower alike", zip.display());
        assert_eq!(compared, all, "{}: {compared} of {all}", zip.display());
    }
}
