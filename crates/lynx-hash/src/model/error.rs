use thiserror::Error;

#[derive(Debug, Error)]
pub enum Error {
    #[error("{0}: {1}")]
    Io(String, std::io::Error),
    #[error("{0}: {1}")]
    Zip(String, zip::result::ZipError),
    #[error("{0}: not a folder or a .zip")]
    Input(String),
}
