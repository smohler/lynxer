use crate::model::traits::MM4File;
use arbitrary::Arbitrary;
use serde::{Deserialize, Serialize};

impl MM4File for PipetteSchemeCollection {}

#[derive(Debug, Clone, Serialize, Deserialize, Arbitrary, Default)]
#[serde(rename = "ArrayOfMMPipetteScheme")]
pub struct PipetteSchemeCollection {
    #[serde(
        rename = "@xmlns:version",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub version: Option<String>,
    #[serde(rename = "MMPipetteScheme", default)]
    pub schemes: Vec<PipetteScheme>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Arbitrary, Default, PartialEq)]
pub struct PipetteScheme {
    #[serde(rename = "Id")]
    pub id: String,
    #[serde(rename = "Name")]
    pub name: String,
    #[serde(rename = "ReadOnly")]
    pub read_only: bool,
    #[serde(rename = "Display")]
    pub display: bool,
    #[serde(rename = "Acceleration")]
    pub acceleration: f64,
    #[serde(rename = "Deceleration")]
    pub deceleration: f64,
    #[serde(rename = "Flowrate")]
    pub flowrate: f64,
    #[serde(rename = "Cutoff")]
    pub cutoff: f64,
    #[serde(rename = "CalibrationM")]
    pub calibration_m: f64,
    #[serde(rename = "CalibrationX")]
    pub calibration_x: f64,
    #[serde(rename = "CalibrationX2")]
    pub calibration_x2: f64,
    #[serde(rename = "UseCalibrationCurve")]
    pub use_calibration_curve: bool,
    #[serde(rename = "PreDelay")]
    pub pre_delay: f64,
    #[serde(rename = "PostDelay")]
    pub post_delay: f64,
}
