//! Files an earlier import of this tree installed that the tree no longer
//! holds. One nobody changed and nothing runs can go, if the user says so;
//! any other stays, with a note saying why.
use super::methods::existing;
use crate::export::manifest::digest;
use crate::model::install::{Decision, Edit, Side};
use crate::model::method::MM4Method;
use crate::model::receipt::{Installed, Landed};
use std::collections::{BTreeMap, BTreeSet};

type Files = BTreeMap<String, Landed>;

/// `shared` holds the paths other imported trees landed files at.
pub fn orphans(
    dest: &Side,
    prior: &Installed,
    landed: &Files,
    shared: &BTreeSet<String>,
) -> (Vec<Decision>, Vec<String>) {
    let (to, source) = (dest.data.name(), &prior.source);
    let lands = |at: &str| landed.values().any(|l| l.at.eq_ignore_ascii_case(at));
    let gone = prior
        .files
        .iter()
        .filter(|(path, _)| !landed.contains_key(*path));
    let gone: Vec<&Landed> = gone.map(|(_, l)| l).filter(|l| !lands(&l.at)).collect();
    let callers = callers(dest, prior, landed, &gone);
    let (mut decisions, mut notes) = (Vec::new(), Vec::new());
    for left in gone {
        let at = &left.at;
        let Some(bytes) = existing(dest, at) else {
            continue;
        };
        let why = match callers.get(&at.to_lowercase()) {
            _ if digest(&bytes) != left.digest => format!("it was changed on {to} since"),
            _ if shared.contains(at) => "another imported tree holds it".to_string(),
            Some(caller) => format!("{caller} runs it"),
            None => {
                decisions.push(Decision::Remove {
                    prompt: format!(
                        "{at} is no longer part of the tree from {source} and nothing runs it: keep it or remove"
                    ),
                    edits: vec![Edit::Delete { file: at.clone() }],
                });
                continue;
            }
        };
        notes.push(format!(
            "{at} is no longer part of the tree from {source}; it stays because {why}"
        ));
    }
    (decisions, notes)
}

/// Lowercase path -> a destination method that runs it, over the methods
/// that will still be there: not the files about to go, and not the tree's
/// own files the import is about to overwrite. Nothing is read when no file
/// is leaving: parsing every destination method is most of an import's time.
fn callers(
    dest: &Side,
    prior: &Installed,
    landed: &Files,
    gone: &[&Landed],
) -> BTreeMap<String, String> {
    if gone.is_empty() {
        return BTreeMap::new();
    }
    let replaced = |path: &str, bytes: &[u8]| {
        let own = |files: &Files| {
            let mut at = files.values().filter(|l| l.at == path);
            at.any(|l| l.digest == digest(bytes))
        };
        own(&prior.files) || own(landed)
    };
    let mut out = BTreeMap::new();
    for path in super::disk::methods(dest) {
        if gone.iter().any(|l| l.at == path) {
            continue;
        }
        let Some(method) = staying(dest, &path, &replaced) else {
            continue;
        };
        for file in runs(&method) {
            for base in ["Methods/", "Scripts/", ""] {
                out.entry(format!("{base}{file}").to_lowercase())
                    .or_insert_with(|| path.clone());
            }
        }
    }
    out
}

/// The destination method at `path`, unless the import overwrites it or
/// MM4 could not load it.
fn staying(dest: &Side, path: &str, replaced: &dyn Fn(&str, &[u8]) -> bool) -> Option<MM4Method> {
    let bytes = super::disk::bytes(dest, path)?;
    if replaced(path, &bytes) {
        return None;
    }
    let text = std::str::from_utf8(&bytes).ok()?;
    MM4Method::from_str(text.trim_start_matches('\u{feff}')).ok()
}

/// The Filename of every Run Sub and Run Script step, `/`-separated.
fn runs(method: &MM4Method) -> Vec<String> {
    let steps = method.steps();
    let calls = steps.iter().filter(|s| {
        let name = s.command_name();
        matches!(name.as_deref(), Some("Run Sub" | "Run Script"))
    });
    calls
        .filter_map(|s| s.get_parameter("Filename"))
        .map(|f| f.replace('\\', "/"))
        .collect()
}
