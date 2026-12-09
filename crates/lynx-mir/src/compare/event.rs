//! A program's tip loads and liquid ops as the comparison sees them: by
//! labware instance name and the volume each reached well gets, so a nest
//! move or another head over the same wells compares alike.
use crate::check::geometry::reach;
use crate::check::stroke::{most, range};
use crate::model::deck::Deck;
use crate::model::difference::Event;
use crate::model::op::Op;
use crate::model::program::{Node, Program};
use std::collections::BTreeMap;

/// Every tip load, aspirate, dispense and mix of `program`, in run order.
pub(super) fn events(program: &Program) -> Vec<Event<'_>> {
    let ops = program.ops.iter();
    ops.filter_map(|n| event(&program.deck, n)).collect()
}

/// A labware instance's name without the nest it sits on: `P1` of `P1@N3`.
pub(super) fn named(key: &str) -> &str {
    key.rsplit_once('@').map_or(key, |(name, _)| name)
}

fn event<'a>(deck: &Deck, node: &'a Node) -> Option<Event<'a>> {
    let (what, head, labware, offset, volume) = match &node.op {
        Op::LoadTips {
            head,
            tipbox,
            offset,
        } => ("Load Tips", head, tipbox, *offset, None),
        Op::Aspirate(l) => ("Aspirate", &l.head, &l.labware, l.offset, Some(&l.volume)),
        Op::Dispense(l) => ("Dispense", &l.head, &l.labware, l.offset, Some(&l.volume)),
        Op::Mix(l) => ("Mix", &l.head, &l.labware, l.offset, Some(&l.volume)),
        _ => return None,
    };
    let shape = labware
        .as_deref()
        .and_then(|n| deck.labware.iter().find(|l| l.name == n));
    let head = deck.heads.iter().find(|h| &h.name == head);
    let reached = head.zip(shape).and_then(|(h, l)| reach(h, l, offset));
    let volume = volume.and_then(Option::as_deref);
    Some(Event {
        at: &node.at,
        what,
        // Off the deck, a name is a nest or a plate only the run places: no
        // instance to tell apart, and a nest may be renamed on import.
        labware: shape.map(|l| named(&l.name).to_string()),
        cols: shape.map_or(0, |l| l.cols),
        wells: reached.map(|r| per_well(&r, volume)),
        most: volume
            .filter(|_| matches!(what, "Aspirate" | "Mix"))
            .map(most),
        range: head.and_then(range),
    })
}

/// The volume each reached well gets: the sum over the channels on it;
/// `None` for a well any of whose channels moves what only the run knows.
fn per_well(reach: &[Option<usize>], volume: Option<&[f64]>) -> BTreeMap<usize, Option<f64>> {
    let channel = |i: usize| match volume {
        Some([one]) => Some(*one),
        Some(each) if each.len() == reach.len() => Some(each[i]),
        _ => None,
    };
    let mut out: BTreeMap<usize, Option<f64>> = BTreeMap::new();
    for (i, well) in reach.iter().enumerate() {
        let Some(well) = well else { continue };
        let v = channel(i);
        out.entry(*well)
            .and_modify(|sum| *sum = sum.zip(v).map(|(a, b)| a + b))
            .or_insert(v);
    }
    out
}

/// A well as a person names it: `A1`, row letters then the column number.
pub(super) fn well(index: usize, cols: u32) -> String {
    let cols = cols as usize;
    if cols == 0 {
        return format!("#{}", index + 1);
    }
    let (mut row, col) = (index / cols, index % cols);
    let mut letters = String::new();
    loop {
        letters.insert(0, (b'A' + (row % 26) as u8) as char);
        if row < 26 {
            break;
        }
        row = row / 26 - 1;
    }
    format!("{letters}{}", col + 1)
}
