// src/model/workspace/mod.rs
pub mod labware;
pub mod layout;
pub mod motion;
pub mod pipette;
pub mod plate;
pub mod pressure;
pub mod tips;

use crate::model::user::{
    labware::LabwareCollection,
    motion::{AxisSpeedCollection, GripperSpeedCollection, MotionProfileCollection},
    pipette::PipetteSchemeCollection,
    pressure::VVPPressureCollection,
};

use arbitrary::Arbitrary;

#[derive(Debug, Clone, Arbitrary)]
pub struct User {
    pub labware: LabwareCollection,
    pub pipette_scheme: PipetteSchemeCollection,
    pub pipette_pressure: VVPPressureCollection,
    pub motion_profile: MotionProfileCollection,
    pub axis_speed: AxisSpeedCollection,
    pub gripper_speed: GripperSpeedCollection,
}
