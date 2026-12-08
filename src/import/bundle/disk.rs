//! The destination's methods, read from disk only when something needs
//! one: most imports touch a handful of a large workspace's methods.
use super::is_met;
use crate::model::install::Side;

/// Every method path of `side`, read in or left on disk.
pub fn methods(side: &Side) -> Vec<String> {
    let read = side.files.workspace.iter().map(|e| &e.path);
    let read = read.filter(|p| is_met(p)).cloned();
    let left = side
        .files
        .deferred
        .iter()
        .flat_map(|d| d.paths.iter().cloned());
    read.chain(left).collect()
}

/// The bytes of the file at `path` (any case), read in or from disk.
pub fn bytes(side: &Side, path: &str) -> Option<Vec<u8>> {
    let want = path.to_lowercase();
    let files = &side.files;
    if let Some(entry) = files
        .workspace
        .iter()
        .find(|e| e.path.to_lowercase() == want)
    {
        return Some(entry.bytes.clone());
    }
    let deferred = files.deferred.as_ref()?;
    let found = deferred.paths.iter().find(|p| p.to_lowercase() == want)?;
    std::fs::read(deferred.dir.join(found)).ok()
}
