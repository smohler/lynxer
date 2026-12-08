//! `InitializeOrder.xml`: which hardware components initialize, in order.
use crate::model::traits::MM4File;
use arbitrary::Arbitrary;
use serde::{Deserialize, Serialize};

impl MM4File for InitializeOrder {}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, Arbitrary)]
#[serde(rename = "ArrayOfMMInitHardwareItem")]
pub struct InitializeOrder {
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
    #[serde(rename = "MMInitHardwareItem", default)]
    pub items: Vec<InitHardwareItem>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, Arbitrary)]
pub struct InitHardwareItem {
    #[serde(rename = "DeviceName")]
    pub device_name: String,
    #[serde(rename = "DeviceId")]
    pub device_id: String,
    #[serde(rename = "ComponentName")]
    pub component_name: String,
    #[serde(rename = "ComponentId")]
    pub component_id: String,
    #[serde(rename = "Initialize")]
    pub initialize: bool,
}
