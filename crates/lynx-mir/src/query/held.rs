//! What a head's tips hold before each step: what it aspirated since its
//! tips were loaded less what it dispensed, by the first channel. One
//! amount per step, merged over every time the step runs: a step run with
//! the tips holding different amounts holds no one amount. A loop may go
//! round once more than the trace shows, so its last op leads back to its
//! first; an op that may not run leaves the tips as they were or as it
//! left them, so no one amount where those differ.
use crate::model::op::Op;
use crate::model::program::{At, Node, Program};
use std::collections::{BTreeMap, BTreeSet};

/// A volume the tips hold, in uL; `None` when it is not one fixed amount.
type Holds = Option<f64>;

/// What the first channel of `head` holds before each step that has an op.
/// `reached` are steps the run may also reach from where the program does
/// not show (a jump): at the first op at or after one in its method, the
/// tips hold no known amount.
pub fn held(program: &Program, head: &str, reached: &BTreeSet<At>) -> BTreeMap<At, Holds> {
    let nodes = &program.ops;
    let next = edges(nodes);
    let mut before: BTreeMap<At, Holds> = BTreeMap::new();
    if let Some(first) = nodes.first() {
        before.insert(first.at.clone(), Some(0.0));
    }
    for at in entered(nodes, reached) {
        before.insert(at, None);
    }
    let mut changed = !nodes.is_empty();
    while changed {
        changed = false;
        for (n, node) in nodes.iter().enumerate() {
            let Some(&held) = before.get(&node.at) else {
                continue;
            };
            let after = after(node, head, held);
            for &to in &next[n] {
                changed |= merge(&mut before, &nodes[to].at, after);
            }
        }
    }
    before
}

/// Join `held` into what `at` holds before it runs; whether that changed.
fn merge(before: &mut BTreeMap<At, Holds>, at: &At, held: Holds) -> bool {
    let joined = match before.get(at) {
        None => held,
        Some(was) if same(*was, held) => return false,
        Some(None) => return false,
        Some(Some(_)) => None,
    };
    before.insert(at.clone(), joined);
    true
}

fn same(a: Holds, b: Holds) -> bool {
    match (a, b) {
        (Some(a), Some(b)) => (a - b).abs() < 1e-9,
        (a, b) => a.is_none() && b.is_none(),
    }
}

/// The ops each op may lead to: the next in the trace, and for the last op
/// of a run of ops inside a loop, the first of that run.
fn edges(nodes: &[Node]) -> Vec<Vec<usize>> {
    let mut out: Vec<Vec<usize>> = (0..nodes.len())
        .map(|n| (n + 1 < nodes.len()).then_some(n + 1).into_iter().collect())
        .collect();
    let mut open: BTreeMap<&At, usize> = BTreeMap::new();
    for (n, node) in nodes.iter().enumerate() {
        for begin in &node.loops {
            open.entry(begin).or_insert(n);
        }
        let next = nodes.get(n + 1);
        let leaves = |begin: &At| next.is_none_or(|next| !next.loops.contains(begin));
        let ended: Vec<&At> = open.keys().copied().filter(|b| leaves(b)).collect();
        for begin in ended {
            let first = open.remove(begin).expect("listed above");
            out[n].push(first);
        }
    }
    out
}

/// The first op at or after each of `reached`, in the same method.
fn entered(nodes: &[Node], reached: &BTreeSet<At>) -> BTreeSet<At> {
    let after = |r: &At| {
        let later = nodes.iter().map(|n| &n.at);
        let later = later.filter(|at| at.method == r.method && at.step >= r.step);
        later.min_by_key(|at| at.step).cloned()
    };
    reached.iter().filter_map(after).collect()
}

/// What the tips hold after `node` ran, holding `held` before it.
fn after(node: &Node, head: &str, held: Holds) -> Holds {
    let ran = apply(&node.op, head, held);
    match node.sure || same(ran, held) {
        true => ran,
        false => None,
    }
}

fn apply(op: &Op, head: &str, held: Holds) -> Holds {
    let first = |volume: &Option<Vec<f64>>| volume.as_ref().map(|v| v.first().copied());
    match op {
        Op::LoadTips { head: h, .. } | Op::EjectTips { head: h } | Op::ForgetTips { head: h }
            if h == head =>
        {
            Some(0.0)
        }
        Op::Aspirate(l) if l.head == head => {
            let taken = first(&l.volume).flatten();
            held.zip(taken).map(|(h, v)| h + v)
        }
        // A dispense that names no volume empties the tips.
        Op::Dispense(l) if l.head == head => match first(&l.volume) {
            Some(Some(v)) => held.map(|h| (h - v).max(0.0)),
            Some(None) => Some(0.0),
            None => None,
        },
        Op::Opaque { .. } => None,
        _ => held,
    }
}
