//! Parameter types for method commands

use arbitrary::Arbitrary;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Represents a parameter value with type information
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Arbitrary)]
pub struct Parameter {
    #[serde(rename = "@name")]
    pub name: String,

    #[serde(rename = "@type", skip_serializing_if = "Option::is_none")]
    pub param_type: Option<String>,

    #[serde(rename = "@value", skip_serializing_if = "Option::is_none")]
    pub value: Option<String>,
}

/// Represents different parameter value types
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Arbitrary)]
#[serde(untagged)]
pub enum ParameterValue {
    String(String),
    Integer(i32),
    Double(f64),
    Boolean(bool),
    Guid(Uuid),
    Null,
}

/// Container for method parameters
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Arbitrary, Default)]
pub struct ParameterDictionary {
    #[serde(rename = "Items")]
    pub items: ParameterItems,
}

/// Items collection for parameters
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Arbitrary, Default)]
pub struct ParameterItems {
    #[serde(rename = "Item", default)]
    pub items: Vec<ParameterItem>,
}

/// Individual parameter item
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Arbitrary, Default)]
pub struct ParameterItem {
    #[serde(rename = "Simple")]
    pub simple: Vec<SimpleParameter>,
}

/// Simple parameter with value and type
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Arbitrary)]
pub struct SimpleParameter {
    #[serde(rename = "@value")]
    pub value: String,

    #[serde(rename = "@type", skip_serializing_if = "Option::is_none")]
    pub param_type: Option<String>,

    /// The value slot held `<Null />` (a .NET null, e.g. an unset `GotoLabel`).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub is_null: bool,
}

impl ParameterDictionary {
    /// Get parameter value by name
    pub fn get_parameter(&self, name: &str) -> Option<&ParameterItem> {
        self.items.items.iter().find(|item| {
            // Each item has two Simple elements: first is the key, second is the value
            if let Some(key_simple) = item.simple.first() {
                key_simple.value == name
            } else {
                false
            }
        })
    }

    /// Get parameter value as string
    pub fn get_string(&self, name: &str) -> Option<String> {
        let item = self.get_parameter(name)?;
        // Second Simple element contains the actual value
        item.simple.get(1).map(|s| s.value.clone())
    }

    /// Get parameter value as boolean
    pub fn get_bool(&self, name: &str) -> Option<bool> {
        self.get_string(name)?.parse::<bool>().ok()
    }

    /// Get parameter value as integer
    pub fn get_int(&self, name: &str) -> Option<i32> {
        self.get_string(name)?.parse::<i32>().ok()
    }
}
