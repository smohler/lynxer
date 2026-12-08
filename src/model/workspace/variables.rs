use crate::model::traits::MM4File;
use arbitrary::Arbitrary;
use serde::{Deserialize, Serialize};

impl MM4File for WorkspaceVariables {}

#[derive(Debug, Clone, Serialize, Deserialize, Arbitrary, Default)]
#[serde(rename = "Workspace")]
pub struct WorkspaceVariables {
    #[serde(rename = "Variables")]
    pub variables: Variables,
}

#[derive(Debug, Clone, Serialize, Deserialize, Arbitrary, Default)]
pub struct Variables {
    #[serde(rename = "Variable")]
    pub variable: Vec<Variable>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Arbitrary, Default)]
pub struct Variable {
    #[serde(rename = "Name")]
    pub name: String,
    #[serde(rename = "Value")]
    pub value: String,
}
