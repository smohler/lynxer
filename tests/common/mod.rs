//! Shared fixture helpers for integration tests.
#![allow(dead_code)]
use lynxer::model::user::motion::{
    AxisSpeedCollection, GripperSpeedCollection, MotionProfileCollection,
};
use lynxer::model::user::pipette::PipetteSchemeCollection;
use lynxer::model::user::pressure::VVPPressureCollection;
use lynxer::model::workspace::variables::WorkspaceVariables;
use lynxer::model::zip::ZipLoader;
use std::collections::{BTreeMap, BTreeSet};
use std::fs::File;
use std::io::BufReader;
use std::path::PathBuf;

pub const ZIPS: [&str; 7] = [
    "LM100", "LM200", "LM300", "LM400", "LM500", "LM1800", "LO1000",
];

pub fn zip_path(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(format!("tests/data/instruments/{name}.zip"))
}

/// Instrument root folder inside an export zip (`LM100`, `LM1800 Workspace`).
pub fn root_folder(path: &PathBuf) -> String {
    let archive = zip::ZipArchive::new(BufReader::new(File::open(path).unwrap())).unwrap();
    let names: Vec<String> = archive.file_names().map(String::from).collect();
    names
        .iter()
        .filter(|n| !n.starts_with("ProgramData/"))
        .map(|n| n.split('/').next().unwrap().to_string())
        .next()
        .unwrap()
}

/// Named things a method parameter value can point at on one instrument.
#[derive(Default)]
pub struct Entities {
    /// Device id -> device name (`Logic`, `Lynx`, `LiCONiC`, ...).
    pub devices: BTreeMap<String, String>,
    pub locations: BTreeSet<String>,
    pub labware_names: BTreeSet<String>,
    pub labware_ids: BTreeSet<String>,
    pub tips: BTreeSet<String>,
    pub schemes: BTreeSet<String>,
    pub pressures: BTreeSet<String>,
    pub motions: BTreeSet<String>,
    pub axis_speeds: BTreeSet<String>,
    pub grippers: BTreeSet<String>,
    pub variables: BTreeMap<String, String>,
}

impl Entities {
    pub fn gather(loader: &mut ZipLoader, root: &str) -> Entities {
        let inst = loader.load_instrument().expect("load instrument");
        let mut e = Entities::default();
        for d in &inst.workspace.devices.device {
            e.devices.insert(d.id.to_lowercase(), d.name.clone());
        }
        for (_, wt) in &inst.worktables {
            e.locations
                .extend(wt.locations().iter().map(|l| l.name.clone()));
        }
        for p in inst.plates.plates.as_deref().unwrap_or_default() {
            e.labware_names.insert(p.name.clone());
            e.labware_ids.insert(p.id.clone());
        }
        let boxes = inst.tipboxes.tipboxes.as_deref().unwrap_or_default();
        let system_boxes = inst.system_tipboxes.tipboxes.as_deref().unwrap_or_default();
        for b in boxes.iter().chain(system_boxes) {
            e.labware_names.insert(b.name.clone());
            e.labware_ids.insert(b.id.clone());
        }
        let tips = inst.tiptypes.tips.as_deref().unwrap_or_default();
        let system_tips = inst.system_tiptypes.tips.as_deref().unwrap_or_default();
        e.tips = tips
            .iter()
            .chain(system_tips)
            .map(|t| t.name.clone())
            .collect();
        e.gather_profiles(loader, root);
        e
    }

    fn gather_profiles(&mut self, loader: &mut ZipLoader, root: &str) {
        let user = |f: &str| format!("{root}/{f}");
        if let Ok(c) =
            loader.load_entry::<PipetteSchemeCollection>(&user("User.PipetteScheme.config"))
        {
            self.schemes = c.schemes.iter().map(|s| s.name.clone()).collect();
        }
        if let Ok(c) = loader.load_entry::<VVPPressureCollection>(&user("User.VVPPressure.config"))
        {
            self.pressures = c.pressures.iter().map(|s| s.name.clone()).collect();
        }
        if let Ok(c) =
            loader.load_entry::<MotionProfileCollection>(&user("User.MotionProfile.config"))
        {
            self.motions = c.profiles.iter().map(|s| s.name.clone()).collect();
        }
        if let Ok(c) = loader.load_entry::<AxisSpeedCollection>(&user("User.AxisSpeed.config")) {
            self.axis_speeds = c.speeds.iter().map(|s| s.name.clone()).collect();
        }
        if let Ok(c) =
            loader.load_entry::<GripperSpeedCollection>(&user("User.GripperSpeed.config"))
        {
            self.grippers = c.speeds.iter().map(|s| s.name.clone()).collect();
        }
        if let Ok(v) = loader.load_entry::<WorkspaceVariables>(&user("WorkspaceVariables.config")) {
            self.variables = v
                .variables
                .variable
                .iter()
                .map(|x| (x.name.clone(), x.value.clone()))
                .collect();
        }
    }

    /// Which kind of instrument entity a parameter value names, if any.
    /// `instances` are the labware instance names of the method's resource map.
    pub fn classify(&self, value: &str, instances: &BTreeSet<String>) -> &'static str {
        if value.is_empty() {
            "empty"
        } else if self.locations.contains(value) {
            "location"
        } else if instances.contains(value) {
            "labware-instance"
        } else if self.labware_names.contains(value) {
            "labware-name"
        } else if self.labware_ids.contains(value) {
            "labware-id"
        } else if self.tips.contains(value) {
            "tiptype"
        } else if self.schemes.contains(value) {
            "scheme"
        } else if self.pressures.contains(value) {
            "pressure"
        } else if self.motions.contains(value) {
            "motion"
        } else if self.axis_speeds.contains(value) {
            "axis-speed"
        } else if self.grippers.contains(value) {
            "gripper-speed"
        } else if self.variables.contains_key(value) {
            "variable"
        } else {
            "other"
        }
    }
}
