//src/model/tips.rs
use crate::model::traits::MM4File;
use crate::model::user::plate::Plate;
use arbitrary::Arbitrary;
use serde::{Deserialize, Serialize};

impl MM4File for TipboxCollection {}
impl MM4File for TipCollection {}

#[derive(Debug, Clone, Serialize, Deserialize, Arbitrary, Default)]
#[serde(rename = "ArrayOfMMLabware")]
pub struct TipboxCollection {
    #[serde(
        rename = "@xmlns:version",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub version: Option<String>,
    #[serde(rename = "MMLabware", skip_serializing_if = "Option::is_none")]
    pub tipboxes: Option<Vec<Tipbox>>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Arbitrary, Default)]
#[serde(rename = "ArrayOfMMTipType")]
pub struct TipCollection {
    #[serde(
        rename = "@xmlns:version",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub version: Option<String>,
    #[serde(rename = "MMTipType", skip_serializing_if = "Option::is_none")]
    pub tips: Option<Vec<Tip>>,
}

/// Tipbox definitions share the `MMLabware` record shape with plates.
pub type Tipbox = Plate;

/// Tip Definition:
#[derive(Debug, Clone, Serialize, Deserialize, Arbitrary, Default, PartialEq)]
pub struct Tip {
    // Definition of the MMTipType item in the XML file
    #[serde(rename = "Id")]
    pub id: String,
    #[serde(rename = "Name")]
    pub name: String,
    #[serde(rename = "ReadOnly")]
    pub read_only: bool,
    #[serde(rename = "Display")]
    pub display: bool,
    #[serde(rename = "Volume")]
    pub volume: f64,
    #[serde(rename = "Length")]
    pub length: f64,
    #[serde(rename = "OrificeDiameter")]
    pub orifice_diameter: f64,
    #[serde(rename = "EquationA", default, skip_serializing_if = "Option::is_none")]
    pub equation_a: Option<f64>,
    #[serde(rename = "EquationB", default, skip_serializing_if = "Option::is_none")]
    pub equation_b: Option<f64>,
    #[serde(
        rename = "EquationMinimum",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub equation_minimum: Option<f64>,
    #[serde(
        rename = "EquationMaximum",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub equation_maximum: Option<f64>,
    #[serde(rename = "LoadingDepths", skip_serializing_if = "Option::is_none")]
    pub loading_depths: Option<String>,
    #[serde(
        rename = "HPCorrectionDataTable",
        skip_serializing_if = "Option::is_none"
    )]
    pub hp_correction_data_table: Option<String>,
    #[serde(rename = "PartNumber", skip_serializing_if = "Option::is_none")]
    pub part_number: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Arbitrary, Default)]
pub struct LoadingDepthTable {
    #[serde(rename = "L")]
    pub l: f64,
    #[serde(rename = "LV")]
    pub lv: f64,
}

impl std::fmt::Display for LoadingDepthTable {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "L;{},LV;{}", self.l, self.lv)
    }
}

impl From<&str> for LoadingDepthTable {
    fn from(s: &str) -> Self {
        let mut l = 0.0;
        let mut lv = 0.0;
        for part in s.split(',') {
            let parts: Vec<&str> = part.split(';').collect();
            if parts.len() != 2 {
                continue;
            }
            match parts[0] {
                "L" => l = parts[1].parse().unwrap_or(0.0),
                "LV" => lv = parts[1].parse().unwrap_or(0.0),
                _ => {}
            }
        }
        LoadingDepthTable { l, lv }
    }
}
//HP Correction Table is a calibration table seperated by ';' for each row and ',' for each 3
#[derive(Debug, Clone, Serialize, Deserialize, Arbitrary, Default)]
pub struct HPCorrectionTable {
    header: f64,
    data: Vec<(f64, f64)>,
}

impl std::fmt::Display for HPCorrectionTable {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let mut result = String::new();
        result.push_str(&self.header.to_string());
        for (i, (v1, v2)) in self.data.iter().enumerate() {
            if i == 0 {
                result.push(';');
            } else {
                result.push(',');
            }
            result.push_str(&v1.to_string());
            result.push(',');
            result.push_str(&v2.to_string());
        }
        f.write_str(&result)
    }
}
#[test]
fn test_loading_depth_table_to_string() {
    let table = LoadingDepthTable { l: 10.0, lv: 10.0 };
    assert_eq!(table.to_string(), "L;10,LV;10");
}

#[test]
fn test_hp_correction_table_to_string() {
    let table = HPCorrectionTable {
        header: 1000.0,
        data: vec![
            (0.0, 0.0),
            (2.0, 0.49),
            (5.0, 0.51),
            (10.0, 0.54),
            (20.0, 0.82),
            (35.0, 0.59),
            (50.0, 0.09),
            (75.0, 0.0),
            (300.0, 0.0),
        ],
    };
    assert_eq!(
        table.to_string(),
        "1000;0,0,2,0.49,5,0.51,10,0.54,20,0.82,35,0.59,50,0.09,75,0,300,0"
    );
}
