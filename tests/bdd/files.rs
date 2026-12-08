//! Steps about files and folders the mock wrote.
use crate::{tree, LynxerWorld};
use cucumber::then;
use lynxer::model::configuration::worktable::Worktable;
use lynxer::model::traits::MM4File;
use std::collections::BTreeSet;
use std::path::Path;

#[then(regex = r#"^the file "([^"]+)" exists$"#)]
fn file_exists(world: &mut LynxerWorld, path: String) {
    assert!(world.path(&path).is_file(), "{path} missing");
}

#[then(regex = r#"^the directories "([^"]+)" and "([^"]+)" are byte-identical$"#)]
fn dirs_identical(world: &mut LynxerWorld, a: String, b: String) {
    let (a, b) = (tree(&world.path(&a)), tree(&world.path(&b)));
    assert!(!a.is_empty(), "nothing written");
    let names = |t: &[(String, Vec<u8>)]| t.iter().map(|(n, _)| n.clone()).collect::<Vec<_>>();
    assert_eq!(names(&a), names(&b), "file lists differ");
    for ((name, x), (_, y)) in a.iter().zip(&b) {
        assert!(x == y, "{name} differs");
    }
}

/// Location names of every `*.Worktable.config` below `dir`.
fn location_names(dir: &Path) -> BTreeSet<String> {
    tree(dir)
        .iter()
        .filter(|(name, _)| name.ends_with(".Worktable.config"))
        .flat_map(|(_, bytes)| {
            let wt = Worktable::from_str(String::from_utf8_lossy(bytes)).expect("worktable parses");
            wt.locations
                .iter()
                .map(|l| l.name.clone())
                .collect::<Vec<_>>()
        })
        .collect()
}

#[then(regex = r#"^the worktable location names under "([^"]+)" and "([^"]+)" differ$"#)]
fn location_names_differ(world: &mut LynxerWorld, a: String, b: String) {
    let (a, b) = (
        location_names(&world.path(&a)),
        location_names(&world.path(&b)),
    );
    assert!(!a.is_empty() && a != b, "{a:?} vs {b:?}");
}

#[then(regex = r#"^exactly (\d+) files? match(?:es)? "([^"]+)"$"#)]
fn files_match(world: &mut LynxerWorld, count: usize, pattern: String) {
    let full = world.path(&pattern);
    let (dir, glob) = (
        full.parent().unwrap(),
        full.file_name().unwrap().to_string_lossy(),
    );
    let (prefix, suffix) = glob.split_once('*').unwrap_or((&glob, ""));
    let matches = std::fs::read_dir(dir)
        .map(|it| {
            it.flatten()
                .filter(|e| {
                    let n = e.file_name().to_string_lossy().to_string();
                    n.starts_with(prefix) && n.ends_with(suffix)
                })
                .count()
        })
        .unwrap_or(0);
    assert_eq!(matches, count, "{pattern}");
}

#[then(regex = r#"^the file "([^"]+)" has no "([^"]+)" element$"#)]
fn file_lacks_element(world: &mut LynxerWorld, path: String, element: String) {
    let text = std::fs::read_to_string(world.path(&path)).expect("read file");
    assert!(
        !text.contains(&format!("<{element}>")) && !text.contains(&format!("<{element}/")),
        "{path} has <{element}>"
    );
}

#[then(regex = r#"^the file "([^"]+)" declares encoding "([^"]+)" over utf-8 bytes$"#)]
fn declares_encoding(world: &mut LynxerWorld, path: String, encoding: String) {
    let bytes = std::fs::read(world.path(&path)).expect("read file");
    let text = std::str::from_utf8(&bytes).expect("bytes are utf-8");
    let head = text.trim_start_matches('\u{feff}');
    assert!(
        head.starts_with("<?xml") && head.contains(&format!("encoding=\"{encoding}\"")),
        "{path}: {:?}",
        &head[..60]
    );
}

#[then(regex = r#"^every instrument name under "([^"]+)" matches "\^MK\[0-9\]\{3\}\$"$"#)]
fn instrument_names(world: &mut LynxerWorld, dir: String) {
    let names: Vec<String> = std::fs::read_dir(world.path(&dir))
        .expect("read dir")
        .flatten()
        .map(|e| e.path().file_stem().unwrap().to_string_lossy().to_string())
        .filter(|n| n != "ProgramData")
        .collect();
    assert!(!names.is_empty());
    for n in names {
        assert!(
            n.len() == 5 && n.starts_with("MK") && n[2..].bytes().all(|b| b.is_ascii_digit()),
            "{n}"
        );
    }
}
