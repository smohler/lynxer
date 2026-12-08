//! The manifest written into a bundle and read back out of one.
use crate::export::errors::ExportError;
use crate::export::files::text;
use crate::model::bundle::{Entry, Files, Tree, Uses};
use crate::model::manifest::{Manifest, FORMAT, MANIFEST};
use crate::model::pass::Record;
use std::collections::BTreeMap;

/// What the export of `tree` from `files` learned.
pub fn manifest(
    files: &Files,
    tree: Tree,
    uses: Uses,
    passes: Record,
    entries: &[Entry],
) -> Manifest {
    let root = format!("{}/", files.root);
    let pinned = entries.iter().map(|e| {
        let path = e.path.strip_prefix(&root).unwrap_or(&e.path);
        (path.to_string(), digest(&e.bytes))
    });
    Manifest {
        format: FORMAT,
        lynxer: env!("CARGO_PKG_VERSION").to_string(),
        source: files.root.clone(),
        method: tree.methods.first().cloned().unwrap_or_default(),
        tree,
        uses,
        passes,
        files: pinned.collect(),
    }
}

/// SHA-256 of `bytes`, lowercase hex.
pub fn digest(bytes: &[u8]) -> String {
    use sha2::{Digest, Sha256};
    Sha256::digest(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

/// The digest of every file a bundle holds but its manifest, keyed as the
/// manifest keys them.
pub fn held(files: &Files) -> BTreeMap<String, String> {
    let workspace = files.workspace.iter().filter(|e| e.path != MANIFEST);
    let system = files.system.iter();
    workspace
        .map(|e| (e.path.clone(), digest(&e.bytes)))
        .chain(system.map(|e| (format!("ProgramData/{}", e.path), digest(&e.bytes))))
        .collect()
}

/// The manifest as a bundle file under the workspace root.
pub fn entry(root: &str, manifest: &Manifest) -> Result<Entry, ExportError> {
    let text = toml::to_string(manifest).map_err(|e| ExportError::Manifest(e.to_string()))?;
    Ok(Entry {
        path: format!("{root}/{MANIFEST}"),
        bytes: text.into_bytes(),
    })
}

/// The manifest a bundle carries; `None` for a bundle written before manifests.
pub fn read(files: &Files) -> Result<Option<Manifest>, ExportError> {
    let Some(entry) = files.workspace.iter().find(|e| e.path == MANIFEST) else {
        return Ok(None);
    };
    toml::from_str(text(entry)?)
        .map(Some)
        .map_err(|e| ExportError::Manifest(e.to_string()))
}
