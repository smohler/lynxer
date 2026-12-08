//! A workspace read whole, from an export zip or a live folder, and a
//! bundle written back out as a deterministic zip.
use crate::export::errors::ExportError;
use crate::model::bundle::{Deferred, Entry, Files};
use std::io::{Cursor, Read, Write};
use std::path::Path;
use zip::write::SimpleFileOptions;
use zip::{ZipArchive, ZipWriter};

/// Every file of the workspace at `path`, split into the workspace root
/// (the shallowest folder holding `Workspace.config`) and `ProgramData/`.
pub fn read(path: &Path) -> Result<Files, ExportError> {
    read_with(path, &|_| false)
}

/// Like [`read`], but a live folder's methods stay on disk, listed in
/// [`Files::deferred`]: an import needs few of the destination's.
pub fn read_lazily(path: &Path) -> Result<Files, ExportError> {
    let method = |name: &str| name.contains("/Methods/") && name.to_lowercase().ends_with(".met");
    read_with(path, &method)
}

fn read_with(path: &Path, defer: &dyn Fn(&str) -> bool) -> Result<Files, ExportError> {
    let (all, later) = match path.is_dir() {
        true => crate::model::zip::entries_deferring(path, defer)?,
        false => (unzip(&std::fs::read(path)?)?, Vec::new()),
    };
    let root = root(&all).ok_or_else(|| ExportError::NoWorkspace(path.display().to_string()))?;
    let mut files = split(all, &root);
    if !later.is_empty() {
        let paths = later.iter().filter_map(|p| p.strip_prefix(&root));
        // Names start with the folder's own name; the root may sit deeper.
        let below = root.split_once('/').map(|(_, rest)| rest).unwrap_or("");
        files.deferred = Some(Deferred {
            dir: path.join(below),
            paths: paths.map(str::to_string).collect(),
        });
    }
    Ok(files)
}

/// A workspace held in memory, as (path, bytes) pairs laid out like an
/// export zip; `None` when no entry is a `Workspace.config`.
pub(crate) fn from_entries(all: Vec<(String, Vec<u8>)>) -> Option<Files> {
    let root = root(&all)?;
    Some(split(all, &root))
}

/// The shallowest folder holding `Workspace.config`, with its trailing `/`.
fn root(all: &[(String, Vec<u8>)]) -> Option<String> {
    all.iter()
        .filter_map(|(path, _)| path.strip_suffix("Workspace.config"))
        .filter(|prefix| prefix.is_empty() || prefix.ends_with('/'))
        .min_by_key(|prefix| prefix.matches('/').count())
        .map(str::to_string)
}

fn split(all: Vec<(String, Vec<u8>)>, root: &str) -> Files {
    let mut files = Files {
        root: root.trim_end_matches('/').to_string(),
        ..Files::default()
    };
    for (path, bytes) in all {
        if let Some(rest) = path.strip_prefix("ProgramData/") {
            files.system.push(Entry {
                path: rest.to_string(),
                bytes,
            });
        } else if let Some(rest) = path.strip_prefix(root) {
            files.workspace.push(Entry {
                path: rest.to_string(),
                bytes,
            });
        }
    }
    files
}

/// Every file entry of zip `bytes`, by its `/`-separated name.
fn unzip(bytes: &[u8]) -> Result<Vec<(String, Vec<u8>)>, ExportError> {
    let mut archive = ZipArchive::new(Cursor::new(bytes))?;
    let mut all = Vec::new();
    for i in 0..archive.len() {
        let mut file = archive.by_index(i)?;
        if file.is_dir() {
            continue;
        }
        let mut bytes = Vec::new();
        file.read_to_end(&mut bytes)?;
        all.push((file.name().replace('\\', "/"), bytes));
    }
    Ok(all)
}

/// Deterministic zip: fixed timestamps and permissions, entries sorted.
pub fn zip(mut entries: Vec<Entry>, dirs: &[String]) -> Result<Vec<u8>, ExportError> {
    entries.sort_by(|a, b| a.path.cmp(&b.path));
    let mut writer = ZipWriter::new(Cursor::new(Vec::new()));
    let options = SimpleFileOptions::default()
        .last_modified_time(zip::DateTime::default())
        .unix_permissions(0o644);
    for dir in dirs {
        writer.add_directory(dir, options)?;
    }
    for entry in &entries {
        writer.start_file(&entry.path, options)?;
        writer.write_all(&entry.bytes)?;
    }
    Ok(writer.finish()?.into_inner())
}

/// The text of a file, without a UTF-8 BOM.
pub fn text(entry: &Entry) -> Result<&str, ExportError> {
    let text =
        std::str::from_utf8(&entry.bytes).map_err(|_| ExportError::Encoding(entry.path.clone()))?;
    Ok(text.trim_start_matches('\u{feff}'))
}

/// (name, value) of every variable in the workspace table.
pub fn variables(files: &Files) -> Vec<(String, String)> {
    use crate::model::traits::MM4File;
    use crate::model::workspace::variables::WorkspaceVariables;
    let entry = files
        .workspace
        .iter()
        .find(|e| e.path == "WorkspaceVariables.config");
    let parsed = entry.and_then(|e| WorkspaceVariables::from_str(text(e).ok()?).ok());
    let held = parsed.into_iter().flat_map(|t| t.variables.variable);
    held.map(|v| (v.name, v.value)).collect()
}
