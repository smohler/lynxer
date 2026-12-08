use crate::model::traits::MM4File;
use arbitrary::Arbitrary;
use serde::{Deserialize, Deserializer, Serialize};
use std::path::PathBuf;

impl MM4File for CustomScriptDependencies {}

#[derive(Debug, Clone, Serialize, Deserialize, Arbitrary, Default)]
#[serde(rename = "ArrayOfString")]
pub struct CustomScriptDependencies {
    #[serde(
        rename = "@xmlns:xsi",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub xmlns_xsi: Option<String>,
    #[serde(
        rename = "@xmlns:xsd",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub xmlns_xsd: Option<String>,
    #[serde(rename = "string", default)]
    pub dependencies: Vec<DependencyEntry>,
}

#[derive(Debug, Clone, Serialize, Arbitrary, Default)]
#[serde(from = "String", into = "String")]
pub struct DependencyEntry {
    pub path: PathBuf,
    /// Real files list some dependencies as a bare path with no status suffix.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<DependencyStatus>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Arbitrary, Default)]
pub enum DependencyStatus {
    #[default]
    Using,
    // Add other status types if they exist
}

// Implement TryFrom for DependencyEntry
impl TryFrom<String> for DependencyEntry {
    type Error = String; // You can use a custom error type instead of String

    fn try_from(s: String) -> Result<Self, Self::Error> {
        let parts: Vec<&str> = s.split(',').collect();
        let status = match parts.as_slice() {
            [_path] => None,
            [_path, "Using"] => Some(DependencyStatus::Using),
            [_path, other] => return Err(format!("Unknown dependency status: {}", other)),
            _ => return Err(format!("Invalid dependency format: {}", s)),
        };

        Ok(DependencyEntry {
            path: PathBuf::from(parts[0]),
            status,
        })
    }
}
// Implement Deserialize manually
impl<'de> Deserialize<'de> for DependencyEntry {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let s = String::deserialize(deserializer)?;
        DependencyEntry::try_from(s).map_err(serde::de::Error::custom)
    }
}

// Implement conversion to String for DependencyEntry
impl From<DependencyEntry> for String {
    fn from(val: DependencyEntry) -> Self {
        match val.status {
            Some(status) => format!("{},{:?}", val.path.to_string_lossy(), status),
            None => val.path.to_string_lossy().to_string(),
        }
    }
}
