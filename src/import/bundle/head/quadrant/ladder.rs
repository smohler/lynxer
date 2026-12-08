//! One tip cycle a loop ran four times, a quadrant a turn: a Begin Loop
//! over a counter, Ifs on the counter that assign the offset and tipbox
//! variables, the cycle or a Run Sub to it, Loop Until. Folded, the loop
//! goes with every If on its counter and every assignment in it. A loop
//! that does anything else blocks: its other work cannot be told from the
//! stepping, and would run once where it ran four times.
use super::passes::level;
use super::record::label;
use super::shape::{value, Index, FORMS};
use crate::export::walk::{close, turns};
use crate::import::bundle::head::tool::{depths, name};
use crate::model::head::Fold;
use crate::model::method::Step;
use crate::model::pass::{Pass, Site};
use std::collections::BTreeSet;

/// Record in `fold` the loop around `pass` and what steps the quadrants in
/// it; the cycle (or the Run Sub to it) stays, and its tip steps name the
/// first pass's tipbox.
pub(super) fn stepped(
    pass: &Pass,
    (load, eject): &(Site, Site),
    index: &Index,
    fold: &mut Fold,
) -> Result<(), String> {
    let at = label(&load.method, load.step);
    let begin = pass.loops.last().ok_or(format!(
        "{at}: Load Tips runs four times with no Begin Loop around it; lynxer folds {FORMS}"
    ))?;
    let call = pass.via.iter().rfind(|v| v.method == begin.method);
    let run = match (begin.method == load.method, call) {
        (true, _) => (load.step, eject.step),
        (false, Some(call)) => (call.step, call.step),
        (false, None) => (usize::MAX, usize::MAX),
    };
    let steps = index
        .get(begin.method.as_str())
        .copied()
        .unwrap_or_default();
    let here = label(&begin.method, begin.step);
    let until = four(steps, begin.step, run).ok_or(format!(
        "{here}: lynxer cannot tell that this loop runs its tip cycle once per quadrant, four turns of a counter"
    ))?;
    level(steps, begin.method.trim_start_matches("Methods/"), &[run])?;
    rungs(steps, begin, (run, until), fold)?;
    for site in [load, eject] {
        fold.tips.insert(site.clone(), pass.tips.clone());
    }
    Ok(())
}

/// Everything in the loop from `begin` to `until` beside the tip cycle
/// `run` goes when it only steps the quadrants, with the loop itself.
fn rungs(
    steps: &[Step],
    begin: &Site,
    (run, until): ((usize, usize), usize),
    fold: &mut Fold,
) -> Result<(), String> {
    let counter = value(&steps[begin.step], "VariableName");
    let mut gone = BTreeSet::from([begin.step, until]);
    for n in (begin.step + 1..until).filter(|n| !(run.0..=run.1).contains(n)) {
        let set = rung(&steps[n], &counter);
        let set = set.map_err(|why| format!("{}: {why}", label(&begin.method, n)))?;
        if let Some(variable) = set {
            gone.insert(n);
            fold.stepped
                .extend(Some(variable).filter(|v| !v.is_empty()));
        }
    }
    let method = fold.gone.entry(begin.method.clone()).or_default();
    method.extend(gone);
    fold.stepped.insert(counter);
    Ok(())
}

/// The Loop Until of the Begin Loop at `open`, when the loop runs four
/// turns and `run` sits right inside it, in no If or inner loop. Where the
/// loop closes and how often it turns are the export walk's to say
/// (`export::walk`), so a fold never reads a loop another way than the
/// record of passes did.
fn four(steps: &[Step], open: usize, run: (usize, usize)) -> Option<usize> {
    let end = close(steps, open, steps.len(), "Begin Loop", "Loop Until");
    let until = Some(end).filter(|until| *until < steps.len())?;
    let depth = depths(steps);
    let inside = open < run.0 && run.1 < until && depth[run.0] == depth[open] + 1;
    (inside && turns(&steps[open], &steps[until], 5) == Some(4)).then_some(until)
}

/// A step of the quadrant loop beside its tip cycle: `Some(variable)` when
/// it only steps the quadrants and goes (the variable it assigns, if any),
/// `None` for a Comment, which stays; anything else is other work.
fn rung(step: &Step, counter: &str) -> Result<Option<String>, String> {
    let name = name(step);
    let on = value(step, "VariableName") == counter && value(step, "UseValueVariable") != "True";
    let set = value(step, "AssignToVariable");
    match name.as_str() {
        "If" | "Else If" if on => Ok(Some(String::new())),
        "Else" | "End If" => Ok(Some(String::new())),
        "Expression" | "String Builder" if !set.is_empty() && set != counter => Ok(Some(set)),
        "Comment" => Ok(None),
        _ => Err(format!(
            "{name} runs in the loop that steps the quadrants and does other work than stepping them; lynxer cannot take the loop away around it"
        )),
    }
}
