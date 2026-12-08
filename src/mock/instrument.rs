//! Assemble one instrument from its dimensions. Every draw happens in a
//! fixed order, so one seed always yields the same instrument.
use crate::mock::{labware, profiles, rig, tips, variables, workspace, worktable};
use crate::model::mock::{Dimensions, Instrument, SystemDefs};
use crate::model::workspace::recent::RecentFiles;
use rand::Rng;

/// `system` is a fleet's shared system set; `None` draws the instrument's own.
pub fn build(
    rng: &mut impl Rng,
    name: &str,
    dims: Dimensions,
    system: Option<Vec<SystemDefs>>,
) -> Instrument {
    let root = if dims.workspace_name {
        format!("{name} Workspace")
    } else {
        name.to_string()
    };
    let worktables = worktable::build(rng, &dims);
    let plates = labware::plates(rng, &dims);
    let tips = tips::tips(rng, dims.head, dims.tips, "MK", false);
    let tipboxes = tips::tipboxes(rng, &dims, &tips, false);
    // A tour loads tips on every tool the rig has, so it needs system tipboxes
    // for every channel count, as a fleet's shared set has.
    let system = system.unwrap_or_else(|| match dims.tour {
        true => tips::fleet_system(rng, &dims),
        false => tips::system(rng, &dims),
    });
    let axis_speeds = profiles::axis_speeds(rng);
    let motions = profiles::motions(rng, &axis_speeds);
    let schemes = profiles::schemes(rng);
    let pressures = profiles::pressures(rng);
    let gripper_speeds = profiles::gripper_speeds(rng);
    let locations: Vec<String> = worktables[0]
        .1
        .locations
        .iter()
        .map(|l| l.name.clone())
        .collect();
    let labware: Vec<String> = plates
        .plates
        .iter()
        .flatten()
        .filter(|p| p.name != labware::HOLDER_NAME)
        .map(|p| p.name.clone())
        .collect();
    let variables = variables::variables(rng, dims.variables, &labware, &locations);
    let axes = workspace::axes(&dims);
    Instrument {
        name: name.to_string(),
        workspace: workspace::workspace(&dims, &root),
        settings: workspace::settings(rng, &dims),
        iolabels: workspace::iolabels(&dims),
        recent: RecentFiles::default(),
        scripts: workspace::scripts(),
        init_order: workspace::init_order(rng, &axes),
        tip_load_depths: workspace::tip_load_depths(),
        hardware: rig::hardware(&dims),
        warp3: rig::warp3(&dims),
        methods: Vec::new(),
        tool_methods: Vec::new(),
        root,
        worktables,
        plates,
        tipboxes,
        tips,
        system,
        schemes,
        pressures,
        motions,
        axis_speeds,
        gripper_speeds,
        variables,
        dims,
    }
}
