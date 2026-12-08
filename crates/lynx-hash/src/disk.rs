//! Inputs read whole (a workspace folder or an export zip) and outputs
//! written in the same form. Zips are written with fixed times, so one
//! salt and one input always give the same bytes.
use crate::model::{Entry, Error, Tree};
use std::io::{Cursor, Read, Write};
use std::path::Path;
use zip::write::SimpleFileOptions;

/// Every file under `path`.
pub fn read(path: &Path) -> Result<Tree, Error> {
    let shown = path.display().to_string();
    let name = path.file_name().map(|n| n.to_string_lossy().to_string());
    let name = name.ok_or_else(|| Error::Input(shown.clone()))?;
    let mut tree = Tree {
        name,
        zipped: !path.is_dir(),
        entries: Vec::new(),
    };
    if path.is_dir() {
        folder(path, "", &mut tree.entries)?;
    } else {
        let bytes = std::fs::read(path).map_err(|e| Error::Io(shown.clone(), e))?;
        unzip(&bytes, &mut tree.entries).map_err(|e| Error::Zip(shown, e))?;
    }
    tree.entries.sort_by(|a, b| a.path.cmp(&b.path));
    Ok(tree)
}

fn folder(dir: &Path, prefix: &str, out: &mut Vec<Entry>) -> Result<(), Error> {
    let io = |e| Error::Io(dir.display().to_string(), e);
    for item in std::fs::read_dir(dir).map_err(io)? {
        let item = item.map_err(io)?;
        let path = format!("{prefix}{}", item.file_name().to_string_lossy());
        if item.path().is_dir() {
            folder(&item.path(), &format!("{path}/"), out)?;
        } else {
            let bytes = std::fs::read(item.path()).map_err(io)?;
            out.push(Entry { path, bytes });
        }
    }
    Ok(())
}

fn unzip(bytes: &[u8], out: &mut Vec<Entry>) -> Result<(), zip::result::ZipError> {
    let mut archive = zip::ZipArchive::new(Cursor::new(bytes))?;
    for i in 0..archive.len() {
        let mut file = archive.by_index(i)?;
        if file.is_dir() {
            continue;
        }
        let mut bytes = Vec::new();
        file.read_to_end(&mut bytes)?;
        let path = file.name().replace('\\', "/");
        out.push(Entry { path, bytes });
    }
    Ok(())
}

/// `tree` written into `dir`, as a zip when it came as one.
pub fn write(tree: &Tree, dir: &Path) -> Result<std::path::PathBuf, Error> {
    let at = dir.join(&tree.name);
    let shown = at.display().to_string();
    let io = |e| Error::Io(shown.clone(), e);
    if !tree.zipped {
        for entry in &tree.entries {
            let path = at.join(&entry.path);
            if let Some(parent) = path.parent() {
                std::fs::create_dir_all(parent).map_err(io)?;
            }
            std::fs::write(&path, &entry.bytes).map_err(io)?;
        }
        return Ok(at);
    }
    let bytes = zipped(tree).map_err(|e| Error::Zip(shown.clone(), e))?;
    std::fs::create_dir_all(dir).map_err(io)?;
    std::fs::write(&at, bytes).map_err(io)?;
    Ok(at)
}

fn zipped(tree: &Tree) -> Result<Vec<u8>, zip::result::ZipError> {
    let mut out = zip::ZipWriter::new(Cursor::new(Vec::new()));
    let options = SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Deflated)
        .last_modified_time(zip::DateTime::default());
    for entry in &tree.entries {
        out.start_file(entry.path.as_str(), options)?;
        out.write_all(&entry.bytes)?;
    }
    Ok(out.finish()?.into_inner())
}
