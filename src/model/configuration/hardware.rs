use crate::model::traits::MM4File;
use arbitrary::Arbitrary;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

impl MM4File for Hardware {}
impl MM4File for TipLoadingDepths {}

#[derive(Debug, Clone, Default, Serialize, Deserialize, Arbitrary)]
pub struct HardwareComment {
    #[serde(rename = "@comment", default)]
    pub comment: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, Arbitrary)]
pub struct HardwareValue {
    #[serde(rename = "@comment", default)]
    pub comment: String,
    #[serde(rename = "$value")]
    pub content: String,
}

/// One hardware component as a flat `tag -> text` record.
///
/// Components are polymorphic on their `Type` (an SV and a VVP `PipetteTool`
/// share a dozen fields and differ in thirty), so a typed struct per kind
/// either drops data or grows a field per variant. Every fixture component
/// is flat text, and nothing reads these fields yet, so a map is lossless.
// ponytail: BTreeMap alphabetizes fields on write; .NET XmlSerializer is
// order-insensitive. Switch to an ordered map if byte-faithful output matters.
pub type Component = BTreeMap<String, String>;

/// `Configuration/Lynx.config`: the instrument's hardware component list.
#[derive(Debug, Clone, Default, Serialize, Deserialize, Arbitrary)]
#[serde(rename = "DynamicDevices.Components")]
pub struct Hardware {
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
    #[serde(rename = "_ConfigDir")]
    pub config_dir: String,
    #[serde(rename = "Custom1", skip_serializing_if = "Option::is_none")]
    pub device_comment: Option<HardwareComment>,
    #[serde(rename = "Custom2", skip_serializing_if = "Option::is_none")]
    pub device_value: Option<HardwareValue>,
    // Components interleave in real files (Axis, PipetteTool, Axis, ...);
    // quick-xml's `overlapped-lists` feature collects them per name.
    #[serde(rename = "GantryRobotArm", default)]
    pub gantry_robot_arms: Vec<Component>,
    #[serde(rename = "Axis", default)]
    pub axes: Vec<Component>,
    #[serde(rename = "PipetteTool", default)]
    pub pipette_tools: Vec<Component>,
    #[serde(rename = "Gripper", default)]
    pub grippers: Vec<Component>,
    #[serde(
        rename = "BarcodeReader",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub barcode_reader: Option<Component>,
    #[serde(rename = "IOBoard", default, skip_serializing_if = "Option::is_none")]
    pub io_board: Option<Component>,
    #[serde(rename = "LightTower")]
    pub light_tower: Component,
    #[serde(rename = "CustomComponents", skip_serializing_if = "Option::is_none")]
    pub custom_components: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, Arbitrary, PartialEq)]
#[serde(rename = "ArrayOfMMPipettorTipLoadingDepth")]
pub struct TipLoadingDepths {
    #[serde(
        rename = "@xmlns:version",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub version: Option<String>,
    #[serde(
        rename = "MMPipettorTipLoadingDepth",
        skip_serializing_if = "Option::is_none"
    )]
    pub tip_load_depths: Option<Vec<LoadingDepth>>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, Arbitrary, PartialEq)]
#[serde(rename = "MMPipettorTipLoadingDepth")]
pub struct LoadingDepth {
    #[serde(rename = "Name")]
    pub name: String,
    #[serde(rename = "Id", default)]
    pub id: String,
    #[serde(rename = "LoadDepth")]
    pub load_depth: f64,
}
