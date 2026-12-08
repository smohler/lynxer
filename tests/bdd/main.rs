//! Cucumber runner for `tests/features`. Steps live in the sibling modules.
mod binding;
mod bundles;
mod calls;
mod catalog;
mod compares;
mod files;
mod flow;
mod folds;
mod hardware;
mod heads;
mod installs;
mod loads;
mod manifests;
mod methods;
mod passes;
mod plates;
mod programs;
mod quadrants;
mod reads;
mod receipts;
mod refs;
mod room;
mod run;
mod runnable;
mod schema;
mod slices;
mod stamps;
mod tips;
mod tour;
mod variables;
mod wells;

use cucumber::{given, World};
use std::path::{Path, PathBuf};
use std::process::Output;
use tempfile::TempDir;

#[derive(Debug, Default, World)]
pub struct LynxerWorld {
    home: Option<TempDir>,
    output: Option<Output>,
    /// The methods folder the last "methods under" step named.
    methods_dir: Option<PathBuf>,
    /// Files below a folder when a "snapshot of" step ran, by the step's path text.
    snapshots: std::collections::HashMap<String, Vec<(String, Vec<u8>)>>,
    /// The bundle the last "manifest of" step about passes named.
    bundle: Option<String>,
}

impl LynxerWorld {
    fn home(&self) -> &Path {
        self.home
            .as_ref()
            .expect("Given a clean lynxer home")
            .path()
    }

    /// `~/out/MK100.zip` -> `<home>/out/MK100.zip`; other paths unchanged.
    fn path(&self, text: &str) -> PathBuf {
        match text.strip_prefix("~/") {
            Some(rest) => self.home().join(rest),
            None => PathBuf::from(text),
        }
    }

    fn output(&self) -> &Output {
        self.output.as_ref().expect("When I run ...")
    }
}

#[given("a clean lynxer home")]
fn clean_home(world: &mut LynxerWorld) {
    world.home = Some(TempDir::new().expect("temp home"));
}

/// Every file below `dir`, relative path and bytes, sorted.
pub fn tree(dir: &Path) -> Vec<(String, Vec<u8>)> {
    let mut out = Vec::new();
    for entry in walkdir::WalkDir::new(dir).into_iter().flatten() {
        if entry.file_type().is_file() {
            let rel = entry
                .path()
                .strip_prefix(dir)
                .unwrap()
                .to_string_lossy()
                .replace('\\', "/");
            out.push((rel, std::fs::read(entry.path()).unwrap()));
        }
    }
    out.sort();
    out
}

/// `@pending` marks scenarios whose feature is not built yet and `@manual`
/// marks checklists a person runs on a real MethodManager install; both
/// are skipped (on a scenario or a whole feature) so the tally shows
/// progress instead of red. Remove
/// `@pending` when the feature lands.
/// Scenarios at once. Many generate whole fleets with `lynxer mock`; the
/// cucumber default (64) ran out a laptop's memory.
const CONCURRENT: usize = 4;

#[tokio::main]
async fn main() {
    LynxerWorld::cucumber()
        .max_concurrent_scenarios(CONCURRENT)
        .filter_run_and_exit("tests/features", |feature, _, scenario| {
            !feature
                .tags
                .iter()
                .chain(&scenario.tags)
                .any(|t| t == "pending" || t == "manual")
        })
        .await;
}
