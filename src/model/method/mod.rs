//! Method data model for Lynx .met files
//!
//! This module defines the structures for parsing and representing
//! Lynx method files (.met) which contain sequences of commands
//! to be executed by the instrument.

mod command;
mod parameter;
mod parser;
pub mod resource;
mod step;
mod types;
mod writer;

pub use command::MM4Command;
pub use parameter::{
    Parameter, ParameterDictionary, ParameterItem, ParameterItems, ParameterValue, SimpleParameter,
};
pub use parser::parse_method_manual;
pub use resource::{LabwareStack, LabwareStackElem, WorktableResourceMap};
pub use step::{Step, StepProperties, StepSimpleProperty};
pub use types::{
    CollectionProperties, MM4Method, MethodProperties, SimpleProperty, StepItems, StepsCollection,
};
