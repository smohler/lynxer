//! Steps about what a bundle holds from its workspace: definitions,
//! profiles, variables, devices, tools and locations, each exactly what its
//! methods use (tests/features/import/export.feature).
use crate::binding::methods;
use crate::bundles::{kind, load, named, unpack, workspace};
use crate::reads::variable_reads;
use crate::LynxerWorld;
use cucumber::then;
use lynxer::model::configuration::hardware::Hardware;
use lynxer::model::configuration::worktable::{Worktable, WorktableKind};
use lynxer::model::traits::MM4File;
use lynxer::model::user::motion::{
    AxisSpeedCollection, GripperSpeedCollection, MotionProfileCollection,
};
use lynxer::model::user::pipette::PipetteSchemeCollection;
use lynxer::model::user::plate::Plate;
use lynxer::model::user::pressure::VVPPressureCollection;
use lynxer::model::workspace::variables::WorkspaceVariables;
use lynxer::model::workspace::MM4Workspace;
use lynxer::model::zip::InstrumentData;
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

/// Labware and tipbox definitions a loaded workspace holds, user and system.
fn labware(data: &InstrumentData) -> Vec<&Plate> {
    let boxes = [&data.tipboxes, &data.system_tipboxes]
        .into_iter()
        .flat_map(|c| c.tipboxes.iter().flatten());
    data.plates.plates.iter().flatten().chain(boxes).collect()
}

fn tip_names(data: &InstrumentData) -> BTreeSet<String> {
    [&data.tiptypes, &data.system_tiptypes]
        .into_iter()
        .flat_map(|c| c.tips.iter().flatten())
        .map(|t| t.name.clone())
        .collect()
}

/// Every profile name in a workspace's user configs.
pub fn profile_names(dir: &Path) -> BTreeSet<String> {
    let read = |f: &str| std::fs::read_to_string(dir.join(f)).unwrap_or_default();
    let mut out = BTreeSet::new();
    let schemes = PipetteSchemeCollection::from_str(read("User.PipetteScheme.config")).unwrap();
    out.extend(schemes.schemes.into_iter().map(|s| s.name));
    let pressures = VVPPressureCollection::from_str(read("User.VVPPressure.config")).unwrap();
    out.extend(pressures.pressures.into_iter().map(|s| s.name));
    let motion = MotionProfileCollection::from_str(read("User.MotionProfile.config")).unwrap();
    out.extend(motion.profiles.into_iter().map(|s| s.name));
    let axis = AxisSpeedCollection::from_str(read("User.AxisSpeed.config")).unwrap();
    out.extend(axis.speeds.into_iter().map(|s| s.name));
    let gripper = GripperSpeedCollection::from_str(read("User.GripperSpeed.config")).unwrap();
    out.extend(gripper.speeds.into_iter().map(|s| s.name));
    out
}

#[then(
    regex = r#"^every labware, tipbox, and tip type the methods in "([^"]+)" name is defined in the bundle, and no other$"#
)]
fn labware_exact(world: &mut LynxerWorld, bundle: String) {
    let root = unpack(world, &bundle);
    let named = named(&methods(&root.join("Methods")));
    let (ids, names) = (
        kind(&named, &["labware-id"]),
        kind(&named, &["labware-name"]),
    );
    let data = load(&root);
    let defs = labware(&data);
    for def in &defs {
        let used = ids.contains(&def.id) || names.contains(&def.name);
        assert!(used, "unused {} in bundle", def.name);
    }
    for id in &ids {
        assert!(
            defs.iter().any(|d| &&d.id == id),
            "labware {id} not in bundle"
        );
    }
    let mut tips: BTreeSet<String> = kind(&named, &["tiptype"]).into_iter().cloned().collect();
    tips.extend(defs.iter().filter_map(|d| d.tip_type.clone()));
    tips.retain(|t| !t.is_empty() && t != "None");
    assert_eq!(tip_names(&data), tips, "tip types in bundle vs named");
}

#[then(
    regex = r#"^every profile the methods in "([^"]+)" name is in the bundle's user configs, and no other$"#
)]
fn profiles_exact(world: &mut LynxerWorld, bundle: String) {
    let root = unpack(world, &bundle);
    let dangling = dangling_axis_speeds(&root);
    assert!(
        dangling.is_empty(),
        "bundle motion profiles name missing axis speeds {dangling:?}"
    );
    let named = named(&methods(&root.join("Methods")));
    let kinds = [
        "scheme",
        "pressure",
        "motion",
        "axis-speed",
        "gripper-speed",
    ];
    let mut wanted: BTreeSet<String> = kind(&named, &kinds).into_iter().cloned().collect();
    let src_dir = workspace(world, root.file_name().unwrap().to_str().unwrap());
    wanted.extend(axis_speeds_of(&src_dir, &wanted));
    let source = profile_names(&workspace(
        world,
        root.file_name().unwrap().to_str().unwrap(),
    ));
    let want: BTreeSet<String> = wanted.intersection(&source).cloned().collect();
    assert!(!want.is_empty(), "the methods name no user profile");
    assert_eq!(profile_names(&root), want);
}

#[then(
    regex = r#"^every table variable the methods in "([^"]+)" read is in the bundle with its "([^"]+)" value, and no other$"#
)]
fn variables_exact(world: &mut LynxerWorld, bundle: String, source: String) {
    let root = unpack(world, &bundle);
    let table = |dir: &Path| -> BTreeMap<String, String> {
        WorkspaceVariables::from_file(dir.join("WorkspaceVariables.config"))
            .unwrap()
            .variables
            .variable
            .into_iter()
            .map(|v| (v.name, v.value))
            .collect()
    };
    let source = table(&workspace(world, &source));
    let reads: BTreeSet<String> = methods(&root.join("Methods"))
        .iter()
        .flat_map(|(_, m)| variable_reads(m).0)
        .filter(|(_, assigned)| !assigned)
        .map(|(name, _)| name)
        .collect();
    let want: BTreeMap<String, String> = source
        .into_iter()
        .filter(|(n, _)| reads.contains(n))
        .collect();
    assert_eq!(table(&root), want);
}

#[then(regex = r#"^the bundle "([^"]+)" lists the devices its methods use in Workspace\.config$"#)]
fn devices_exact(world: &mut LynxerWorld, bundle: String) {
    let root = unpack(world, &bundle);
    let named = named(&methods(&root.join("Methods")));
    let used = kind(&named, &["device"]);
    let ws = MM4Workspace::from_file(root.join("Workspace.config")).unwrap();
    assert!(!ws.devices.device.is_empty());
    for device in &ws.devices.device {
        assert!(
            used.contains(&device.name) || used.contains(&device.id.to_lowercase()),
            "unused device {}",
            device.name
        );
    }
    for name in used {
        let listed = ws
            .devices
            .device
            .iter()
            .any(|d| &d.name == name || d.id.eq_ignore_ascii_case(name));
        assert!(listed, "device {name} not listed");
    }
}

#[then(regex = r#"^the bundle "([^"]+)" declares the tools its methods use in Lynx\.config$"#)]
fn tools_exact(world: &mut LynxerWorld, bundle: String) {
    let root = unpack(world, &bundle);
    let named = named(&methods(&root.join("Methods")));
    let tools = |dir: &Path| -> BTreeSet<String> {
        Hardware::from_file(dir.join("Configuration/Lynx.config"))
            .unwrap()
            .pipette_tools
            .iter()
            .filter_map(|c| c.get("Name").cloned())
            .collect()
    };
    let source = tools(&workspace(
        world,
        root.file_name().unwrap().to_str().unwrap(),
    ));
    let want: BTreeSet<String> = kind(&named, &["head"])
        .into_iter()
        .filter(|h| source.contains(*h))
        .cloned()
        .collect();
    assert!(!want.is_empty(), "the methods use no tool");
    assert_eq!(tools(&root), want);
}

#[then(
    regex = r#"^the bundle "([^"]+)" holds every location its methods bind, with the footprint it has on "([^"]+)"$"#
)]
fn locations_bundled(world: &mut LynxerWorld, bundle: String, source: String) {
    let root = unpack(world, &bundle);
    let (bundled, source) = (load(&root), load(&workspace(world, &source)));
    for map in methods(&root.join("Methods"))
        .iter()
        .flat_map(|(_, m)| m.resource_maps.clone())
    {
        let kind = WorktableKind::from_name(&map.worktable_name).expect("worktable kind");
        let (b, s): (&Worktable, &Worktable) = (
            bundled.worktable(kind).expect("bundled worktable"),
            source.worktable(kind).unwrap(),
        );
        for stack in &map.stacks {
            let (bl, sl) = (
                b.location(&stack.location_name),
                s.location(&stack.location_name).unwrap(),
            );
            let bl = bl.unwrap_or_else(|| panic!("{} not in bundle", stack.location_name));
            assert_eq!(
                (bl.length, bl.width),
                (sl.length, sl.width),
                "{}",
                stack.location_name
            );
        }
    }
}

/// Axis speeds the named motion profiles of a workspace point at.
pub fn axis_speeds_of(dir: &Path, motions: &BTreeSet<String>) -> BTreeSet<String> {
    let text = std::fs::read_to_string(dir.join("User.MotionProfile.config")).unwrap_or_default();
    MotionProfileCollection::from_str(text)
        .unwrap()
        .profiles
        .into_iter()
        .filter(|p| motions.contains(&p.name))
        .flat_map(|p| [p.x, p.y, p.z, p.z_extend, p.z_retract])
        .filter(|s| !s.is_empty())
        .collect()
}

/// Every axis speed a motion profile of the workspace names, missing from it.
pub fn dangling_axis_speeds(dir: &Path) -> BTreeSet<String> {
    let text = std::fs::read_to_string(dir.join("User.MotionProfile.config")).unwrap_or_default();
    let all: BTreeSet<String> = MotionProfileCollection::from_str(text)
        .unwrap()
        .profiles
        .into_iter()
        .map(|p| p.name)
        .collect();
    let speeds = std::fs::read_to_string(dir.join("User.AxisSpeed.config")).unwrap_or_default();
    let have: BTreeSet<String> = AxisSpeedCollection::from_str(speeds)
        .unwrap()
        .speeds
        .into_iter()
        .map(|s| s.name)
        .collect();
    axis_speeds_of(dir, &all)
        .into_iter()
        .filter(|s| !have.contains(s))
        .collect()
}
