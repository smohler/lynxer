//! Which variables a method reads, and whether each was assigned before.
use crate::binding::params;
use crate::variables::reference;
use lynxer::mock::catalog::command;
use lynxer::model::method::{MM4Method, Step};
use std::collections::BTreeSet;

/// Parameters that write their variable rather than read it (MM4 ran each in
/// the tour: TimeStamp then Time past, Info, ForEach, ListParser, User Input).
const WRITES: &[(&str, &str)] = &[
    ("Begin Loop", "VariableName"),
    ("TimeStamp", "VariableName"),
    ("Time past", "_resultVariable"),
    ("Info", "OutputVariable"),
    ("Begin ForEach", "_elementVariable"),
    ("Begin ForEach", "_indexVariable"),
    ("ListParser", "OutputVariable"),
    ("User Input", "VariableName"),
];

/// One open If: what its current arm assigns, what every closed arm
/// assigned, whether an Else has started (else no arm may run), and, for an
/// If on a Begin Loop counter, what any arm assigned.
#[derive(Default)]
struct Frame {
    arm: BTreeSet<String>,
    closed: Option<BTreeSet<String>>,
    otherwise: bool,
    counter: Option<BTreeSet<String>>,
}

/// (variable, assigned-before-this-read) for every variable read, plus all
/// assigned names. What one arm of an If assigns does not count in its
/// other arms: an arm runs on its own condition whether or not the arms
/// above it ran (smohler/lynxer-archive#73), so an Else If reading what the If arm above assigned
/// finds nothing when that arm did not run
/// (tests/data/mm4/MK8753916300972305129-shuffle-else-if.log). After the
/// End If only what every arm assigns counts, and only with an Else, which
/// runs when no arm above it did, so at least one arm runs: else the If may
/// have run no arm
/// (tests/data/mm4/MK15673844187784754099-if-arm-variable.log). An If on a
/// Begin Loop counter is the quadrant ladder: Ifs on 1..4 under a loop from 1
/// until 5 take one arm every turn, so what any arm assigns counts.
pub fn variable_reads(method: &MM4Method) -> (Vec<(String, bool)>, BTreeSet<String>) {
    let (mut all, mut reads) = (BTreeSet::new(), Vec::new());
    let mut frames = vec![Frame::default()];
    let mut counters = BTreeSet::new();
    for step in method.steps() {
        let Some(name) = step.command_name() else {
            continue;
        };
        branch(&mut frames, &name);
        for (var, writes) in references(&name, step) {
            match writes {
                true => {
                    all.insert(var.clone());
                    frames.last_mut().expect("outermost").arm.insert(var);
                }
                false => reads.push((var.clone(), frames.iter().any(|f| f.arm.contains(&var)))),
            }
        }
        let on = step.get_parameter("VariableName").unwrap_or_default();
        match name.as_str() {
            "Begin Loop" => _ = counters.insert(on),
            "If" => frames.push(Frame {
                counter: counters.contains(&on).then(BTreeSet::new),
                ..Frame::default()
            }),
            _ => {}
        }
    }
    (reads, all)
}

/// An Else If or Else starts the open If's next arm; an End If closes it,
/// what every arm assigned joining the arm around it.
fn branch(frames: &mut Vec<Frame>, name: &str) {
    if frames.len() < 2 || !matches!(name, "Else If" | "Else" | "End If") {
        return;
    }
    let top = frames.last_mut().expect("an open If");
    let arm = std::mem::take(&mut top.arm);
    if let Some(any) = top.counter.as_mut() {
        any.extend(arm.iter().cloned());
    }
    top.closed = Some(match top.closed.take() {
        Some(all) => all.intersection(&arm).cloned().collect(),
        None => arm,
    });
    top.otherwise |= name == "Else";
    if name == "End If" {
        let done = frames.pop().expect("an open If");
        let every = match done.counter {
            Some(any) => any,
            None => done.closed.filter(|_| done.otherwise).unwrap_or_default(),
        };
        frames.last_mut().expect("outermost").arm.extend(every);
    }
}

/// (variable, written) for each parameter of `step` naming a variable.
fn references(name: &str, step: &Step) -> Vec<(String, bool)> {
    let Some(cmd) = command(name) else {
        return Vec::new();
    };
    let refs: Vec<(String, Option<&str>)> = cmd
        .expanded_params()
        .into_iter()
        .map(|(n, p)| (n, reference(p)))
        .collect();
    let named = |key: &String| refs.iter().any(|(n, r)| n == key && *r == Some("variable"));
    params(step)
        .into_iter()
        .filter(|(key, value)| !value.is_empty() && named(key))
        .map(|(key, value)| {
            let writes = key == "AssignToVariable" || WRITES.contains(&(cmd.name, key.as_str()));
            (value, writes)
        })
        .collect()
}
