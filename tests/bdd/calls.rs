//! Steps about methods that run other methods (Run Sub).
use crate::binding::{methods, params};
use crate::LynxerWorld;
use cucumber::then;
use std::collections::BTreeMap;
use std::path::Path;

/// Run Sub targets per method, keyed by lowercase path under `dir`.
fn graph(dir: &Path) -> BTreeMap<String, Vec<String>> {
    methods(dir)
        .into_iter()
        .map(|(path, method)| {
            let key = path.strip_prefix(dir).expect("under dir");
            let key = key.to_string_lossy().replace('\\', "/").to_lowercase();
            let subs = method
                .steps()
                .iter()
                .filter(|s| s.command_name().as_deref() == Some("Run Sub"))
                .filter_map(|s| params(s).into_iter().find(|(n, _)| n == "Filename"))
                .map(|(_, v)| v.replace('\\', "/").to_lowercase())
                .collect();
            (key, subs)
        })
        .collect()
}

/// Longest chain below `from`, or `None` when a chain returns to a method on it.
fn depth(g: &BTreeMap<String, Vec<String>>, from: &str, path: &mut Vec<String>) -> Option<usize> {
    if path.iter().any(|p| p == from) {
        return None;
    }
    path.push(from.to_string());
    let mut deepest = 0;
    for sub in g.get(from).into_iter().flatten() {
        deepest = deepest.max(depth(g, sub, path)? + 1);
    }
    path.pop();
    Some(deepest)
}

#[then(regex = r#"^a method in a folder under "([^"]+)" is run by another method$"#)]
fn folder_method_called(world: &mut LynxerWorld, dir: String) {
    let g = graph(&world.path(&dir));
    let called = g
        .values()
        .flatten()
        .any(|sub| sub.contains('/') && g.contains_key(sub));
    assert!(called, "{g:?}");
}

#[then(
    regex = r#"^no Run Sub chain under "([^"]+)" repeats a method or runs deeper than (\d+) calls$"#
)]
fn chains_bounded(world: &mut LynxerWorld, dir: String, most: usize) {
    let g = graph(&world.path(&dir));
    for from in g.keys() {
        match depth(&g, from, &mut Vec::new()) {
            None => panic!("Run Sub cycle through {from}: {g:?}"),
            Some(d) => assert!(d <= most, "{from} runs {d} deep: {g:?}"),
        }
    }
}
