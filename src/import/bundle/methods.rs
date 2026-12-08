//! The bundle's methods and scripts installed on the destination: each
//! method rewritten for the nests and labware it lands on, renamed
//! `<name> (MK100)` where the destination has a different file at its path,
//! with every Run Sub and Run Script that names it following the rename.
use crate::export::files::text;
use crate::export::manifest::digest;
use crate::import::bundle::errors::InstallError;
use crate::model::install::{Decision, Edit, Rewrites, Side};
use crate::model::method::MM4Method;
use crate::model::receipt::Landed;
use std::collections::BTreeMap;

/// A bundle file to install: path, original bytes, and the method it holds.
struct File {
    path: String,
    bytes: Vec<u8>,
    method: Option<MM4Method>,
}

/// Bundle path -> where it landed before and what was written there.
type Prior = BTreeMap<String, Landed>;

/// The decisions that install the files, and where every file lands.
pub fn methods(
    bundle: &Side,
    dest: &Side,
    rw: &Rewrites,
    prior: &Prior,
) -> Result<(Vec<Decision>, Prior), InstallError> {
    let files = files(bundle)?;
    let source = bundle.data.name();
    let mut targets: BTreeMap<String, String> = files
        .iter()
        .map(|f| (f.path.clone(), f.path.clone()))
        .collect();
    let mut out = render(&files, rw, &targets);
    // Renaming a callee changes its callers' bytes: recompute every
    // landing place from the latest bytes until none moves.
    for _ in 0..8 {
        let places = files.iter().zip(&out);
        let next: BTreeMap<String, String> = places
            .map(|(f, bytes)| (f.path.clone(), landing(dest, &f.path, bytes, source, prior)))
            .collect();
        if next == targets {
            break;
        }
        targets = next;
        out = render(&files, rw, &targets);
    }
    let mut landed = Prior::new();
    let mut decisions = Vec::new();
    for (file, bytes) in files.iter().zip(out) {
        let at = targets[&file.path].clone();
        let digest = digest(&bytes);
        let before = prior.get(&file.path).filter(|l| l.at == at);
        decisions.extend(decision(dest, source, &file.path, &at, bytes, before));
        landed.insert(file.path.clone(), Landed { at, digest });
    }
    Ok((decisions, landed))
}

/// What installing `bytes` at `at` asks of the user; nothing when the
/// destination already holds them. `before` is the receipt's entry for a
/// file lynxer wrote at `at` on an earlier import.
fn decision(
    dest: &Side,
    source: &str,
    path: &str,
    at: &str,
    bytes: Vec<u8>,
    before: Option<&Landed>,
) -> Option<Decision> {
    let to = dest.data.name();
    let theirs = existing(dest, at);
    if theirs.as_ref() == Some(&bytes) {
        return None;
    }
    let untouched = theirs.as_ref().map(|t| digest(t)) == before.map(|l| l.digest.clone());
    let edits = vec![Edit::Write {
        file: at.to_string(),
        bytes,
    }];
    let prompt = match (theirs.is_some() && before.is_some(), untouched) {
        (true, true) => format!("Update {at} (imported from {source} before, unchanged since)"),
        (true, false) => {
            let prompt = format!(
                "{at} was changed on {to} since it was imported from {source}: keep {to}'s or replace"
            );
            return Some(Decision::Conflict {
                prompt,
                replace: edits,
            });
        }
        _ if at == path => format!("Add {at}"),
        _ => format!("Add {at} ({to} has a different {path})"),
    };
    Some(Decision::Confirm { prompt, edits })
}

fn files(bundle: &Side) -> Result<Vec<File>, InstallError> {
    let mut out = Vec::new();
    for entry in &bundle.files.workspace {
        let path = entry.path.clone();
        let method = match path.to_lowercase().ends_with(".met") && path.starts_with("Methods/") {
            true => match bundle.methods.get(&path) {
                Some(method) => Some(method.clone()),
                None => Some(MM4Method::from_str(text(entry)?)?),
            },
            false if path.starts_with("Scripts/") => None,
            false => continue,
        };
        out.push(File {
            path,
            bytes: entry.bytes.clone(),
            method,
        });
    }
    Ok(out)
}

/// Each file's bytes for the destination, given where every file lands.
fn render(files: &[File], rw: &Rewrites, targets: &BTreeMap<String, String>) -> Vec<Vec<u8>> {
    let names = filenames(targets);
    files
        .iter()
        .map(|file| {
            let Some(method) = &file.method else {
                return file.bytes.clone();
            };
            let mut new = method.clone();
            super::rename::rewrite(&mut new, rw, &names);
            match new == *method {
                true => file.bytes.clone(),
                false => format!("\u{feff}{}", new.to_xml_string()).into_bytes(),
            }
        })
        .collect()
}

/// Run Sub / Run Script Filename values (lowercase, `/`) to their new value.
fn filenames(targets: &BTreeMap<String, String>) -> BTreeMap<String, String> {
    let mut out = BTreeMap::new();
    for (from, to) in targets.iter().filter(|(a, b)| a != b) {
        for base in ["Methods/", "Scripts/", ""] {
            if let (Some(f), Some(t)) = (from.strip_prefix(base), to.strip_prefix(base)) {
                out.insert(f.to_lowercase(), t.replace('/', "\\"));
            }
        }
    }
    out
}

/// The destination's bytes at `path`, matched case-insensitively.
pub(super) fn existing(dest: &Side, path: &str) -> Option<Vec<u8>> {
    super::disk::bytes(dest, path)
}

/// `Methods/QC/X.met` -> `Methods/QC/X (MK100).met`.
fn suffixed(path: &str, source: &str) -> String {
    match path.rsplit_once('.') {
        Some((stem, ext)) => format!("{stem} ({source}).{ext}"),
        None => format!("{path} ({source})"),
    }
}

/// Where a file lands: where an earlier import put it while that file is
/// still there, else its own path when the destination has nothing there or
/// the same bytes, else `<name> (<source>)`.
fn landing(dest: &Side, path: &str, bytes: &[u8], source: &str, prior: &Prior) -> String {
    if let Some(before) = prior.get(path).filter(|l| existing(dest, &l.at).is_some()) {
        return before.at.clone();
    }
    match existing(dest, path) {
        Some(theirs) if theirs != bytes => suffixed(path, source),
        _ => path.to_string(),
    }
}
