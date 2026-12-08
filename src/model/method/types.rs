//! Core types for method representation

use super::resource::WorktableResourceMap;
use super::Step;
use crate::model::errors::MM4FileError;
use arbitrary::Arbitrary;
use serde::{Deserialize, Serialize};
use std::fs::File;
use std::io::BufReader;
use std::path::Path;

/// Represents a complete Lynx method file (.met)
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Arbitrary, Default)]
#[serde(rename = "Complex")]
pub struct MM4Method {
    #[serde(rename = "@name")]
    pub name: String,

    #[serde(rename = "@type")]
    pub method_type: String,

    #[serde(rename = "Properties")]
    pub properties: MethodProperties,

    /// The method's `WorktableResourceMaps` collection: which labware sits at
    /// which named worktable location on the source instrument.
    #[serde(default)]
    pub resource_maps: Vec<WorktableResourceMap>,
}

/// Properties of a method
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Arbitrary, Default)]
pub struct MethodProperties {
    #[serde(rename = "Simple", default)]
    pub simple_properties: Vec<SimpleProperty>,

    #[serde(rename = "Collection", default)]
    pub collections: Vec<StepsCollection>,
}

/// A simple property with name and value
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Arbitrary, Default)]
pub struct SimpleProperty {
    #[serde(rename = "@name")]
    pub name: String,

    #[serde(rename = "@value")]
    pub value: String,
}

/// Collection of method steps
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Arbitrary, Default)]
pub struct StepsCollection {
    #[serde(rename = "@name")]
    pub name: String,

    #[serde(rename = "Properties")]
    pub properties: CollectionProperties,

    #[serde(rename = "Items")]
    pub items: StepItems,
}

/// Properties of the steps collection
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Arbitrary, Default)]
pub struct CollectionProperties {
    #[serde(rename = "Simple")]
    pub capacity: SimpleProperty,
}

/// Container for method steps
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Arbitrary, Default)]
pub struct StepItems {
    #[serde(rename = "Complex", default)]
    pub steps: Vec<Step>,
}

impl MM4Method {
    /// Load a method from a file path (similar to MM4File::from_file)
    pub fn from_file<P: AsRef<Path>>(file: P) -> Result<Self, MM4FileError> {
        use super::parse_method_manual;

        let file = File::open(&file)?;
        let reader = BufReader::new(file);

        let method = parse_method_manual(reader).map_err(MM4FileError::Parse)?;

        Ok(method)
    }

    /// Parse a method from a string (similar to MM4File::from_str)
    // Generic over AsRef<str>, so callers pass String or &str; FromStr can't.
    #[allow(clippy::should_implement_trait)]
    pub fn from_str<S: AsRef<str>>(s: S) -> Result<Self, MM4FileError> {
        super::parser::parse_method_str(s.as_ref()).map_err(MM4FileError::Parse)
    }

    /// Get the name of the method
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Get the method type
    pub fn method_type(&self) -> &str {
        &self.method_type
    }
    /// Get all steps in the method
    pub fn steps(&self) -> &[Step] {
        // Return steps from the first Steps collection
        for collection in &self.properties.collections {
            if collection.name == "Steps" {
                return &collection.items.steps;
            }
        }
        // If no Steps collection, return from the first collection
        self.properties
            .collections
            .first()
            .map(|c| c.items.steps.as_slice())
            .unwrap_or(&[])
    }

    /// Get mutable access to steps
    pub fn steps_mut(&mut self) -> &mut Vec<Step> {
        // Check if Steps collection exists
        let has_steps = self
            .properties
            .collections
            .iter()
            .any(|c| c.name == "Steps");

        if !has_steps {
            // If no Steps collection exists, create one
            let new_collection = StepsCollection {
                name: "Steps".to_string(),
                properties: Default::default(),
                items: Default::default(),
            };
            self.properties.collections.push(new_collection);
        }

        // Find and return mutable reference to Steps collection
        for collection in &mut self.properties.collections {
            if collection.name == "Steps" {
                return &mut collection.items.steps;
            }
        }

        unreachable!()
    }

    /// Add a step to the method
    pub fn add_step(&mut self, step: Step) {
        self.steps_mut().push(step);
    }

    /// Find steps by command name
    pub fn find_steps_by_command(&self, command_name: &str) -> Vec<&Step> {
        self.steps()
            .iter()
            .filter(|s| {
                s.command_name()
                    .map(|name| name == command_name)
                    .unwrap_or(false)
            })
            .collect()
    }

    /// Count total steps
    pub fn step_count(&self) -> usize {
        self.steps().len()
    }

    /// Get enabled steps only
    pub fn enabled_steps(&self) -> Vec<&Step> {
        self.steps().iter().filter(|s| s.is_enabled()).collect()
    }

    /// Get a method-level simple property value by name (e.g. "Description").
    pub fn get_property(&self, name: &str) -> Option<&str> {
        self.properties
            .simple_properties
            .iter()
            .find(|prop| prop.name == name)
            .map(|prop| prop.value.as_str())
    }

    /// Tip type names the method references via `tipTypeName` step parameters.
    /// Name-based best effort: the method format carries no tip GUIDs. (The
    /// parenthetical in `Set Tip Type(VVP96)` command names is the tool head,
    /// not a tip type.)
    pub fn referenced_tip_types(&self) -> std::collections::BTreeSet<String> {
        let mut names = std::collections::BTreeSet::new();
        for step in self.steps() {
            if let Some(name) = step.get_parameter("tipTypeName") {
                names.insert(name);
            }
        }
        names.retain(|name| !name.is_empty() && name != "None");
        names
    }
}
