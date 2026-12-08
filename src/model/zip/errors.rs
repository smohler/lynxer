//! Error types for zip archive operations.

use crate::model::errors::MM4FileError;

/// Errors that can occur when working with zip archives
#[derive(Debug, thiserror::Error)]
pub enum ZipError {
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),

    #[error("ZIP error: {0}")]
    Zip(#[from] zip::result::ZipError),

    #[error("File not found in archive: {0}")]
    FileNotFound(String),

    #[error("MM4 file error: {0}")]
    MM4File(#[from] MM4FileError),
}
