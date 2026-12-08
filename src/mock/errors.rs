use thiserror::Error;

#[derive(Debug, Error)]
pub enum MockError {
    #[error("unknown --with flag `{0}`")]
    UnknownWith(String),
    #[error("bad --with value `{0}`")]
    BadWith(String),
    #[error("--instruments must be 1..=9, got {0}")]
    Instruments(usize),
    #[error("xml: {0}")]
    Xml(#[from] quick_xml::SeError),
    #[error("zip: {0}")]
    Zip(#[from] zip::result::ZipError),
    #[error(transparent)]
    Io(#[from] std::io::Error),
}
