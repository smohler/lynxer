//! Instrument loading utilities that support both file paths and zip archives.

use crate::model::errors::MM4FileError;
use crate::model::workspace::MM4Workspace;
use crate::model::zip::ZipError;
use std::path::Path;

/// Load workspace from either a regular file or zip archive
pub fn load_workspace<P: AsRef<Path>>(path: P) -> Result<MM4Workspace, LoaderError> {
    let path = path.as_ref();

    if is_zip_file(path) {
        load_workspace_from_zip(path)
    } else {
        load_workspace_from_file(path)
    }
}

/// Check if a path points to a zip file
fn is_zip_file(path: &Path) -> bool {
    path.extension()
        .and_then(|ext| ext.to_str())
        .map(|ext| ext.eq_ignore_ascii_case("zip"))
        .unwrap_or(false)
}

/// Load workspace from zip archive
fn load_workspace_from_zip(path: &Path) -> Result<MM4Workspace, LoaderError> {
    crate::model::zip::load_workspace_from_zip(path).map_err(LoaderError::Zip)
}

/// Load workspace from regular file
fn load_workspace_from_file(path: &Path) -> Result<MM4Workspace, LoaderError> {
    use crate::model::traits::MM4File;
    MM4Workspace::from_file(path).map_err(LoaderError::MM4File)
}

/// Errors that can occur during loading
#[derive(Debug, thiserror::Error)]
pub enum LoaderError {
    #[error("MM4 file error: {0}")]
    MM4File(#[from] MM4FileError),

    #[error("Zip error: {0}")]
    Zip(#[from] ZipError),
}
