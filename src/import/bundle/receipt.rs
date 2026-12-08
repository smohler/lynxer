//! The receipt of earlier imports, read from and written to the destination.
use super::InstallError;
use crate::export::manifest::digest;
use crate::model::install::{Decision, Edit, Install, Side};
use crate::model::receipt::{Installed, Receipt, RECEIPT};
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

/// The destination's receipt; empty when there is none.
pub fn read(dest: &Path) -> Result<Receipt, InstallError> {
    match std::fs::read_to_string(dest.join(RECEIPT)) {
        Ok(text) => toml::from_str(&text).map_err(|e| InstallError::Receipt(e.to_string())),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Receipt::default()),
        Err(e) => Err(e.into()),
    }
}

fn same(a: &Installed, source: &str, method: &str) -> bool {
    a.source == source && a.method == method
}

/// What an earlier import of this install's tree left; empty when there
/// was none, or the bundle has no manifest to name its tree.
pub fn prior(receipt: &Receipt, install: &Install) -> Installed {
    if install.method.is_empty() {
        return Installed::default();
    }
    let found = receipt.install.iter();
    let mut found = found.filter(|i| same(i, &install.source, &install.method));
    found.next().cloned().unwrap_or_default()
}

/// Where the other imported trees' files landed on `dest`.
pub fn shared(receipt: &Receipt, install: &Install) -> BTreeSet<String> {
    let others = receipt.install.iter();
    let others = others.filter(|i| !same(i, &install.source, &install.method));
    others
        .flat_map(|i| i.files.values().map(|l| l.at.clone()))
        .collect()
}

/// The digest of what a conflict offers in place of the workspace's value.
fn offered(edits: &[Edit]) -> String {
    digest(format!("{edits:?}").as_bytes())
}

/// Drop each conflict the user already answered "keep" to for this offer.
pub fn replay(install: &mut Install, prior: &Installed) {
    let mut notes = Vec::new();
    install.decisions.retain(|decision| match decision {
        Decision::Conflict { prompt, replace }
            if prior.kept.get(prompt) == Some(&offered(replace)) =>
        {
            notes.push(format!("Kept, as decided on the last import: {prompt}"));
            false
        }
        _ => true,
    });
    install.notes.extend(notes);
}

fn key(file: &str, name: &str) -> String {
    format!("{file}#{name}")
}

/// The digest of a record's text, whitespace aside.
fn stamp(record: &str) -> String {
    digest(record.split_whitespace().collect::<String>().as_bytes())
}

/// Whether the `tag` record `name` in the destination's `file` is one an
/// earlier import wrote and nobody changed since.
pub fn own(prior: &Installed, dest: &Side, file: &str, tag: &str, name: &str) -> bool {
    let Some(written) = prior.records.get(&key(file, name)) else {
        return false;
    };
    let held = super::defs::records(&dest.files, file, tag, false);
    let mut held = held.iter().filter(|(n, _)| n == name);
    held.next().is_some_and(|(_, r)| &stamp(r) == written)
}

/// (key, digest) of the record a record edit writes.
fn written(edit: &Edit) -> Option<(String, String)> {
    let (file, record) = match edit {
        Edit::Add { file, record, .. } | Edit::Replace { file, record, .. } => (file, record),
        Edit::Write { .. } | Edit::Delete { .. } => return None,
    };
    let (a, b) = record.find("<Name>").zip(record.find("</Name>"))?;
    let name = quick_xml::escape::unescape(&record[a + 6..b]).ok()?;
    Some((key(file, &name), stamp(record)))
}

/// Record a finished import that applied `edits`; `kept` are the conflicts
/// answered "keep". Returns the receipt's path, or None for a bundle
/// without a manifest.
pub fn write(
    dest: &Path,
    install: &Install,
    edits: &[Edit],
    kept: &[Decision],
) -> Result<Option<PathBuf>, InstallError> {
    if install.method.is_empty() {
        return Ok(None);
    }
    let mut receipt = read(dest)?;
    let before = prior(&receipt, install);
    let asked = |prompt: &String| install.decisions.iter().any(|d| d.prompt() == prompt);
    let mut now = Installed {
        source: install.source.clone(),
        method: install.method.clone(),
        files: install.landed.clone(),
        nests: before.nests.clone(),
        records: before.records.clone(),
        kept: before.kept.clone(),
    };
    now.nests.extend(install.nests.clone());
    now.records.extend(edits.iter().filter_map(written));
    now.kept.retain(|prompt, _| !asked(prompt));
    for decision in kept {
        let Decision::Conflict { prompt, replace } = decision else {
            continue;
        };
        now.kept.insert(prompt.clone(), offered(replace));
        keep_files(&mut now, &before, replace);
    }
    receipt
        .install
        .retain(|i| !same(i, &now.source, &now.method));
    receipt.install.push(now);
    receipt
        .install
        .sort_by(|a, b| (&a.source, &a.method).cmp(&(&b.source, &b.method)));
    let text = toml::to_string(&receipt).map_err(|e| InstallError::Receipt(e.to_string()))?;
    let path = dest.join(RECEIPT);
    std::fs::create_dir_all(path.parent().expect("under .lynxer"))?;
    std::fs::write(&path, text)?;
    Ok(Some(path))
}

/// A file the user kept stays as the receipt last knew it: lynxer did not
/// write what the bundle offered.
fn keep_files(now: &mut Installed, before: &Installed, replace: &[Edit]) {
    for edit in replace {
        let Edit::Write { file, .. } = edit else {
            continue;
        };
        let key = now.files.iter().find(|(_, l)| &l.at == file);
        let Some(key) = key.map(|(k, _)| k.clone()) else {
            continue;
        };
        match before.files.get(&key) {
            Some(old) => now.files.insert(key, old.clone()),
            None => now.files.remove(&key),
        };
    }
}
