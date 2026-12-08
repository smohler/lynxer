//! Findings that stop an import before any prompt: a device, tool head or
//! worktable the destination lacks, a head riding an arm the methods do not
//! bind, or too few nests for the bundle's stacks.
use super::place::is_nest;
use crate::export::files::text;
use crate::export::prune::spans;
use crate::model::bundle::{Files, Uses};
use crate::model::configuration::hardware::{Component, Hardware};
use crate::model::configuration::worktable::WorktableKind;
use crate::model::install::Side;
use crate::model::traits::MM4File;
use std::collections::{BTreeMap, BTreeSet};

pub fn blocking(bundle: &Side, dest: &Side, uses: &Uses) -> Vec<String> {
    let mut out = devices(bundle, dest, uses);
    let (tools, theirs) = (tools(&bundle.files), tools(&dest.files));
    for head in uses.heads.iter().filter(|h| tools.contains(*h)) {
        if !theirs.contains(head) {
            out.push(format!(
                "The methods use the {head} head; '{}' has no {head} tool",
                dest.data.name()
            ));
        }
    }
    out.extend(arms(dest, uses));
    for name in &uses.worktables {
        let kind = WorktableKind::from_name(name);
        let Some(theirs) = kind.and_then(|k| dest.data.worktable(k)) else {
            out.push(format!(
                "The methods bind the {name} worktable; '{}' has none",
                dest.data.name()
            ));
            continue;
        };
        let ours = kind.and_then(|k| bundle.data.worktable(k));
        let need = ours.map_or(0, |wt| wt.locations().iter().filter(|l| is_nest(l)).count());
        let have = theirs.locations().iter().filter(|l| is_nest(l)).count();
        if need > have {
            out.push(format!(
                "The methods place labware on {need} nests of the {name} worktable; '{}' has {have} nests",
                dest.data.name()
            ));
        }
    }
    out
}

/// A finding per device the methods address that the destination lacks.
fn devices(bundle: &Side, dest: &Side, uses: &Uses) -> Vec<String> {
    let theirs = &dest.data.workspace.devices.device;
    bundle
        .data
        .workspace
        .devices
        .device
        .iter()
        .filter(|d| uses.devices.contains(&d.name) || uses.devices.contains(&d.id.to_lowercase()))
        .filter(|d| {
            !theirs
                .iter()
                .any(|t| t.id.eq_ignore_ascii_case(&d.id) || t.name == d.name)
        })
        .map(|d| {
            format!(
                "The methods use the {} device; '{}' has no such device",
                d.name,
                dest.data.name()
            )
        })
        .collect()
}

/// Pipette tool names in a workspace's Lynx.config.
pub(super) fn tools(files: &Files) -> BTreeSet<String> {
    let lynx = files
        .workspace
        .iter()
        .find(|e| e.path == "Configuration/Lynx.config");
    let xml = lynx.and_then(|e| text(e).ok()).unwrap_or_default();
    spans(xml, "PipetteTool")
        .unwrap_or_default()
        .into_iter()
        .map(|s| s.name)
        .collect()
}

/// On a dual-worktable destination each tool rides one arm, and a method
/// reaches only the labware of the worktable it binds: a head whose arm
/// the methods do not bind finds none of its plates (Load Tips: "Can not
/// locate a top-most plate", tests/data/mm4/MK8753916300972305129-shuffle-arm.log).
fn arms(dest: &Side, uses: &Uses) -> Vec<String> {
    if dest.data.worktable(WorktableKind::Right).is_none() {
        return Vec::new();
    }
    let arms = tool_arms(&dest.files);
    let bound: Vec<&str> = uses.worktables.iter().map(String::as_str).collect();
    let bound = bound.join(" and ");
    let on = |head: &String| {
        let arm = arms.get(head)?;
        (!uses.worktables.contains(arm)).then(|| {
            format!(
                "The methods run the {head} head on the {bound} worktable; on '{}' the {head} tool rides the {arm} arm",
                dest.data.name()
            )
        })
    };
    uses.heads.iter().filter_map(on).collect()
}

/// Pipette tool name -> the arm (`GantryRobotArm`) it rides, from Lynx.config.
fn tool_arms(files: &Files) -> BTreeMap<String, String> {
    let lynx = files
        .workspace
        .iter()
        .find(|e| e.path == "Configuration/Lynx.config");
    let xml = lynx.and_then(|e| text(e).ok()).unwrap_or_default();
    let Ok(hardware) = <Hardware as MM4File>::from_str(xml) else {
        return BTreeMap::new();
    };
    let arm = |t: &Component| {
        let name = t.get("Name")?.trim().to_string();
        Some((name, t.get("GantryRobotArm")?.trim().to_string()))
    };
    hardware.pipette_tools.iter().filter_map(arm).collect()
}
