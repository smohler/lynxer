//! Write the chosen edits into the destination workspace folder.
use crate::export::prune::{insert, prune};
use crate::import::bundle::errors::InstallError;
use crate::model::install::Edit;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// Apply `edits` under `root`; returns the files written or deleted. Record edits to
/// one file are made in memory and the file is written once.
pub fn apply(root: &Path, edits: &[Edit]) -> Result<Vec<PathBuf>, InstallError> {
    let mut texts: BTreeMap<String, String> = BTreeMap::new();
    let mut written = Vec::new();
    for edit in edits {
        if let Edit::Write { file, bytes } = edit {
            let path = root.join(file);
            if let Some(dir) = path.parent() {
                std::fs::create_dir_all(dir)?;
            }
            std::fs::write(&path, bytes)?;
            written.push(path);
        } else if let Edit::Delete { file } = edit {
            let path = root.join(file);
            std::fs::remove_file(&path)?;
            written.push(path);
        } else {
            record(root, edit, &mut texts)?;
        }
    }
    for (file, xml) in texts {
        let path = root.join(file);
        std::fs::write(&path, xml)?;
        written.push(path);
    }
    Ok(written)
}

/// Add or replace one record in the in-memory text of its file.
fn record(
    root: &Path,
    edit: &Edit,
    texts: &mut BTreeMap<String, String>,
) -> Result<(), InstallError> {
    let (file, container, record, kept) = match edit {
        Edit::Add {
            file,
            container,
            record,
        } => (file, container, record, load(root, file, texts)?.clone()),
        Edit::Replace {
            file,
            container,
            tag,
            name,
            record,
        } => {
            let xml = load(root, file, texts)?;
            let kept = prune(xml, tag, |n, _| n != name)
                .map_err(|e| InstallError::Xml(file.clone(), e))?;
            (file, container, record, kept)
        }
        Edit::Write { .. } | Edit::Delete { .. } => return Ok(()),
    };
    let new = insert(&kept, container, record)
        .ok_or_else(|| InstallError::MissingFile(file.clone(), container.clone()))?;
    texts.insert(file.clone(), new);
    Ok(())
}

fn load<'a>(
    root: &Path,
    file: &str,
    texts: &'a mut BTreeMap<String, String>,
) -> Result<&'a mut String, InstallError> {
    if !texts.contains_key(file) {
        let path = root.join(file);
        let xml = std::fs::read_to_string(&path)
            .map_err(|_| InstallError::MissingFile(root.display().to_string(), file.to_string()))?;
        texts.insert(file.to_string(), xml);
    }
    Ok(texts.get_mut(file).expect("loaded above"))
}
