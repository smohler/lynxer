//! Methods that run other methods. Helpers land in folders under `Methods/`,
//! and a method may Run Sub any method before it in call order, so calls
//! never cycle. Filenames are relative to `Methods/`, as the fleet writes them.
use super::build::generate;
use super::context::{bind, Context};
use super::steps::Filler;
use super::templates::Template;
use crate::mock::catalog::command;
use crate::model::method::{MM4Method, Step};
use crate::model::mock::{GeneratedMethod, Instrument};
use rand::seq::SliceRandom;
use rand::Rng;

/// Longest Run Sub chain below any method.
const DEPTH: usize = 3;
const FOLDERS: &[&str] = &[
    "Prep",
    "Wash",
    "Common",
    "QC",
    "Transfers",
    "Prep/Steps",
    "Common/Blocks",
];

/// Add one to three helper methods in folders, then link every method into
/// an acyclic call graph in which each helper is called at least once.
pub fn add(rng: &mut impl Rng, inst: &mut Instrument, template: Option<Template>) {
    let mains = inst.methods.len();
    if mains == 0 {
        return;
    }
    for i in 1..=rng.gen_range(1..=3) {
        let mut helper = generate(rng, inst, mains + i, template);
        let folder = FOLDERS.choose(rng).expect("folders");
        helper.name = format!("{folder}/{}", helper.name);
        let added = helper.variables.iter().cloned();
        inst.variables.variables.variable.extend(added);
        inst.methods.push(helper);
    }
    // Call order: helpers first, so mains (and later helpers) can call them.
    let total = inst.methods.len();
    let order: Vec<usize> = (mains..total).chain(0..mains).collect();
    let calls = graph(rng, total, total - mains, deepest(inst));
    let ctx = Context::new(inst);
    let binding = bind(rng, &ctx);
    let mut planned: Vec<(usize, Vec<Step>)> = Vec::new();
    for (pos, callees) in calls.iter().enumerate() {
        let caller = &inst.methods[order[pos]].method;
        let mut filler = Filler::new(rng, &ctx, &binding, timed(caller));
        let steps = callees
            .iter()
            .map(|&c| run_sub(&mut filler, &inst.methods[order[c]].name))
            .collect();
        planned.push((order[pos], steps));
    }
    for (m, steps) in planned {
        splice(rng, &mut inst.methods[m].method, steps);
    }
    adopt(inst);
}

/// A quadrant pass belongs to its one caller: it joins the workspace after
/// the graph is drawn, so no other method runs it.
fn adopt(inst: &mut Instrument) {
    let take = |m: &mut GeneratedMethod| std::mem::take(&mut m.helpers);
    let passes: Vec<GeneratedMethod> = inst.methods.iter_mut().flat_map(take).collect();
    inst.methods.extend(passes);
}

/// Longest chain the graph may draw: a quadrant pass is one more call
/// below its caller.
fn deepest(inst: &Instrument) -> usize {
    let passes = inst.methods.iter().any(|m| !m.helpers.is_empty());
    DEPTH - usize::from(passes)
}

/// Callees per call-order position, each earlier than its caller.
fn graph(rng: &mut impl Rng, n: usize, helpers: usize, deepest: usize) -> Vec<Vec<usize>> {
    let mut calls: Vec<Vec<usize>> = vec![Vec::new(); n];
    for i in 1..n {
        let open: Vec<usize> = (0..i).filter(|&j| depth(&calls, j) < deepest).collect();
        let k = rng.gen_range(0..=open.len().min(2));
        calls[i] = open.choose_multiple(rng, k).copied().collect();
    }
    for h in 0..helpers {
        if calls.iter().any(|c| c.contains(&h)) {
            continue;
        }
        let takers: Vec<usize> = (h + 1..n)
            .filter(|&i| fits(&calls, i, h, deepest))
            .collect();
        if let Some(&i) = takers.choose(rng) {
            calls[i].push(h);
        }
    }
    calls
}

fn depth(calls: &[Vec<usize>], i: usize) -> usize {
    calls[i]
        .iter()
        .map(|&j| depth(calls, j) + 1)
        .max()
        .unwrap_or(0)
}

/// Whether `caller` may also call `callee` without any chain growing past `deepest`.
fn fits(calls: &[Vec<usize>], caller: usize, callee: usize, deepest: usize) -> bool {
    let mut next = calls.to_vec();
    next[caller].push(callee);
    (0..next.len()).all(|i| depth(&next, i) <= deepest)
}

pub(super) fn run_sub<R: Rng>(filler: &mut Filler<'_, R>, name: &str) -> Step {
    let cmd = command("Run Sub").expect("catalog lacks Run Sub");
    let file = format!("{}.met", name.replace('/', "\\"));
    let overrides = [
        ("Filename", file),
        ("WaitForExecution", "True".to_string()),
        ("InheritWorktable", "False".to_string()),
        ("StatusVariable", String::new()),
        ("MethodLabel", String::new()),
        ("FilenameVariable", String::new()),
    ];
    filler.step(cmd, &overrides)
}

/// Whether the method's steps carry `EstimateTime`, so a Run Sub matches them.
fn timed(method: &MM4Method) -> bool {
    method.steps().first().is_some_and(|s| {
        s.properties
            .simple_properties
            .iter()
            .any(|p| p.name == "EstimateTime")
    })
}

/// Run Sub only where the caller holds no tool and no tips: right after the
/// leading Comment, or at the end.
fn splice(rng: &mut impl Rng, method: &mut MM4Method, calls: Vec<Step>) {
    if calls.is_empty() {
        return;
    }
    let steps = method.steps_mut();
    let start = usize::from(
        steps
            .first()
            .is_some_and(|s| s.command_name().as_deref() == Some("Comment")),
    );
    for step in calls {
        let at = if rng.gen_bool(0.5) {
            start
        } else {
            steps.len()
        };
        steps.insert(at, step);
    }
    let n = method.steps().len().to_string();
    for c in &mut method.properties.collections {
        if c.name == "Steps" {
            c.properties.capacity.value = n.clone();
        }
    }
}
