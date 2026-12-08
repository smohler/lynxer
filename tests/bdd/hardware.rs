//! Steps about the hardware a generated workspace declares in
//! `Configuration/Lynx.config` (tests/features/tool/fidelity.feature).
use crate::{tree, LynxerWorld};
use cucumber::then;
use lynxer::model::configuration::hardware::Hardware;
use lynxer::model::traits::MM4File;
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

/// Instrument folders directly below `dir` (everything but ProgramData).
pub fn instruments(dir: &Path) -> Vec<PathBuf> {
    let mut out: Vec<PathBuf> = std::fs::read_dir(dir)
        .expect("output folder")
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.is_dir() && !p.ends_with("ProgramData"))
        .collect();
    out.sort();
    assert!(!out.is_empty(), "no instruments under {}", dir.display());
    out
}

pub fn hardware(inst: &Path) -> Hardware {
    let path = inst.join("Configuration/Lynx.config");
    let text =
        std::fs::read_to_string(&path).unwrap_or_else(|_| panic!("{} missing", path.display()));
    Hardware::from_str(text).expect("Lynx.config parses")
}

fn tools(hw: &Hardware) -> BTreeSet<String> {
    hw.pipette_tools
        .iter()
        .filter_map(|t| t.get("Name").cloned())
        .collect()
}

#[then(regex = r#"^the directories "([^"]+)" and "([^"]+)" differ$"#)]
fn dirs_differ(world: &mut LynxerWorld, a: String, b: String) {
    let (a, b) = (tree(&world.path(&a)), tree(&world.path(&b)));
    assert!(!a.is_empty() && !b.is_empty(), "nothing written");
    assert!(a != b, "both runs wrote identical files");
}

#[then(regex = r#"^every instrument under "([^"]+)" has a Configuration/Lynx.config$"#)]
fn has_hardware(world: &mut LynxerWorld, dir: String) {
    for inst in instruments(&world.path(&dir)) {
        let hw = hardware(&inst);
        assert!(
            !hw.gantry_robot_arms.is_empty(),
            "{}: no arm",
            inst.display()
        );
        assert!(
            !tools(&hw).is_empty(),
            "{}: no pipette tool",
            inst.display()
        );
    }
}

#[then(regex = r#"^every Warp3 file a Lynx.config under "([^"]+)" names exists beside it$"#)]
fn warp3_files_exist(world: &mut LynxerWorld, dir: String) {
    for inst in instruments(&world.path(&dir)) {
        for axis in &hardware(&inst).axes {
            let file = axis.get("IniFile").expect("Axis IniFile");
            let path = inst.join("Configuration").join(file);
            assert!(path.is_file(), "{} names missing {file}", inst.display());
        }
    }
}

#[then(
    regex = r#"^every tool-head suffix in a method under "([^"]+)" names a PipetteTool its instrument declares$"#
)]
fn methods_use_declared_tools(world: &mut LynxerWorld, dir: String) {
    let heads = ["VVP96", "96SV", "24SV", "384SV"];
    for inst in instruments(&world.path(&dir)) {
        let declared = tools(&hardware(&inst));
        let mut seen = 0;
        for (name, bytes) in tree(&inst.join("Methods")) {
            let text = String::from_utf8_lossy(&bytes);
            for head in heads.iter().filter(|h| text.contains(&format!("({h})"))) {
                seen += 1;
                assert!(
                    declared.contains(*head),
                    "{name} uses {head}, declared {declared:?}"
                );
            }
        }
        assert!(seen > 0, "{}: no tool-head steps", inst.display());
    }
}
