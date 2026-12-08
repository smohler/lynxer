use crate::export::ExportError;
use crate::model::errors::MM4FileError;
use crate::model::zip::ZipError;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum InstallError {
    #[error("{0} is not a workspace folder: lynxer installs into live workspaces only")]
    NotAFolder(String),
    #[error("'{0}' has no {1} to add records to")]
    MissingFile(String, String),
    #[error(".lynxer/receipt.toml: {0}")]
    Receipt(String),
    #[error("xml in {0}: {1}")]
    Xml(String, quick_xml::Error),
    #[error(transparent)]
    Export(#[from] ExportError),
    #[error(transparent)]
    Archive(#[from] ZipError),
    #[error("method: {0}")]
    Method(#[from] MM4FileError),
    #[error(transparent)]
    Io(#[from] std::io::Error),
}
