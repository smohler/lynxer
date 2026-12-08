//! Pipette schemes, pressure and motion profiles, axis and gripper speeds,
//! and workspace variables: names from a small vocabulary, values from ranges.
use crate::mock::labware::uuid;
use crate::model::user::motion::{
    AxisSpeed, AxisSpeedCollection, GripperSpeed, GripperSpeedCollection, MotionProfile,
    MotionProfileCollection,
};
use crate::model::user::pipette::{PipetteScheme, PipetteSchemeCollection};
use crate::model::user::pressure::{PipettePressure, VVPPressureCollection};
use rand::seq::SliceRandom;
use rand::Rng;

const SPEEDS: &[&str] = &["Slow", "Standard", "Fast", "Micro", "Jet"];
const KINDS: &[&str] = &["Transfer", "Dispense", "Aspirate", "Mix", "Wash"];
const PRESSURES: &[&str] = &[
    "Very Low Volume",
    "Low Volume",
    "Mid-Range Volumes",
    "High Pressure",
    "LLD",
    "Default",
    "Viscous",
    "Foaming",
];
const MOTIONS: &[&str] = &[
    "Default",
    "MidSpeed",
    "Slow",
    "Gentle",
    "Fast",
    "Plate Move",
    "Teach",
];
const AXIS: &[&str] = &["Default", "Slow", "Fast", "Gripper Safe", "Teach", "Homing"];
const GRIPPER: &[&str] = &["Default", "Gentle", "Firm", "Lid"];

fn round1(v: f64) -> f64 {
    (v * 10.0).round() / 10.0
}

/// `count` distinct names from a pool, in draw order.
fn names(rng: &mut impl Rng, pool: &[&str], count: usize) -> Vec<String> {
    let mut pool: Vec<&str> = pool.to_vec();
    pool.shuffle(rng);
    pool.into_iter().take(count).map(String::from).collect()
}

pub fn schemes(rng: &mut impl Rng) -> PipetteSchemeCollection {
    let mut combos: Vec<String> = SPEEDS
        .iter()
        .flat_map(|s| KINDS.iter().map(move |k| format!("{s} {k}")))
        .collect();
    combos.shuffle(rng);
    let count = rng.gen_range(3..=6);
    let schemes = combos
        .into_iter()
        .take(count)
        .map(|name| PipetteScheme {
            id: uuid(rng),
            name,
            read_only: false,
            display: false,
            acceleration: round1(rng.gen_range(50.0..500.0)),
            deceleration: round1(rng.gen_range(50.0..500.0)),
            // 384SV, the slowest SV tool, tops out at 148.5 ul/s.
            flowrate: round1(rng.gen_range(5.0..140.0)),
            cutoff: round1(rng.gen_range(0.0..5.0)),
            calibration_m: 0.0,
            calibration_x: 1.0,
            calibration_x2: 0.0,
            use_calibration_curve: false,
            pre_delay: round1(rng.gen_range(0.0..2.0)),
            post_delay: round1(rng.gen_range(0.0..2.0)),
        })
        .collect();
    PipetteSchemeCollection {
        version: Some("0.00".to_string()),
        schemes,
    }
}

pub fn pressures(rng: &mut impl Rng) -> VVPPressureCollection {
    let count = rng.gen_range(3..=6);
    let pressures = names(rng, PRESSURES, count)
        .into_iter()
        .map(|name| PipettePressure {
            id: uuid(rng),
            name,
            read_only: false,
            display: false,
            pressure: round1(rng.gen_range(10.0..120.0)),
            pre_delay: round1(rng.gen_range(0.0..2.0)),
            post_delay: round1(rng.gen_range(0.0..2.0)),
            lld_tip_drying_pressure: 45.0,
            lld_tip_drying_time: round1(rng.gen_range(1.0..10.0)),
            clogging_limit: round1(rng.gen_range(1.0..50.0)),
            air_to_liquid_sensitivity1: round1(rng.gen_range(5.0..30.0)),
            liquid_to_air_sensitivity2: -round1(rng.gen_range(5.0..30.0)),
            detection_sensitivity3: -1.0,
            calibration_m: Some(1.3),
            calibration_x: Some(1.25),
            calibration_x2: Some(0.05),
            use_calibration_curve: Some(false),
            has_2nd_pressure: Some(false),
            pressure1: Some(80.0),
            airgap_pressure: Some(30.0),
            blowout_pressure: Some(100.0),
            use_pipette_pressure_for_lead_airgap: Some(true),
        })
        .collect();
    VVPPressureCollection {
        version: Some("0.00".to_string()),
        pressures,
    }
}

pub fn axis_speeds(rng: &mut impl Rng) -> AxisSpeedCollection {
    let count = rng.gen_range(2..=5);
    let speeds = names(rng, AXIS, count)
        .into_iter()
        .map(|name| AxisSpeed {
            id: uuid(rng),
            name,
            read_only: false,
            display: false,
            velocity: round1(rng.gen_range(50.0..800.0)),
            accel: round1(rng.gen_range(500.0..5000.0)),
            decel: round1(rng.gen_range(500.0..5000.0)),
            jerk: round1(rng.gen_range(250.0..10000.0)),
            start_velocity: round1(rng.gen_range(0.0..20.0)),
            cutoff: round1(rng.gen_range(0.0..5.0)),
        })
        .collect();
    AxisSpeedCollection {
        version: Some("0.00".to_string()),
        speeds,
    }
}

/// Motion profiles name an axis speed per axis.
pub fn motions(rng: &mut impl Rng, axis_speeds: &AxisSpeedCollection) -> MotionProfileCollection {
    let speed_names: Vec<&str> = axis_speeds.speeds.iter().map(|s| s.name.as_str()).collect();
    let count = rng.gen_range(2..=5);
    let profiles = names(rng, MOTIONS, count)
        .into_iter()
        .map(|name| {
            let picks: Vec<String> = (0..5)
                .map(|_| {
                    speed_names
                        .choose(rng)
                        .map(|s| s.to_string())
                        .unwrap_or_default()
                })
                .collect();
            MotionProfile {
                id: uuid(rng),
                name,
                read_only: false,
                display: false,
                x: picks[0].clone(),
                y: picks[1].clone(),
                z: picks[2].clone(),
                z_extend: picks[3].clone(),
                z_retract: picks[4].clone(),
            }
        })
        .collect();
    MotionProfileCollection {
        version: Some("0.00".to_string()),
        profiles,
    }
}

pub fn gripper_speeds(rng: &mut impl Rng) -> GripperSpeedCollection {
    let count = rng.gen_range(1..=3);
    let speeds = names(rng, GRIPPER, count)
        .into_iter()
        .map(|name| GripperSpeed {
            id: uuid(rng),
            name,
            read_only: false,
            display: false,
            velocity: f64::round(rng.gen_range(5.0..60.0)),
            move_force: f64::round(rng.gen_range(40.0..50.0)),
            accel: f64::round(rng.gen_range(100.0..1000.0)),
            decel: f64::round(rng.gen_range(100.0..1000.0)),
            // MM4 caps gripper push velocity at 6.
            push_velocity: f64::round(rng.gen_range(1.0..6.0)),
        })
        .collect();
    GripperSpeedCollection {
        version: Some("0.00".to_string()),
        speeds,
    }
}
