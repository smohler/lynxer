//src/models/motion.rs
use crate::model::traits::MM4File;
use arbitrary::Arbitrary;
use serde::{Deserialize, Serialize};

impl MM4File for AxisSpeedCollection {}
impl MM4File for MotionProfileCollection {}
impl MM4File for GripperSpeedCollection {}

#[derive(Clone, Debug, Serialize, Deserialize, Arbitrary, Default)]
#[serde(rename = "ArrayOfMMAxisSpeed")]
pub struct AxisSpeedCollection {
    #[serde(
        rename = "@xmlns:version",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub version: Option<String>,
    #[serde(rename = "MMAxisSpeed", default)]
    pub speeds: Vec<AxisSpeed>,
}

#[derive(Clone, Debug, Serialize, Deserialize, Arbitrary, Default, PartialEq)]
pub struct AxisSpeed {
    #[serde(rename = "Id")]
    pub id: String,
    #[serde(rename = "Name")]
    pub name: String,
    #[serde(rename = "ReadOnly")]
    pub read_only: bool,
    #[serde(rename = "Display")]
    pub display: bool,
    #[serde(rename = "Velocity")]
    pub velocity: f64,
    #[serde(rename = "Accel")]
    pub accel: f64,
    #[serde(rename = "Decel")]
    pub decel: f64,
    #[serde(rename = "Jerk")]
    pub jerk: f64,
    #[serde(rename = "StartVelocity")]
    pub start_velocity: f64,
    #[serde(rename = "Cutoff")]
    pub cutoff: f64,
}

#[derive(Clone, Debug, Serialize, Deserialize, Arbitrary, Default)]
#[serde(rename = "ArrayOfMMMotionProfile")]
pub struct MotionProfileCollection {
    #[serde(
        rename = "@xmlns:version",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub version: Option<String>,
    #[serde(rename = "MMMotionProfile", default)]
    pub profiles: Vec<MotionProfile>,
}

#[derive(Clone, Debug, Serialize, Deserialize, Arbitrary, Default, PartialEq)]
pub struct MotionProfile {
    #[serde(rename = "Id")]
    pub id: String,
    #[serde(rename = "Name")]
    pub name: String,
    #[serde(rename = "ReadOnly")]
    pub read_only: bool,
    #[serde(rename = "Display")]
    pub display: bool,
    #[serde(rename = "X")]
    pub x: String,
    #[serde(rename = "Y")]
    pub y: String,
    #[serde(rename = "Z")]
    pub z: String,
    #[serde(rename = "ZExtend")]
    pub z_extend: String,
    #[serde(rename = "ZRetract")]
    pub z_retract: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, Arbitrary, Default)]
#[serde(rename = "ArrayOfMMGripperSpeed")]
pub struct GripperSpeedCollection {
    #[serde(
        rename = "@xmlns:version",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub version: Option<String>,
    #[serde(rename = "MMGripperSpeed", default)]
    pub speeds: Vec<GripperSpeed>,
}

#[derive(Clone, Debug, Serialize, Deserialize, Arbitrary, Default, PartialEq)]
pub struct GripperSpeed {
    #[serde(rename = "Id")]
    pub id: String,
    #[serde(rename = "Name")]
    pub name: String,
    #[serde(rename = "ReadOnly")]
    pub read_only: bool,
    #[serde(rename = "Display")]
    pub display: bool,
    #[serde(rename = "Velocity")]
    pub velocity: f64,
    #[serde(rename = "MoveForce")]
    pub move_force: f64,
    #[serde(rename = "Accel")]
    pub accel: f64,
    #[serde(rename = "Decel")]
    pub decel: f64,
    #[serde(rename = "PushVelocity")]
    pub push_velocity: f64,
}
