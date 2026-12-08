//! The steps of a stamp onto a 384-well plate: one tip cycle, and the loop
//! that steps a cycle through the four quadrants.
use super::param::{by_variable, offsets, INT, TEXT};
use crate::mock::catalog::command;
use crate::mock::method::steps::Filler;
use crate::model::catalog::Command;
use crate::model::method::Step;
use crate::model::stamp::{Counters, Deck, Pass, QUADRANTS};
use rand::Rng;

/// Push the step `make` builds, behind whatever its references assign.
pub(super) fn push<R: Rng>(
    f: &mut Filler<'_, R>,
    out: &mut Vec<Step>,
    make: impl FnOnce(&mut Filler<'_, R>) -> Option<Step>,
) {
    if let Some(step) = make(f) {
        out.extend(f.assignments());
        out.push(step);
    }
}

fn named(name: &str) -> &'static Command {
    command(name).unwrap_or_else(|| panic!("catalog lacks {name}"))
}

/// Load Tips, Aspirate, Dispense, now and then a Mix, Eject Tips.
pub(super) fn cycle<R: Rng>(
    f: &mut Filler<'_, R>,
    out: &mut Vec<Step>,
    deck: &Deck,
    pass: Pass,
    mix: bool,
    vars: &Counters,
) {
    let tipbox = match pass {
        Pass::Quadrant(q) => &deck.boxes[q],
        Pass::Whole | Pass::Stepped => &deck.boxes[0],
    };
    let var = (pass == Pass::Stepped).then_some(vars.tips.as_str());
    tips(f, out, "Load Tips", tipbox, var);
    let near = match deck.wide_source {
        true => spot(pass, vars),
        false => Vec::new(),
    };
    liquid(f, out, "Aspirate", &deck.source, &near);
    liquid(f, out, "Dispense", &deck.dest, &spot(pass, vars));
    if mix {
        liquid(f, out, "Mix", &deck.dest, &spot(pass, vars));
    }
    // A runnable method puts its tips back; others drop them in the waste.
    match f.ctx.waste.clone().filter(|_| !f.ctx.runnable) {
        Some(waste) => tips(f, out, "Eject Tips", &waste, None),
        None => tips(f, out, "Eject Tips", tipbox, var),
    }
}

/// The offsets a step on a 384-well plate takes on this pass.
fn spot(pass: Pass, vars: &Counters) -> Vec<(&'static str, &'static str, String)> {
    match pass {
        Pass::Whole => Vec::new(),
        Pass::Quadrant(q) => vec![
            ("rowOffset", INT, QUADRANTS[q].0.to_string()),
            ("columnOffset", INT, QUADRANTS[q].1.to_string()),
        ],
        Pass::Stepped => vec![
            ("rowOffsetVariable", TEXT, vars.row.clone()),
            ("columnOffsetVariable", TEXT, vars.column.clone()),
        ],
    }
}

fn tips<R: Rng>(
    f: &mut Filler<'_, R>,
    out: &mut Vec<Step>,
    verb: &str,
    plate: &str,
    var: Option<&str>,
) {
    let head = f.ctx.head.as_str();
    let cmd = named(&format!("{verb}({head})"));
    let mut over = vec![
        ("plate", plate.to_string()),
        ("plateVariable", plate.to_string()),
    ];
    if verb == "Load Tips" && f.ctx.runnable && head != "VVP96" {
        // Plate picked from the worktable, as the plain templates write it.
        over.push(("commandFlags", "11".to_string()));
    }
    push(f, out, |f| {
        let mut step = f.step(cmd, &over);
        if let Some(var) = var {
            by_variable(&mut step, cmd, var);
        }
        Some(step)
    });
}

fn liquid<R: Rng>(
    f: &mut Filler<'_, R>,
    out: &mut Vec<Step>,
    verb: &str,
    plate: &str,
    at: &[(&str, &str, String)],
) {
    let cmd = named(&format!("{verb}({})", f.ctx.head.as_str()));
    let over = [
        ("plate", plate.to_string()),
        ("plateVariable", plate.to_string()),
    ];
    push(f, out, |f| {
        let mut step = f.step(cmd, &over);
        offsets(&mut step, at);
        Some(step)
    });
}

/// A loop step, written as it stands: a quadrant counter is never drawn
/// as a reference.
fn logic<R: Rng>(f: &mut Filler<'_, R>, out: &mut Vec<Step>, name: &str, over: &[(&str, &str)]) {
    let over: Vec<(&str, String)> = over.iter().map(|(k, v)| (*k, v.to_string())).collect();
    let on = std::mem::replace(&mut f.refs.on, false);
    out.push(f.step(named(name), &over));
    f.refs.on = on;
}

/// Begin Loop over the quadrant counter from 1, and an If per quadrant that
/// assigns the column and row offsets and the tipbox the pass loads.
pub(super) fn ladder<R: Rng>(
    f: &mut Filler<'_, R>,
    out: &mut Vec<Step>,
    deck: &Deck,
    vars: &Counters,
) {
    let counter = vars.quadrant.as_str();
    let begin = [("VariableName", counter), ("VariableValue", "1")];
    logic(f, out, "Begin Loop", &begin);
    for (q, (row, column)) in QUADRANTS.iter().enumerate() {
        let (n, row, column) = ((q + 1).to_string(), row.to_string(), column.to_string());
        let when = [
            ("VariableName", counter),
            ("VariableValue", n.as_str()),
            ("Operator", "=="),
            ("UseValueVariable", "False"),
            ("ValueVariable", ""),
        ];
        logic(f, out, "If", &when);
        for (value, var, kind) in [
            (column.as_str(), &vars.column, "Expression"),
            (row.as_str(), &vars.row, "Expression"),
            (deck.boxes[q].as_str(), &vars.tips, "String Builder"),
        ] {
            let set = [("Expression", value), ("AssignToVariable", var.as_str())];
            logic(f, out, kind, &set);
        }
        logic(f, out, "End If", &[]);
    }
}

/// Loop Until the counter, stepped by one, reaches 5: four passes.
pub(super) fn until<R: Rng>(f: &mut Filler<'_, R>, out: &mut Vec<Step>, vars: &Counters) {
    let end = [
        ("VariableName", vars.quadrant.as_str()),
        ("VariableValue", "5"),
        ("Operator", "=="),
        ("UseValueVariable", "False"),
        ("ValueVariable", ""),
        ("StepSize", "1"),
    ];
    logic(f, out, "Loop Until", &end);
}
