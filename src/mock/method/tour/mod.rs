//! `--with tour`: methods that together run every catalog command the
//! workspace's rig can. One method per group (`Tour/Axes`, `Tour/Gripper`,
//! `Tour/<tool>` per tool, `Tour/Storage` with a LiCONiC, `Tour/Logic`) so
//! MM4 reports each on its own, and `Tour/Every Command` runs them all.
mod arm;
mod lines;
mod logic;
mod render;

use super::build::assemble;
use super::calls::run_sub;
use super::context::{bind, Context};
use super::steps::Filler;
use super::templates::Op;
use crate::model::method::Step;
use crate::model::mock::{GeneratedMethod, Head, Instrument};
use rand::Rng;
// Composed workflows render their blocks the way the tour renders its groups.
pub(super) use lines::Line;
pub(super) use render::{lidded, render, vars, Vars};

pub fn add(rng: &mut impl Rng, inst: &mut Instrument) {
    let head = inst.dims.head;
    let mut tour: Vec<GeneratedMethod> = groups(inst)
        .iter()
        .map(|(h, name)| group(rng, inst, *h, name))
        .collect();
    tour.push(group(rng, inst, head, "Leaf"));
    tour.push(group(rng, inst, head, "Every Command"));
    inst.methods.extend(tour);
}

/// (head the group runs with, group name), in the order the tour runs them.
/// Logic runs last: its sub-method tries Exit method.
fn groups(inst: &Instrument) -> Vec<(Head, String)> {
    let head = inst.dims.head;
    let mut out = vec![(head, "Axes".to_string()), (head, "Gripper".to_string())];
    out.extend(
        inst.dims
            .rig
            .tools
            .iter()
            .map(|t| (*t, t.as_str().to_string())),
    );
    if Context::new(inst).devices.contains_key("LiCONiC") {
        out.push((head, "Storage".to_string()));
    }
    out.push((head, "Logic".to_string()));
    out
}

fn group(rng: &mut impl Rng, inst: &Instrument, head: Head, name: &str) -> GeneratedMethod {
    let mut one = inst.clone();
    one.dims.head = head;
    let ctx = Context::new(&one);
    let mut binding = bind(rng, &ctx);
    let lid = (name == "Gripper")
        .then(|| lidded(&mut binding, inst))
        .flatten();
    let mut f = Filler::new(rng, &ctx, &binding, false);
    let mut v = vars(&mut f, inst);
    let lid = lid.unwrap_or_else(|| v["plate"].clone());
    v.insert("lid", lid);
    let steps = body(&mut f, &v, inst, name);
    GeneratedMethod {
        name: format!("Tour/{name}"),
        method: assemble(steps, &binding.map, false),
        scripts: match name {
            "Logic" => vec!["Tour".to_string()],
            _ => Vec::new(),
        },
        variables: Vec::new(),
        helpers: Vec::new(),
    }
}

fn body<R: Rng>(f: &mut Filler<'_, R>, v: &Vars, inst: &Instrument, name: &str) -> Vec<Step> {
    match name {
        "Axes" => {
            let mut out = render(f, v, lines::AXES);
            if inst.dims.rig.barcode_reader {
                out.extend(render(f, v, lines::BARCODE));
            }
            out.extend(render(f, v, lines::AXES_OFF));
            arm::on_arm(&mut out, inst, f.ctx.worktable);
            out
        }
        "Gripper" => render(f, v, lines::GRIPPER),
        "Storage" => render(f, v, lines::STORAGE),
        "Logic" => {
            let mut out = render(f, v, logic::LOGIC);
            out.push(run_sub(f, "Tour/Leaf"));
            out
        }
        "Leaf" => render(f, v, logic::LEAF),
        "Every Command" => groups(inst)
            .iter()
            .map(|(_, g)| run_sub(f, &format!("Tour/{g}")))
            .collect(),
        _ => tool(f, v),
    }
}

/// One tool's commands around a tip cycle the templates already run in MM4.
fn tool<R: Rng>(f: &mut Filler<'_, R>, v: &Vars) -> Vec<Step> {
    use Op::*;
    let mut out: Vec<Step> = f.op(LoadTool).into_iter().collect();
    out.extend(render(f, v, lines::TOOL_ON));
    for op in [LoadTips, Asp(0), Disp(1), MixAt(1)] {
        out.extend(f.op(op));
    }
    if f.ctx.head == Head::Vvp96 {
        out.extend(render(f, v, lines::VVP_ONLY));
    }
    out.extend(f.op(MoveToPlate));
    out.extend(render(f, v, lines::TOOL_MOVE));
    for op in [EjectTips, SetTipNone, UnloadTool] {
        out.extend(f.op(op));
    }
    out.extend(render(f, v, lines::TOOL_OFF));
    out
}
