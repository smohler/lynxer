use crate::model::traits::MM4File;
use arbitrary::Arbitrary;
use serde::{Deserialize, Serialize};

impl MM4File for Worktable {}
impl MM4File for ToolFilter {}

#[derive(Debug, Clone, Default, Serialize, Deserialize, Arbitrary)]
pub struct MMLocationToolFilter {
    #[serde(rename = "Name")]
    pub name: String,
    #[serde(rename = "BlockedToolNames")]
    pub blocked_tool_names: Vec<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, Arbitrary)]
#[serde(rename = "ArrayOfMMLocationToolFilter")]
pub struct ToolFilter {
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
    #[serde(rename = "MMLocationToolFilter", default)]
    pub filters: Vec<MMLocationToolFilter>,
}

/// Represents a position on the worktable
#[derive(Debug, Clone, Default, Serialize, Deserialize, Arbitrary)]
pub struct MMLocation {
    /// Name/identifier of the location
    #[serde(rename = "Name")]
    pub name: String,

    /// X coordinate position in millimeters
    #[serde(rename = "XPos")]
    pub x_pos: f64,

    /// Y coordinate position in millimeters
    #[serde(rename = "YPos")]
    pub y_pos: f64,

    /// Z coordinate position in millimeters
    #[serde(rename = "ZPos")]
    pub z_pos: f64,

    /// Length of the location in millimeters
    #[serde(rename = "Length")]
    pub length: f64,

    /// Width of the location in millimeters
    #[serde(rename = "Width")]
    pub width: f64,

    /// Indicates if this location is a waste location
    #[serde(rename = "IsWaste")]
    pub is_waste: bool,

    /// Height of waste container in millimeters
    #[serde(rename = "WasteHeight")]
    pub waste_height: f64,

    /// Name of the waste container (optional)
    #[serde(rename = "WasteName", skip_serializing_if = "Option::is_none")]
    pub waste_name: Option<String>,

    /// Extra Z clearance for this location in millimeters (newer exports only)
    #[serde(
        rename = "ZClearance",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub z_clearance: Option<f64>,

    /// Cross-worktable link marker (dual-worktable exports only)
    #[serde(
        rename = "LinkedLocation",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub linked_location: Option<String>,
}

/// Container for the worktable configuration
#[derive(Debug, Clone, Default, Serialize, Deserialize, Arbitrary)]
#[serde(rename = "ArrayOfMMLocation")]
pub struct Worktable {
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
    #[serde(rename = "MMLocation", default)]
    pub locations: Vec<MMLocation>,
    #[serde(rename = "ToolFilter", skip_serializing_if = "Option::is_none")]
    pub tool_filter: Option<ToolFilter>,
}

impl Worktable {
    /// All named locations on this worktable.
    pub fn locations(&self) -> &[MMLocation] {
        &self.locations
    }

    /// Look up a location by its name.
    pub fn location(&self, name: &str) -> Option<&MMLocation> {
        self.locations.iter().find(|loc| loc.name == name)
    }
}

/// Which worktable variant a config file describes.
///
/// Dual-worktable instruments (LM1800) carry Left, Right, and a merged
/// Complete worktable; single-worktable instruments only carry Left.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum WorktableKind {
    Left,
    Right,
    Complete,
}

impl WorktableKind {
    pub fn as_str(&self) -> &'static str {
        match self {
            WorktableKind::Left => "Left",
            WorktableKind::Right => "Right",
            WorktableKind::Complete => "Complete",
        }
    }

    /// Classify a zip entry name like `LM100/Configuration/Lynx.Left.Worktable.config`.
    pub fn from_entry_name(name: &str) -> Option<Self> {
        if name.contains(".Left.") {
            Some(WorktableKind::Left)
        } else if name.contains(".Right.") {
            Some(WorktableKind::Right)
        } else if name.contains(".Complete.") {
            Some(WorktableKind::Complete)
        } else {
            None
        }
    }

    /// Parse the `WorktableName` value a method's resource map declares: an
    /// arm's worktable. `Complete` is a merged view no method binds.
    pub fn from_name(name: &str) -> Option<Self> {
        match name {
            "Left" => Some(WorktableKind::Left),
            "Right" => Some(WorktableKind::Right),
            _ => None,
        }
    }
}
