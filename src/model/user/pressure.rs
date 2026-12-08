use crate::model::traits::MM4File;
use arbitrary::Arbitrary;
use serde::{Deserialize, Serialize};

impl MM4File for VVPPressureCollection {}

#[derive(Debug, Clone, Default, Serialize, Deserialize, Arbitrary)]
#[serde(rename = "ArrayOfMMPipettePressure")]
pub struct VVPPressureCollection {
    #[serde(
        rename = "@xmlns:version",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub version: Option<String>,
    #[serde(rename = "MMPipettePressure", default)]
    pub pressures: Vec<PipettePressure>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, Arbitrary, PartialEq)]
pub struct PipettePressure {
    #[serde(rename = "Id")]
    pub id: String,
    #[serde(rename = "Name")]
    pub name: String,
    #[serde(rename = "ReadOnly")]
    pub read_only: bool,
    #[serde(rename = "Display")]
    pub display: bool,
    #[serde(rename = "Pressure")]
    pub pressure: f64,
    #[serde(rename = "PreDelay")]
    pub pre_delay: f64,
    #[serde(rename = "PostDelay")]
    pub post_delay: f64,
    #[serde(rename = "LldTipDryingPressure")]
    pub lld_tip_drying_pressure: f64,
    #[serde(rename = "LldTipDryingTime")]
    pub lld_tip_drying_time: f64,
    #[serde(rename = "CloggingLimit")]
    pub clogging_limit: f64,
    #[serde(rename = "AirToLiquidSensitivity1")]
    pub air_to_liquid_sensitivity1: f64,
    #[serde(rename = "LiquidToAirSensitivity2")]
    pub liquid_to_air_sensitivity2: f64,
    #[serde(rename = "DetectionSensitivity3")]
    pub detection_sensitivity3: f64,
    #[serde(
        rename = "CalibrationM",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub calibration_m: Option<f64>,
    #[serde(
        rename = "CalibrationX",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub calibration_x: Option<f64>,
    #[serde(
        rename = "CalibrationX2",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub calibration_x2: Option<f64>,
    #[serde(
        rename = "UseCalibrationCurve",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub use_calibration_curve: Option<bool>,
    #[serde(
        rename = "Has2ndPressure",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub has_2nd_pressure: Option<bool>,
    #[serde(rename = "Pressure1", default, skip_serializing_if = "Option::is_none")]
    pub pressure1: Option<f64>,
    #[serde(
        rename = "AirgapPressure",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub airgap_pressure: Option<f64>,
    #[serde(
        rename = "BlowoutPressure",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub blowout_pressure: Option<f64>,
    #[serde(
        rename = "UsePipettePressureForLeadAirgap",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub use_pipette_pressure_for_lead_airgap: Option<bool>,
}
