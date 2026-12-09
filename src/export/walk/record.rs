//! What a tree pipettes, pass by pass (`model::pass::Record`), read off
//! its MIR program: a pass from each Load Tips to the Eject Tips that ends
//! it, the liquid ops between, and the program's gaps as the steps the
//! walk could not follow.
use crate::model::pass::{Cycle, Liquid, Pass, Record, Site, Unresolved};
use lynx_mir::{At, Deck, Gap, Node, Op, Program};

/// The passes of `program` grouped into cycles, and its gaps.
pub(crate) fn record(program: &Program) -> Record {
    let (mut passes, mut open) = (Vec::new(), false);
    for node in &program.ops {
        let (kind, liquid) = match &node.op {
            Op::LoadTips { tipbox, .. } => {
                passes.push(loaded(node, tipbox.as_deref()));
                open = true;
                continue;
            }
            Op::EjectTips { .. } => {
                let held = passes.last_mut().filter(|_| open);
                if ejected(held, node) {
                    open = false;
                }
                continue;
            }
            Op::Aspirate(l) => ("Aspirate", l),
            Op::Dispense(l) => ("Dispense", l),
            Op::Mix(l) => ("Mix", l),
            _ => continue,
        };
        poured(
            &mut passes,
            open,
            node,
            moved(node, kind, liquid, &program.deck),
        );
        open = true;
    }
    Record {
        cycles: cycles(passes),
        unresolved: program.gaps.iter().map(unresolved).collect(),
    }
}

/// Add `liquid` to the pass holding tips; liquid with no Load Tips before
/// it opens a pass with none. A step that may not have run is listed once
/// a pass however often the walk met it.
fn poured(passes: &mut Vec<Pass>, open: bool, node: &Node, liquid: Liquid) {
    if !open {
        passes.push(tipless(node));
    }
    let pass = passes.last_mut().expect("opened above");
    if liquid.unsure.is_empty() || !pass.steps.contains(&liquid) {
        pass.steps.push(liquid);
    }
}

fn site(at: &At) -> Site {
    Site {
        method: at.method.clone(),
        step: at.step,
    }
}

/// The labware instance a MIR key names: `name` of `name@nest`.
fn instance(key: &str) -> String {
    key.rsplit_once('@')
        .map_or(key, |(name, _)| name)
        .to_string()
}

fn loaded(node: &Node, tipbox: Option<&str>) -> Pass {
    let run = (!node.sure).then_some("run");
    let tips = tipbox.is_none().then_some("tips");
    Pass {
        tips: tipbox.map(instance).unwrap_or_default(),
        unsure: run.into_iter().chain(tips).map(str::to_string).collect(),
        load: Some(site(&node.at)),
        via: node.calls.iter().map(site).collect(),
        loops: node.loops.iter().map(site).collect(),
        ..Pass::default()
    }
}

/// Liquid moved with no Load Tips before it opens a pass with none.
fn tipless(node: &Node) -> Pass {
    Pass {
        unsure: vec!["tips".to_string()],
        via: node.calls.iter().map(site).collect(),
        loops: node.loops.iter().map(site).collect(),
        ..Pass::default()
    }
}

/// End `pass` at the Eject Tips `node`; whether it ended. Tips that may
/// have gone leave the pass open, and it says so.
fn ejected(pass: Option<&mut Pass>, node: &Node) -> bool {
    let Some(pass) = pass else {
        return false;
    };
    if node.sure {
        pass.eject = Some(site(&node.at));
    } else if !pass.unsure.iter().any(|u| u == "eject") {
        pass.unsure.push("eject".into());
    }
    node.sure
}

fn moved(node: &Node, kind: &str, l: &lynx_mir::Liquid, deck: &Deck) -> Liquid {
    let found = l.labware.as_ref().and_then(|key| {
        let mut labware = deck.labware.iter();
        labware.find(|w| w.name == *key)
    });
    let lost = [
        ("run", !node.sure),
        ("plate", l.labware.is_none()),
        ("row", l.offset.row.is_none()),
        ("column", l.offset.col.is_none()),
        ("volume", l.volume.is_none()),
    ];
    let unsure = lost.iter().filter(|(_, lost)| *lost);
    Liquid {
        method: node.at.method.clone(),
        step: node.at.step,
        command: match l.head.is_empty() {
            true => kind.to_string(),
            false => format!("{kind}({})", l.head),
        },
        plate: l.labware.as_deref().map(instance).unwrap_or_default(),
        rows: found.map_or(0, |w| w.rows),
        cols: found.map_or(0, |w| w.cols),
        row: l.offset.row.unwrap_or(0),
        column: l.offset.col.unwrap_or(0),
        volumes: l.volume.clone().unwrap_or_default(),
        unsure: unsure.map(|(what, _)| what.to_string()).collect(),
    }
}

fn unresolved(gap: &Gap) -> Unresolved {
    Unresolved {
        method: gap.at.method.clone(),
        step: gap.at.step,
        command: gap.what.clone(),
        why: gap.why.clone(),
    }
}

/// Passes in run order, a pass joining the cycle before it when it does
/// the same work somewhere the cycle has not been.
fn cycles(passes: Vec<Pass>) -> Vec<Cycle> {
    let mut out: Vec<Cycle> = Vec::new();
    for pass in passes {
        match out.last_mut() {
            Some(cycle) if joins(cycle, &pass) => cycle.passes.push(pass),
            _ => out.push(Cycle { passes: vec![pass] }),
        }
    }
    out
}

fn joins(cycle: &Cycle, pass: &Pass) -> bool {
    let work = |p: &Pass| -> Vec<(String, String, String)> {
        let steps = p.steps.iter();
        steps
            .map(|s| (s.method.clone(), s.command.clone(), s.plate.clone()))
            .collect()
    };
    let spots =
        |p: &Pass| -> Vec<(i64, i64)> { p.steps.iter().map(|s| (s.row, s.column)).collect() };
    let sure = |p: &Pass| p.unsure.is_empty() && p.steps.iter().all(|s| s.unsure.is_empty());
    let same = work(&cycle.passes[0]) == work(pass) && !pass.steps.is_empty();
    same && sure(pass)
        && cycle
            .passes
            .iter()
            .all(|p| sure(p) && spots(p) != spots(pass))
}
