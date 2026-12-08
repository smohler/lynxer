//! The manifest's record of a tip cycle read for a fold: whether its
//! passes are four quadrant passes one 384SV pass can stand in for. Every
//! step on a 384-well plate reaches each quadrant once, a step on a
//! single-well reservoir carries no offset, and a step moves one volume on
//! every pass. Nothing here is re-derived from the methods.
use super::{QUADRANTS, WIDE};
use crate::import::bundle::head::simple::alike;
use crate::model::pass::{Cycle, Liquid, Pass, Unresolved};

/// `<method> step <n>`, as every other finding names a step.
pub(super) fn label(method: &str, step: usize) -> String {
    format!("{} step {step}", method.trim_start_matches("Methods/"))
}

/// Why `cycle` is not one whole stamp for the head `to`.
pub(super) fn whole(cycle: &Cycle, lost: &[Unresolved], to: &str) -> Result<(), String> {
    for pass in &cycle.passes {
        sure(pass, lost)?;
    }
    let passes = &cycle.passes;
    for (n, step) in passes[0].steps.iter().enumerate() {
        let across: Vec<&Liquid> = passes.iter().filter_map(|p| p.steps.get(n)).collect();
        let at = label(&step.method, step.step);
        reach(&at, &across)?;
        let parts = across
            .iter()
            .enumerate()
            .map(|(q, s)| (format!("quadrant {}", q + 1), "volume", volume(s)));
        alike(parts, &format!("{at}: {},", step.command), to)?;
    }
    Ok(())
}

/// What a step moves on one pass, as the distribution shows it.
fn volume(step: &Liquid) -> String {
    let each: Vec<String> = step.volumes.iter().map(f64::to_string).collect();
    each.join("/")
}

/// A pass export could not follow blocks, naming the step it lost.
fn sure(pass: &Pass, lost: &[Unresolved]) -> Result<(), String> {
    let first = pass.steps.first();
    let first = first.map(|s| (s.method.as_str(), s.step, s.command.as_str()));
    let load = pass.load.as_ref();
    let load = load.map(|at| (at.method.as_str(), at.step, "Load Tips"));
    let whole = load.or(first).filter(|_| !pass.unsure.is_empty());
    let whole = whole.map(|at| (at, &pass.unsure));
    let steps = pass.steps.iter().filter(|s| !s.unsure.is_empty());
    let steps = steps.map(|s| ((s.method.as_str(), s.step, s.command.as_str()), &s.unsure));
    let Some(((method, step, command), unsure)) = whole.into_iter().chain(steps).next() else {
        return Ok(());
    };
    let what = unsure.iter().map(|lost| match lost.as_str() {
        "run" => "turn to run",
        "eject" => "tip ejection",
        "tips" => "tipbox",
        other => other,
    });
    let what: Vec<&str> = what.collect();
    let why = lost.iter().find(|u| u.method == method && u.step == step);
    let why = why.map(|u| format!(" ({})", u.why)).unwrap_or_default();
    Err(format!(
        "{}: {command} takes its {} from a variable or a branch only the run knows{why}; lynxer folds quadrant passes into one 384SV stamp only where export could follow every pass",
        label(method, step),
        what.join(", ")
    ))
}

/// Whether one liquid step, across the passes of its cycle, reaches what
/// a single 384SV pass reaches.
fn reach(at: &str, across: &[&Liquid]) -> Result<(), String> {
    let step = across[0];
    let mut spots: Vec<(i64, i64)> = across.iter().map(|s| (s.row, s.column)).collect();
    let shown: Vec<String> = spots.iter().map(|(r, c)| format!("{r} {c}")).collect();
    let (shown, count) = (shown.join(", "), spots.len());
    spots.sort_unstable();
    let four = QUADRANTS.map(|(row, column)| (i64::from(row), i64::from(column)));
    let plain = count == 4 && spots.iter().all(|spot| *spot == (0, 0));
    let dims = (step.rows, step.cols);
    let why = match dims {
        WIDE if spots == four => return Ok(()),
        (1, 1) if plain => return Ok(()),
        WIDE => format!(
            "a 384-well plate, on {count} of four quadrant passes (row and column offsets {shown}); a 384SV fills all four quadrants at once"
        ),
        (1, 1) => format!(
            "a single-well reservoir, on {count} of four quadrant passes (row and column offsets {shown}); a 384SV carries four times the tips"
        ),
        (8, 12) => "a 96-well plate; a 384SV stamps a 384-well plate and would put four tips in each of these wells".to_string(),
        (0, 0) => "which the method places on no nest".to_string(),
        (rows, cols) => format!(
            "labware of {rows}x{cols} wells; lynxer folds quadrant passes on 384-well plates and single-well reservoirs only"
        ),
    };
    Err(format!(
        "{at}: {} works on '{}', {why}",
        step.command, step.plate
    ))
}
