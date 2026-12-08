//src/model/plate.rs
use crate::model::traits::MM4File;
use arbitrary::Arbitrary;
use serde::{Deserialize, Serialize};

impl MM4File for Plates {}

#[derive(Debug, Clone, Default, Serialize, Deserialize, Arbitrary, PartialEq)]
#[serde(rename = "ArrayOfMMLabware")]
pub struct Plates {
    #[serde(
        rename = "@xmlns:version",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub version: Option<String>,
    #[serde(rename = "MMLabware", skip_serializing_if = "Option::is_none")]
    pub plates: Option<Vec<Plate>>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, Arbitrary, PartialEq)]
#[serde(rename = "MMLabware")]
pub struct Plate {
    #[serde(rename = "Id")]
    pub id: String,
    #[serde(rename = "Name")]
    pub name: String,
    #[serde(rename = "ReadOnly")]
    pub read_only: bool,
    #[serde(rename = "Display")]
    pub display: bool,
    #[serde(rename = "Manufacturer")]
    pub manufacturer: String,
    #[serde(
        rename = "PartNumber",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub part_number: Option<String>,
    #[serde(rename = "Notes", default, skip_serializing_if = "Option::is_none")]
    pub notes: Option<String>,
    #[serde(rename = "Color")]
    pub color: String,
    #[serde(rename = "WellColor", default, skip_serializing_if = "Option::is_none")]
    pub well_color: Option<String>,
    #[serde(rename = "Rows")]
    pub rows: u32,
    #[serde(rename = "Cols")]
    pub cols: u32,
    #[serde(rename = "Height")]
    pub height: f64,
    #[serde(rename = "Length")]
    pub length: f64,
    #[serde(rename = "Width")]
    pub width: f64,
    #[serde(rename = "WellDepth")]
    pub well_depth: f64,
    #[serde(rename = "WellRowSpacing")]
    pub well_row_spacing: f64,
    #[serde(rename = "WellColSpacing")]
    pub well_col_spacing: f64,
    #[serde(rename = "PipetteToA01CenterRowOffset")]
    pub pipette_to_a01_center_row_offset: f64,
    #[serde(rename = "PipetteToA01CenterColOffset")]
    pub pipette_to_a01_center_col_offset: f64,
    #[serde(
        rename = "PipetteToA01CenterRowOffset4_5",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub pipette_to_a01_center_row_offset4_5: Option<f64>,
    #[serde(
        rename = "PipetteToA01CenterColOffset4_5",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub pipette_to_a01_center_col_offset4_5: Option<f64>,
    #[serde(
        rename = "PipetteToA01CenterRowOffset18",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub pipette_to_a01_center_row_offset18: Option<f64>,
    #[serde(
        rename = "PipetteToA01CenterColOffset18",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub pipette_to_a01_center_col_offset18: Option<f64>,
    #[serde(rename = "A01CenterRowOffset")]
    pub a01_center_row_offset: f64,
    #[serde(rename = "A01CenterColOffset")]
    pub a01_center_col_offset: f64,
    #[serde(rename = "ZClear")]
    pub z_clear: f64,
    #[serde(rename = "ZTipTouch")]
    pub z_tip_touch: f64,
    #[serde(rename = "WellIsCircular")]
    pub well_is_circular: bool,
    #[serde(
        rename = "GripperZOffset",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub gripper_z_offset: Option<f64>,
    #[serde(rename = "WellWidth")]
    pub well_width: f64,
    #[serde(rename = "WellLength")]
    pub well_length: f64,
    #[serde(rename = "WellWidthBottom")]
    pub well_width_bottom: f64,
    #[serde(rename = "WellLengthBottom")]
    pub well_length_bottom: f64,
    #[serde(rename = "StackHeight")]
    pub stack_height: f64,
    #[serde(rename = "Category")]
    pub category: String,
    #[serde(rename = "TipType", default, skip_serializing_if = "Option::is_none")]
    pub tip_type: Option<String>,
    #[serde(rename = "TipTypeId", default, skip_serializing_if = "Option::is_none")]
    pub tip_type_id: Option<String>,
    #[serde(rename = "TaperCode")]
    pub taper_code: String,
    #[serde(rename = "TaperHeight")]
    pub taper_height: f64,
    #[serde(rename = "SquareAreaAdjust")]
    pub square_area_adjust: f64,
    #[serde(
        rename = "VolumeDataTable",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub volume_data_table: Option<String>,
    #[serde(rename = "LidHeight", default, skip_serializing_if = "Option::is_none")]
    pub lid_height: Option<f64>,
    #[serde(rename = "LidBottom", default, skip_serializing_if = "Option::is_none")]
    pub lid_bottom: Option<f64>,
    #[serde(
        rename = "FlangeHeight",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub flange_height: Option<f64>,
    #[serde(
        rename = "LidZOffset",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub lid_z_offset: Option<f64>,
}
