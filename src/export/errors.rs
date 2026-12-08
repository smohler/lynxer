use crate::model::errors::MM4FileError;
use crate::model::zip::ZipError;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum ExportError {
    #[error("method '{0}' not found under Methods/ in {1}")]
    MethodNotFound(String, String),
    #[error("method '{0}' matches several methods in {1}: {2}")]
    MethodAmbiguous(String, String, String),
    #[error("instrument '{0}' not found: not a workspace path or an alias")]
    InstrumentNotFound(String),
    #[error("export blocked: {}", .0.join("; "))]
    Blocking(Vec<String>),
    #[error("no Workspace.config found in {0}")]
    NoWorkspace(String),
    #[error("{0} is not UTF-8")]
    Encoding(String),
    #[error("manifest.toml: {0}")]
    Manifest(String),
    #[error("xml in {0}: {1}")]
    Xml(String, quick_xml::Error),
    #[error(transparent)]
    Archive(#[from] ZipError),
    #[error("zip: {0}")]
    Zip(#[from] zip::result::ZipError),
    #[error("method: {0}")]
    Method(#[from] MM4FileError),
    #[error(transparent)]
    Io(#[from] std::io::Error),
}
