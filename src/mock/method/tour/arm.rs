//! A dual rig names each arm's axes after the arm (`XR`, `BarCodeZAxisRight`,
//! `Head Motor_Left`); the catalog's axis commands carry the single-arm names.
//! MM4 looks those names up and fails on a missing one
//! (tests/data/mm4/MK101-dual-Axes.log).
use crate::mock::rig::{arms, rename, renames};
use crate::model::method::Step;
use crate::model::mock::{Instrument, Layout};

/// Rename the axes in `steps` to those of arm `name`, in parameter names and
/// values, and drop axes the arm lacks from `homeOrder` (no Head Motor on an
/// arm that carries only the VVP96).
pub fn on_arm(steps: &mut [Step], inst: &Instrument, name: &str) {
    if inst.dims.layout != Layout::Dual {
        return;
    }
    let Some(arm) = arms(&inst.dims).into_iter().find(|a| a.name == name) else {
        return;
    };
    let map = renames(&arm);
    let mut present = vec![
        arm.x.clone(),
        arm.y.clone(),
        arm.z.clone(),
        arm.barcode.clone(),
    ];
    if arm.has_motor() {
        present.push(arm.motor.clone());
    }
    let items = steps
        .iter_mut()
        .filter_map(|s| s.properties.parameters.as_mut())
        .flat_map(|d| d.items.items.iter_mut());
    for item in items {
        let key = rename(&item.simple[0].value, &map);
        let value = rename(&item.simple[1].value, &map);
        item.simple[1].value = match key.as_str() {
            "homeOrder" => value
                .split(',')
                .filter(|axis| present.iter().any(|p| p == axis))
                .collect::<Vec<_>>()
                .join(","),
            _ => value,
        };
        item.simple[0].value = key;
    }
}
