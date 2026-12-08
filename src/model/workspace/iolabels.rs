use crate::model::traits::MM4File;
use arbitrary::Arbitrary;
use serde::{Deserialize, Serialize};

impl MM4File for IoLabels {}

#[derive(Debug, Clone, Serialize, Deserialize, Arbitrary, Default)]
#[serde(rename = "ArrayOfString")]
pub struct IoLabels {
    #[serde(rename = "string", default)]
    pub labels: Vec<IoLabel>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Arbitrary, Default)]
#[serde(from = "String", into = "String")]
pub struct IoLabel {
    pub path: String,
    pub name: String,
}

// Convert from string format "OUTPUT.Lynx.Head Motor.0|CoreLock"
impl From<String> for IoLabel {
    fn from(s: String) -> Self {
        let parts: Vec<&str> = s.split('|').collect();
        if parts.len() != 2 {
            IoLabel {
                path: s,
                name: String::new(),
            }
        } else {
            IoLabel {
                path: parts[0].to_string(),
                name: parts[1].to_string(),
            }
        }
    }
}

// Convert back to string format
impl From<IoLabel> for String {
    fn from(val: IoLabel) -> Self {
        format!("{}|{}", val.path, val.name)
    }
}
