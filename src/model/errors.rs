// src/model/errors.rs
use quick_xml::de::DeError;
use std::error::Error as StdError;
use std::fmt;

#[derive(Debug)]
pub enum MM4FileError {
    Serde(DeError), // Changed from serde_xml_rs::Error to DeError
    SerdeXmlRs(serde_xml_rs::Error),
    Io(std::io::Error),
    Deserialization(String),
    Parse(String),
}

impl fmt::Display for MM4FileError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            MM4FileError::Serde(e) => write!(f, "Serialization error: {}", e),
            MM4FileError::SerdeXmlRs(e) => write!(f, "XML Serialization error: {}", e),
            MM4FileError::Io(e) => write!(f, "IO error: {}", e),
            MM4FileError::Deserialization(s) => write!(f, "Deserialization error: {}", s),
            MM4FileError::Parse(s) => write!(f, "Parse error: {}", s),
        }
    }
}

impl StdError for MM4FileError {}

impl From<DeError> for MM4FileError {
    fn from(err: DeError) -> Self {
        MM4FileError::Serde(err)
    }
}

impl From<serde_xml_rs::Error> for MM4FileError {
    fn from(err: serde_xml_rs::Error) -> Self {
        MM4FileError::SerdeXmlRs(err)
    }
}

impl From<std::io::Error> for MM4FileError {
    fn from(err: std::io::Error) -> Self {
        MM4FileError::Io(err)
    }
}
