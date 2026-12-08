//! Lines to steps, and the workspace values their placeholders take.
use super::lines::Line;
use crate::mock::catalog::command;
use crate::mock::method::context::Binding;
use crate::mock::method::steps::Filler;
use crate::model::method::Step;
use crate::model::mock::{Head, Instrument, Layout};
use crate::model::user::plate::Plate;
use rand::seq::SliceRandom;
use rand::Rng;
use std::collections::BTreeMap;

/// Placeholder name -> value.
pub type Vars = BTreeMap<&'static str, String>;

/// Steps for `lines`, skipping commands the catalog lacks for this head.
/// A dual rig's arm gripper (`GripperLeft`) has no catalog entry of its own:
/// its steps take the `(Gripper)` schema and id under the arm's name.
pub fn render<R: Rng>(f: &mut Filler<'_, R>, vars: &Vars, lines: &[Line]) -> Vec<Step> {
    let mut out = Vec::new();
    for (name, kv) in lines {
        let filled = fill_in(name, vars);
        let generic = name.replace("{gripper}", "Gripper");
        let Some(cmd) = command(&filled).or_else(|| command(&fill_in(&generic, vars))) else {
            continue;
        };
        let overrides: Vec<(&str, String)> = kv
            .iter()
            .map(|(k, v)| match *v {
                "{step+3}" => (*k, (out.len() + 3).to_string()),
                v => (*k, fill_in(v, vars)),
            })
            .collect();
        let mut step = f.step(cmd, &overrides);
        for p in &mut step.properties.simple_properties {
            if p.name == "CommandName" {
                p.value = filled.clone();
            }
        }
        out.push(step);
    }
    out
}

fn fill_in(s: &str, vars: &Vars) -> String {
    vars.iter().fold(s.to_string(), |acc, (k, v)| {
        acc.replace(&format!("{{{k}}}"), v)
    })
}

/// A placed plate and its location, three locations with no labware, a plate
/// definition, an IO output the rig labels, and where SPE writes its report.
pub fn vars<R: Rng>(f: &mut Filler<'_, R>, inst: &Instrument) -> Vars {
    let plate = f.instance("Plate");
    let stacks = &f.binding.map.stacks;
    let plate_loc = stacks
        .iter()
        .find(|s| s.elements.iter().any(|e| e.name == plate))
        .map(|s| s.location_name.clone())
        .unwrap_or_else(|| plate.clone());
    let mut free: Vec<String> = f
        .ctx
        .locations
        .iter()
        .filter(|l| {
            !stacks
                .iter()
                .any(|s| &s.location_name == *l && !s.elements.is_empty())
        })
        .cloned()
        .collect();
    free.shuffle(f.rng);
    let at = |i: usize| free.get(i).or(free.first()).cloned().unwrap_or_default();
    let (free1, free2, free3) = (at(0), at(1), at(2));
    let labware = f.ctx.labware.iter().find(|l| l.2 == "Plate");
    let sv = inst.dims.rig.tools.iter().any(|t| *t != Head::Vvp96);
    let spe = format!(
        "C:\\MethodManager4\\Workspaces\\{}\\Output,SPE-Report.CSV,;",
        inst.root
    );
    // A dual rig names each arm's gripper after its arm (`GripperLeft`, as LM1800).
    let gripper = match inst.dims.layout {
        Layout::Left => "Gripper".to_string(),
        Layout::Dual => format!("Gripper{}", f.ctx.worktable),
    };
    Vars::from([
        ("gripper", gripper),
        ("head", f.ctx.head.as_str().to_string()),
        ("wt", f.ctx.worktable.to_string()),
        ("plate", plate),
        ("plate_loc", plate_loc),
        ("free1", free1),
        ("free2", free2),
        ("free3", free3),
        ("labware", labware.map(|l| l.0.clone()).unwrap_or_default()),
        (
            "output",
            if sv { "CoreLock" } else { "VVPTipEject" }.to_string(),
        ),
        ("spe", spe),
    ])
}

/// A placed plate whose labware has a lid, for Get Lid and Put Lid. When
/// none is placed, the first placed plate is re-pointed at a lidded definition.
pub fn lidded(binding: &mut Binding, inst: &Instrument) -> Option<String> {
    let lids: Vec<&Plate> = inst
        .plates
        .plates
        .iter()
        .flatten()
        .filter(|p| p.lid_height > Some(0.0))
        .collect();
    let elems = || binding.map.stacks.iter().flat_map(|s| &s.elements);
    if let Some(e) = elems().find(|e| lids.iter().any(|p| p.id == e.labware_id)) {
        return Some(e.name.clone());
    }
    let lid = lids.first()?;
    let plates: Vec<String> = binding
        .instances
        .iter()
        .filter(|(_, c)| c == "Plate")
        .map(|(n, _)| n.clone())
        .collect();
    let e = binding
        .map
        .stacks
        .iter_mut()
        .flat_map(|s| s.elements.iter_mut())
        .find(|e| plates.contains(&e.name))?;
    (e.labware_name, e.labware_id) = (lid.name.clone(), lid.id.clone());
    binding.wells.insert(e.name.clone(), lid.rows * lid.cols);
    Some(e.name.clone())
}
