//! `WorkspaceRecentFiles.config`: recently opened method file names.
use crate::model::traits::MM4File;
use arbitrary::Arbitrary;
use serde::{Deserialize, Serialize};

impl MM4File for RecentFiles {}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, Arbitrary)]
#[serde(rename = "ArrayOfString")]
pub struct RecentFiles {
    #[serde(rename = "string", default)]
    pub files: Vec<String>,
}
