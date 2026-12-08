//! The stamp template under `--with plates=384|reservoir-to-384`: a stamp
//! onto a 384-well plate. A 384SV (or 24SV) runs one tip cycle with no
//! offsets. A 96-channel head runs four quadrant passes, fresh tips each,
//! written as `--with quadrants=` says: four tip cycles in a row with
//! literal `rowOffset`/`columnOffset`, one cycle in a loop whose Ifs assign
//! the offset variables (LO1000's quadrant method), or that loop
//! in the caller around a Run Sub that pipettes.
mod deck;
mod param;
mod passes;

use super::build::{assemble, refs};
use super::calls::run_sub;
use super::context::Context;
use super::steps::Filler;
use super::templates::Op;
use crate::model::method::Step;
use crate::model::mock::{GeneratedMethod, Instrument};
use crate::model::stamp::{Counters, Deck, Pass, Stamp, Written};
use crate::model::workspace::variables::Variable;
use rand::Rng;

/// Most a runnable quadrant stamp moves, in ul: what a 384-well holds and
/// the smallest 384 tip (30 ul) carries.
const TOP: u32 = 20;

pub(super) fn generate(
    rng: &mut impl Rng,
    inst: &Instrument,
    name: String,
    stamp: Stamp,
) -> GeneratedMethod {
    let ctx = Context::new(inst);
    let (binding, deck) = deck::lay(rng, &ctx, stamp.ends);
    let (estimate_time, smtp, mix) = (rng.gen_bool(0.3), rng.gen_bool(0.5), rng.gen_bool(0.5));
    let mut f = Filler::new(rng, &ctx, &binding, estimate_time);
    f.refs = refs(inst, &name);
    f.draw_spread(inst.dims.varied);
    if ctx.runnable {
        f.volume = Some(f.rng.gen_range(2..=ctx.max_volume.clamp(2, TOP)));
    }
    // Only a 96-channel head needs quadrants to reach every well.
    let written = (ctx.head.channels() == 96).then_some(stamp.written);
    let tool = written != Some(Written::Sub);
    let mut steps = Vec::new();
    open(&mut f, &mut steps, tool);
    let pass = body(&mut f, &mut steps, &deck, written, mix, &name);
    let scripts = close(&mut f, &mut steps, tool);
    let mut variables = std::mem::take(&mut f.refs.added);
    if written == Some(Written::Sub) {
        variables.extend(standing(&deck, &counters(&name)));
    }
    let pass = pass.map(|steps| method(sub(&name), steps, &binding.map, smtp));
    GeneratedMethod {
        scripts,
        variables,
        helpers: pass.into_iter().collect(),
        ..method(name, steps, &binding.map, smtp)
    }
}

/// Where the pass method of `name` lives under `Methods/`.
fn sub(name: &str) -> String {
    format!("Quadrants/{name} Pass")
}

/// The tip cycles, as `written` says. A caller that only loops returns the
/// steps of the pass method it runs.
fn body<R: Rng>(
    f: &mut Filler<'_, R>,
    steps: &mut Vec<Step>,
    deck: &Deck,
    written: Option<Written>,
    mix: bool,
    name: &str,
) -> Option<Vec<Step>> {
    let vars = counters(name);
    match written {
        None => passes::cycle(f, steps, deck, Pass::Whole, mix, &vars),
        Some(Written::Sequence) => {
            (0..4).for_each(|q| passes::cycle(f, steps, deck, Pass::Quadrant(q), mix, &vars))
        }
        Some(Written::Looped) => {
            passes::ladder(f, steps, deck, &vars);
            passes::cycle(f, steps, deck, Pass::Stepped, mix, &vars);
            passes::until(f, steps, &vars);
        }
        Some(Written::Sub) => {
            // The pass holds the tool itself: a Run Sub never runs with one on.
            let mut pass = Vec::new();
            passes::push(f, &mut pass, |f| f.op(Op::LoadTool));
            passes::cycle(f, &mut pass, deck, Pass::Stepped, mix, &vars);
            passes::push(f, &mut pass, |f| f.op(Op::UnloadTool));
            passes::ladder(f, steps, deck, &vars);
            passes::push(f, steps, |f| Some(run_sub(f, &sub(name))));
            passes::until(f, steps, &vars);
            return Some(pass);
        }
    }
    None
}

fn method(
    name: String,
    steps: Vec<Step>,
    map: &crate::model::method::WorktableResourceMap,
    smtp: bool,
) -> GeneratedMethod {
    GeneratedMethod {
        name,
        method: assemble(steps, map, smtp),
        scripts: Vec::new(),
        variables: Vec::new(),
        helpers: Vec::new(),
    }
}

/// `MK.Stamp96SV01.quadrant` and friends: one set per method, so two
/// quadrant stamps in a workspace never share a counter.
fn counters(name: &str) -> Counters {
    let scope = name.replace(' ', "");
    let var = |leaf: &str| format!("MK.{scope}.{leaf}");
    Counters {
        quadrant: var("quadrant"),
        row: var("row"),
        column: var("column"),
        tips: var("tips"),
    }
}

/// What a pass method reads when it is run by itself: the caller steps the
/// offsets and the tipbox, so the workspace holds them at quadrant one.
fn standing(deck: &Deck, vars: &Counters) -> Vec<Variable> {
    let held = [
        (&vars.row, "0"),
        (&vars.column, "0"),
        (&vars.tips, &deck.boxes[0]),
    ];
    let variable = |(name, value): (&String, &str)| Variable {
        name: name.clone(),
        value: value.to_string(),
    };
    held.into_iter().map(|(n, v)| variable((n, v))).collect()
}

/// What the plain stamp opens with: Comment, a storage move where there is
/// a LiCONiC and the method need not run, the tool.
fn open<R: Rng>(f: &mut Filler<'_, R>, out: &mut Vec<Step>, tool: bool) {
    passes::push(f, out, |f| f.op(Op::Comment));
    if !f.ctx.runnable {
        passes::push(f, out, |f| f.op(Op::Storage));
    }
    if tool {
        passes::push(f, out, |f| f.op(Op::LoadTool));
    }
}

/// And closes with: the tool off, a report script unless the method must run.
fn close<R: Rng>(f: &mut Filler<'_, R>, out: &mut Vec<Step>, tool: bool) -> Vec<String> {
    if tool {
        passes::push(f, out, |f| f.op(Op::UnloadTool));
    }
    if f.ctx.runnable {
        return Vec::new();
    }
    passes::push(f, out, |f| f.op(Op::RunScript("StampReport")));
    vec!["StampReport".to_string()]
}
