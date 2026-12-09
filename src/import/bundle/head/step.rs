//! A method rewritten step by step for the other head.
use super::build::{params, plain};
use super::need::Table;
use super::quadrant::{check, origin, passes};
use super::simple::own_tips;
use super::split::split;
use super::tool::{select, wrap, TOOL};
use super::value::{convert, Ctx};
use crate::import::bundle::notice::jumps;
use crate::mock::catalog::command;
use crate::model::head::{Names, Quadrants, Report, Swap};
use crate::model::method::{MM4Method, Step};

/// What every step of one method is rewritten with: the swap, the names
/// a step may hold, the quadrants when each tip cycle is written four
/// times, the steps a fold took out before, and the most a channel of the
/// destination tool holds.
type With<'a> = (
    &'a Swap,
    &'a Names,
    Option<&'a Quadrants>,
    &'a [usize],
    Option<f64>,
);

enum Out {
    Keep,
    Drop,
    New(Box<Step>),
}

/// Rewrite `method` in place; the number of steps changed. Findings that
/// stop the import land in `report.blocking`.
pub(super) fn method(
    method: &mut MM4Method,
    label: &str,
    swap: &Swap,
    names: &Names,
    (quads, folded, max): (Option<&Quadrants>, &[usize], Option<f64>),
    report: &mut Report,
) -> usize {
    let with = (swap, names, quads, folded, max);
    let holds = holds(method, &swap.from, &names.variables);
    let (mut out, mut changed) = each(method.steps(), &holds, label, with, report);
    // Steps a fold took out changed the method as much as one rewritten.
    changed += folded.len();
    if changed > 0 {
        changed += tooled(&mut out, label, with, report);
        let what = format!("{} steps rewritten for {}", swap.from, swap.to);
        crate::import::bundle::notice::flag(&mut out, &what);
        *method.steps_mut() = out;
    }
    changed
}

/// Every step rewritten by itself, and how many changed. A Go To Step
/// that named a step now gone names the one that followed it.
fn each(
    steps: &[Step],
    holds: &[Option<f64>],
    label: &str,
    with: With,
    report: &mut Report,
) -> (Vec<Step>, usize) {
    let mut out = Vec::new();
    let mut changed = 0;
    let mut lands = Vec::with_capacity(steps.len());
    for (n, step) in steps.iter().enumerate() {
        let at = format!("{label} step {}", origin(with.3, n));
        let mut ctx = Ctx {
            at: &at,
            swap: with.0,
            names: with.1,
            quads: with.2,
            held: holds[n],
            notes: &mut report.notes,
        };
        lands.push(out.len());
        match one(step, &mut ctx) {
            Ok(Out::Keep) => out.push(step.clone()),
            Ok(Out::Drop) => changed += 1,
            Ok(Out::New(new)) => {
                out.push(*new);
                changed += 1;
            }
            Err(finding) => {
                report.blocking.push(finding);
                out.push(step.clone());
            }
        }
    }
    let end = out.len();
    jumps(&mut out, |_, target| *lands.get(target).unwrap_or(&end));
    (out, changed)
}

/// What the tips of `head` hold before each step of `method`, as its MIR
/// program says when the method runs by itself over `table`: `None` where
/// that is not one amount. A Label, and a step a Go To Step names, is
/// reached with the tips holding anything.
fn holds(method: &MM4Method, head: &str, table: &Table) -> Vec<Option<f64>> {
    let table = table.iter().map(|(k, v)| (k.clone(), v.clone()));
    let program = crate::export::walk::alone(method, "", table.collect());
    let at = |step| lynx_mir::At {
        method: String::new(),
        step,
    };
    let reached = method.steps().iter().enumerate().filter_map(|(n, step)| {
        let name = step.command_name().unwrap_or_default();
        let target = params(step)
            .into_iter()
            .find(|(key, _)| key == "TargetStep");
        let target = target.and_then(|(_, v)| v.value.trim().parse::<usize>().ok());
        match name.as_str() {
            "Label" => Some(n),
            "Go To Step" => target,
            _ => None,
        }
    });
    let held = lynx_mir::held(&program, head, &reached.map(at).collect());
    let steps = 0..method.steps().len();
    steps.map(|n| held.get(&at(n)).copied().flatten()).collect()
}

/// Split a transfer the tool cannot hold into passes, write each tip cycle
/// once per quadrant where the swap asks for it, then put the destination's
/// tool around the head steps; the steps added.
fn tooled(steps: &mut Vec<Step>, label: &str, with: With, report: &mut Report) -> usize {
    let (to, table) = (&with.0.to, &with.1.variables);
    let split = with
        .4
        .map_or(Ok(0), |max| split(steps, label, to, max, table));
    let added = split.and_then(|split| {
        let cycles = own_tips(steps, label, to)?;
        let quads = match with.2 {
            Some(quads) => passes(steps, label, &cycles, quads, table)?,
            None => 0,
        };
        Ok(split + quads + wrap(steps, label, to)?)
    });
    added.unwrap_or_else(|finding| {
        report.blocking.push(finding);
        0
    })
}

fn one(step: &Step, ctx: &mut Ctx) -> Result<Out, String> {
    let name = step.command_name().unwrap_or_default();
    let Some(base) = name.strip_suffix(&format!("({})", ctx.swap.from)) else {
        return Ok(Out::Keep);
    };
    if let Some(quads) = ctx.quads {
        check(step, ctx.at, &ctx.swap.from, quads, &ctx.names.variables)?;
    }
    let to = &ctx.swap.to;
    if let Some(target) = command(&format!("{base}({to})")) {
        let mut new = convert(step, command(&name), target, ctx)?;
        select(&mut new, &ctx.swap.from, to);
        return Ok(Out::New(Box::new(new)));
    }
    if TOOL.contains(&base) {
        return Ok(Out::Drop);
    }
    match (base, command("Comment")) {
        // Venting changes nothing about what moves where.
        ("Vent", Some(comment)) => {
            let text = format!("lynxer:note:: {name} has no {to} counterpart; removed");
            let note = plain(step, comment, &[("Comment", &text)]);
            Ok(Out::New(Box::new(note)))
        }
        _ => Err(format!(
            "{}: {name} has no {to} counterpart and changes what the method does",
            ctx.at
        )),
    }
}
