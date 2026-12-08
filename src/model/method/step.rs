//! Method step definitions

use super::command::MM4Command;
use super::parameter::ParameterDictionary;
use arbitrary::Arbitrary;
use serde::{Deserialize, Serialize};
use std::str::FromStr;
use uuid::Uuid;

/// Represents a single method step/command
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Arbitrary)]
pub struct Step {
    #[serde(rename = "Properties")]
    pub properties: StepProperties,
}

/// Properties of a method step
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Arbitrary, Default)]
pub struct StepProperties {
    #[serde(rename = "Simple", default)]
    pub simple_properties: Vec<StepSimpleProperty>,

    #[serde(rename = "Dictionary", skip_serializing_if = "Option::is_none")]
    pub parameters: Option<ParameterDictionary>,
}

/// Simple property within a step
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Arbitrary)]
pub struct StepSimpleProperty {
    #[serde(rename = "@name")]
    pub name: String,

    #[serde(rename = "@value")]
    pub value: String,
}

impl Step {
    /// Get the device ID for this step
    pub fn device_id(&self) -> Option<Uuid> {
        self.get_simple_property("DeviceId")?.parse::<Uuid>().ok()
    }

    /// Get the command ID for this step
    pub fn command_id(&self) -> Option<Uuid> {
        self.get_simple_property("CommandId")?.parse::<Uuid>().ok()
    }

    /// Get the command name for this step
    pub fn command_name(&self) -> Option<String> {
        self.get_simple_property("CommandName")
    }

    /// Get the command as an MM4Command enum
    pub fn command(&self) -> Option<MM4Command> {
        let name = self.command_name()?;
        MM4Command::from_str(&name).ok()
    }

    /// Check if this step is enabled
    pub fn is_enabled(&self) -> bool {
        self.get_simple_property("Enabled")
            .and_then(|s| s.parse::<bool>().ok())
            .unwrap_or(false)
    }

    /// Get the estimated time for this step
    pub fn estimate_time(&self) -> Option<i32> {
        self.get_simple_property("EstimateTime")?
            .parse::<i32>()
            .ok()
    }

    /// Get a simple property value by name
    fn get_simple_property(&self, name: &str) -> Option<String> {
        self.properties
            .simple_properties
            .iter()
            .find(|prop| prop.name == name)
            .map(|prop| prop.value.clone())
    }

    /// Get a parameter value from the parameters dictionary
    pub fn get_parameter(&self, name: &str) -> Option<String> {
        self.properties.parameters.as_ref()?.get_string(name)
    }

    /// Get a parameter as boolean
    pub fn get_parameter_bool(&self, name: &str) -> Option<bool> {
        self.properties.parameters.as_ref()?.get_bool(name)
    }

    /// Get a parameter as integer
    pub fn get_parameter_int(&self, name: &str) -> Option<i32> {
        self.properties.parameters.as_ref()?.get_int(name)
    }
}

impl Default for Step {
    fn default() -> Self {
        Self {
            properties: StepProperties {
                simple_properties: Vec::new(),
                parameters: None,
            },
        }
    }
}
