//! An SV head works with its tool on: Load Tool before each stretch of
//! head steps and Unload Tool after it, outside any loop or If the stretch
//! sits in. Run Sub ends a stretch, so a called method changes its own tool.
use super::build::plain;
use crate::import::bundle::notice::jumps;
use crate::mock::catalog::command;
use crate::model::method::Step;

pub(super) const OPEN: [&str; 3] = ["Begin Loop", "If", "Begin ForEach"];
pub(super) const CLOSE: [&str; 3] = ["Loop Until", "End If", "ForEach Loop"];
/// Ends one arm of an If and starts the next: outside both.
pub(super) const TURN: [&str; 2] = ["Else", "Else If"];
pub(super) const TOOL: [&str; 4] = [
    "Load Tool",
    "Unload Tool",
    "Initialize Tool",
    "Set Tool Type",
];

/// The command a step runs, with its head: `Load Tips(96SV)`.
pub(super) fn name(step: &Step) -> String {
    step.command_name().unwrap_or_default()
}

/// Blocks open around each step; an opener and its closer count as outside.
pub(super) fn depths(steps: &[Step]) -> Vec<usize> {
    let mut depth = 0usize;
    let mut out = Vec::with_capacity(steps.len());
    for step in steps {
        let name = name(step);
        if CLOSE.contains(&name.as_str()) {
            depth = depth.saturating_sub(1);
        }
        let turn = TURN.contains(&name.as_str());
        out.push(depth.saturating_sub(usize::from(turn)));
        if OPEN.contains(&name.as_str()) {
            depth += 1;
        }
    }
    out
}

/// First and last index of each stretch of `head` steps no Run Sub cuts.
fn stretches(steps: &[Step], head: &str) -> Vec<(usize, usize)> {
    let suffix = format!("({head})");
    let mut out: Vec<(usize, usize)> = Vec::new();
    let mut open = false;
    for (n, step) in steps.iter().enumerate() {
        let name = name(step);
        if name == "Run Sub" {
            open = false;
        } else if name.ends_with(&suffix) {
            match out.last_mut().filter(|_| open) {
                Some(last) => last.1 = n,
                None => out.push((n, n)),
            }
            open = true;
        }
    }
    out
}

/// Put the tool on and take it off around every stretch; the steps added.
pub(super) fn wrap(steps: &mut Vec<Step>, label: &str, head: &str) -> Result<usize, String> {
    let load = command(&format!("Load Tool({head})"));
    let unload = command(&format!("Unload Tool({head})"));
    let (Some(load), Some(unload)) = (load, unload) else {
        return Ok(0);
    };
    if steps.iter().any(|s| name(s) == load.name) {
        return Ok(0);
    }
    let depths = depths(steps);
    let stretches = stretches(steps, head);
    // The step each written step was; `None` for a tool change put in.
    let mut was: Vec<Option<usize>> = (0..steps.len()).map(Some).collect();
    for &(first, last) in stretches.iter().rev() {
        let floor = *depths[first..=last].iter().min().unwrap_or(&0);
        let start = (0..=first).rev().find(|&n| depths[n] <= floor);
        let end = (last..depths.len()).find(|&n| depths[n] <= floor);
        let (Some(start), Some(end)) = (start, end) else {
            return Err(format!("{label}: a loop or If is not closed"));
        };
        if let Some(n) = (start..=end).find(|&n| name(&steps[n]) == "Run Sub") {
            return Err(format!(
                "{label} step {n}: Run Sub inside a loop that also pipettes; lynxer cannot place the tool change"
            ));
        }
        let tool = [("selectedTool", head)];
        let like = steps[first].clone();
        steps.insert(end + 1, plain(&like, unload, &tool));
        steps.insert(start, plain(&like, load, &tool));
        was.insert(end + 1, None);
        was.insert(start, None);
    }
    land(steps, &was, load.name);
    Ok(stretches.len() * 2)
}

/// A Go To Step lands on the step it named before the tool changes went
/// in, and still passes the tool change a straight run would: a jump from
/// outside a stretch to its first step lands on the Load Tool, a jump out
/// of a stretch to the step after it on the Unload Tool.
fn land(steps: &mut [Step], was: &[Option<usize>], load: &str) {
    let loads: Vec<bool> = (0..steps.len())
        .map(|n| was[n].is_none() && name(&steps[n]) == load)
        .collect();
    // The Load Tool whose stretch each step sits in.
    let mut on = Vec::with_capacity(was.len());
    let mut open = None;
    for n in 0..was.len() {
        open = if loads[n] { Some(n) } else { open };
        on.push(open);
        open = open.filter(|_| was[n].is_some() || loads[n]);
    }
    let added = was.iter().filter(|w| w.is_none()).count();
    jumps(steps, |here, target| {
        let Some(mut to) = was.iter().position(|w| *w == Some(target)) else {
            return target + added;
        };
        while to > 0 && was[to - 1].is_none() {
            let inside = on[here] == on[to - 1];
            if loads[to - 1] == inside {
                break;
            }
            to -= 1;
        }
        to
    });
}

/// A tool command that named the old head's tool names the new one.
pub(super) fn select(step: &mut Step, from: &str, to: &str) {
    let items = step.properties.parameters.iter_mut();
    for item in items.flat_map(|p| &mut p.items.items) {
        let tool = item.simple.first().map(|k| k.value.as_str()) == Some("selectedTool");
        if let Some(value) = item.simple.get_mut(1).filter(|v| tool && v.value == from) {
            value.value = to.to_string();
        }
    }
}
