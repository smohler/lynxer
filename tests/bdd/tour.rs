//! Steps about the tour: methods that together run every command a
//! workspace can (tests/features/tool/tour.feature).
use crate::binding::methods;
use crate::hardware::hardware;
use crate::reads::variable_reads;
use crate::LynxerWorld;
use cucumber::then;
use lynxer::mock::catalog::COMMANDS;
use lynxer::model::traits::MM4File;
use lynxer::model::workspace::variables::WorkspaceVariables;
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

/// Catalog commands the workspace at `inst` can run, read from its files:
/// Logic always, Lynx commands for the arm, gripper, declared tools and the
/// barcode reader it has, LiCONiC commands when Workspace.config names one.
fn runnable_commands(inst: &Path) -> BTreeSet<String> {
    let hw = hardware(inst);
    let tools: BTreeSet<String> = hw
        .pipette_tools
        .iter()
        .filter_map(|t| t.get("Name").cloned())
        .collect();
    let workspace = std::fs::read_to_string(inst.join("Workspace.config")).expect("workspace");
    COMMANDS
        .iter()
        .filter(|c| match (c.device, c.name.rsplit_once('(')) {
            ("Logic", _) => true,
            ("LiCONiC", _) => workspace.contains("LiCONiC"),
            ("Lynx", None) => true,
            ("Lynx", Some((_, "Gripper)"))) => true,
            ("Lynx", Some((_, "SR710)"))) => hw.barcode_reader.is_some(),
            ("Lynx", Some((_, tool))) => tools.contains(tool.trim_end_matches(')')),
            _ => false,
        })
        .map(|c| c.name.to_string())
        .collect()
}

/// Full command names, parenthetical included (`binding::names` drops it).
fn commands(method: &lynxer::model::method::MM4Method) -> Vec<String> {
    method
        .steps()
        .iter()
        .filter_map(|s| s.command_name())
        .collect()
}

#[then(regex = r#"^every catalog command "([^"]+)" can run has a step under "([^"]+)"$"#)]
fn tour_covers(world: &mut LynxerWorld, inst: String, dir: String) {
    let expected = runnable_commands(&world.path(&inst));
    let seen: BTreeSet<String> = methods(&world.path(&dir))
        .iter()
        .flat_map(|(_, m)| commands(m))
        // A dual rig's gripper commands name the arm's gripper (`GripperLeft`).
        .map(|c| {
            c.replace("(GripperLeft)", "(Gripper)")
                .replace("(GripperRight)", "(Gripper)")
        })
        .collect();
    let missing: Vec<&String> = expected.difference(&seen).collect();
    assert!(missing.is_empty(), "tour lacks {missing:?}");
    world.methods_dir = Some(world.path(&dir));
}

#[then(regex = r#"^a method under "([^"]+)" has a "([^"]+)" step$"#)]
fn some_method_has(world: &mut LynxerWorld, dir: String, cmd: String) {
    let found = methods(&world.path(&dir))
        .iter()
        .any(|(_, m)| commands(m).contains(&cmd));
    assert!(found, "no {cmd} step under {dir}");
}

#[then(regex = r#"^no method under "([^"]+)" reads a variable from WorkspaceVariables.config$"#)]
fn no_workspace_variables(world: &mut LynxerWorld, dir: String) {
    let dir = world.path(&dir);
    let file = dir.join("../../WorkspaceVariables.config");
    let defined: BTreeSet<String> = WorkspaceVariables::from_file(&file)
        .expect("variables")
        .variables
        .variable
        .iter()
        .map(|v| v.name.clone())
        .collect();
    for (path, method) in methods(&dir) {
        let (reads, _) = variable_reads(&method);
        let outside: Vec<&String> = reads
            .iter()
            .map(|(v, _)| v)
            .filter(|v| defined.contains(*v))
            .collect();
        assert!(outside.is_empty(), "{} reads {outside:?}", path.display());
    }
}

/// MM4 reads a step's parameters into a dictionary: a repeated name makes the
/// whole method fail to load (tests/data/mm4/MK42-Tour-24SV.log).
#[then(regex = r#"^no step in a method under "([^"]+)" repeats a parameter name$"#)]
fn no_duplicate_params(world: &mut LynxerWorld, dir: String) {
    for (path, method) in methods(&world.path(&dir)) {
        for (i, step) in method.steps().iter().enumerate() {
            let mut seen = BTreeSet::new();
            for (name, _) in crate::binding::params(step) {
                assert!(
                    seen.insert(name.clone()),
                    "{} step {i} repeats {name}",
                    path.display()
                );
            }
        }
    }
}

/// rows x cols of every tipbox definition the workspace at `inst` can use:
/// its own and the system sets under `ProgramData/Labware` beside it.
fn tipbox_wells(inst: &Path) -> std::collections::BTreeMap<String, u32> {
    use lynxer::model::user::tips::TipboxCollection;
    let mut files = vec![inst.join("User.TipboxType.config")];
    let system = inst.parent().expect("out").join("ProgramData/Labware");
    for entry in std::fs::read_dir(&system).into_iter().flatten().flatten() {
        let name = entry.file_name().to_string_lossy().to_string();
        if name.ends_with(".TipboxType.config") {
            files.push(entry.path());
        }
    }
    files
        .iter()
        .filter_map(|f| TipboxCollection::from_file(f).ok())
        .flat_map(|c| c.tipboxes.into_iter().flatten())
        .map(|b| (b.id.clone(), b.rows * b.cols))
        .collect()
}

/// MM4 refuses Load Tips when the tool has no loading depth for the tip type
/// (tests/data/mm4/MK888-Tour-24SV.log): the box must hold a tip per channel.
#[then(
    regex = r#"^every Load Tips under "([^"]+)" names a tipbox with a tip per channel of its tool$"#
)]
fn tips_fit_tool(world: &mut LynxerWorld, inst: String) {
    let inst = world.path(&inst);
    let wells = tipbox_wells(&inst);
    for (path, method) in methods(&inst.join("Methods")) {
        let vars = crate::refs::visible(&inst, &method);
        let ids: std::collections::BTreeMap<&str, &str> = method
            .resource_maps
            .iter()
            .flat_map(|m| &m.stacks)
            .flat_map(|s| &s.elements)
            .map(|e| (e.name.as_str(), e.labware_id.as_str()))
            .collect();
        for step in method.steps() {
            let name = step.command_name().unwrap_or_default();
            let Some(tool) = name
                .strip_prefix("Load Tips(")
                .and_then(|t| t.strip_suffix(')'))
            else {
                continue;
            };
            let channels: u32 = tool
                .trim_start_matches("VVP")
                .trim_end_matches("SV")
                .parse()
                .expect("channels");
            let plate = crate::binding::params(step)
                .into_iter()
                .find(|(n, v)| (n == "plate" || n == "plateVariable") && !v.is_empty())
                .map(|(_, v)| v)
                .expect("Load Tips names a tipbox");
            // A plate taken from a variable resolves to the instance it holds.
            let plate = vars.get(&plate).cloned().unwrap_or(plate);
            let id = ids
                .get(plate.as_str())
                .unwrap_or_else(|| panic!("{plate} not placed"));
            let got = wells.get(*id).copied();
            assert_eq!(got, Some(channels), "{} {name} on {plate}", path.display());
        }
    }
}

/// (instruments with a Right worktable, instruments with a device config).
fn deck_and_devices(dir: &Path) -> (usize, usize) {
    let instruments = crate::hardware::instruments(dir);
    let has = |inst: &PathBuf, pred: &dyn Fn(&str) -> bool| {
        std::fs::read_dir(inst.join("Configuration"))
            .into_iter()
            .flatten()
            .flatten()
            .any(|e| pred(&e.file_name().to_string_lossy()))
    };
    let dual = instruments
        .iter()
        .filter(|i| has(i, &|f| f == "Lynx.Right.Worktable.config"))
        .count();
    let devices = ["LiCONiC.config", "Lunatic.config", "Bioshake.config"];
    let integrated = instruments
        .iter()
        .filter(|i| has(i, &|f| devices.contains(&f)))
        .count();
    (dual, integrated)
}

#[then(
    regex = r#"^some instruments under "([^"]+)" have a dual deck and some an integration device$"#
)]
fn some_wild(world: &mut LynxerWorld, dir: String) {
    let (dual, integrated) = deck_and_devices(&world.path(&dir));
    assert!(
        dual > 0 && integrated > 0,
        "dual {dual}, integrated {integrated}"
    );
}

#[then(regex = r#"^no instrument under "([^"]+)" has a dual deck or an integration device$"#)]
fn none_wild(world: &mut LynxerWorld, dir: String) {
    assert_eq!(deck_and_devices(&world.path(&dir)), (0, 0));
}
