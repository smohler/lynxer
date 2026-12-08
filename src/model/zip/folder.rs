//! A live workspace folder (what `lynxer mock` writes, and what MM4 keeps
//! under `Workspaces`) read like an export zip: every file under the
//! folder's name, with a sibling `ProgramData/` holding its system labware.
use crate::model::zip::errors::ZipError;
use std::io::{Cursor, Write};
use std::path::Path;
use zip::write::SimpleFileOptions;
use zip::ZipWriter;

/// Every file of `dir` as (`<folder name>/...`, bytes), plus
/// `ProgramData/...` when the folder has a `ProgramData` sibling; sorted.
pub fn entries(dir: &Path) -> Result<Vec<(String, Vec<u8>)>, ZipError> {
    Ok(entries_deferring(dir, &|_| false)?.0)
}

/// Like [`entries`], but a file whose name `defer` picks is not read:
/// its name lands in the second list instead.
pub fn entries_deferring(dir: &Path, defer: &dyn Fn(&str) -> bool) -> Result<Walked, ZipError> {
    let name = dir
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_else(|| "Workspace".to_string());
    let mut walked = (Vec::new(), Vec::new());
    add(&mut walked, dir, &name, defer)?;
    let system = dir.parent().map(|p| p.join("ProgramData"));
    if let Some(system) = system.filter(|p| p.is_dir()) {
        add(&mut walked, &system, "ProgramData", defer)?;
    }
    Ok(walked)
}

/// (name and bytes of each file read, name of each file left on disk).
pub type Walked = (Vec<(String, Vec<u8>)>, Vec<String>);

/// Zip bytes for `dir`, laid out as [`entries`] names its files.
pub fn pack(dir: &Path) -> Result<Vec<u8>, ZipError> {
    let all = entries(dir)?;
    pack_entries(
        all.iter()
            .map(|(name, bytes)| (name.as_str(), bytes.as_slice())),
    )
}

/// Stored (uncompressed) zip bytes holding `entries`: the zip never leaves
/// memory, and deflating a large workspace was a third of an import.
pub fn pack_entries<'a>(
    entries: impl IntoIterator<Item = (&'a str, &'a [u8])>,
) -> Result<Vec<u8>, ZipError> {
    let mut writer = ZipWriter::new(Cursor::new(Vec::new()));
    let stored = zip::CompressionMethod::Stored;
    let options = SimpleFileOptions::default().compression_method(stored);
    for (name, bytes) in entries {
        writer.start_file(name, options)?;
        writer.write_all(bytes)?;
    }
    Ok(writer.finish()?.into_inner())
}

fn add(
    walked: &mut Walked,
    dir: &Path,
    prefix: &str,
    defer: &dyn Fn(&str) -> bool,
) -> Result<(), ZipError> {
    let mut paths: Vec<_> = std::fs::read_dir(dir)?
        .flatten()
        .map(|e| e.path())
        .collect();
    paths.sort();
    for path in paths {
        let name = path.file_name().unwrap_or_default().to_string_lossy();
        let entry = format!("{prefix}/{name}");
        if path.is_dir() {
            add(walked, &path, &entry, defer)?;
        } else if defer(&entry) {
            walked.1.push(entry);
        } else {
            walked.0.push((entry, std::fs::read(&path)?));
        }
    }
    Ok(())
}
