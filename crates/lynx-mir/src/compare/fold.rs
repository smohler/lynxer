//! A cycle run as passes over parts of the same labware (a 96-channel
//! head stamping the four quadrants of a 384 plate, which a head exchange
//! folds into one 384SV stamp) compares as the one cycle it adds up to:
//! each op over every well its passes reach, each well with its own
//! volume. Passes are the same ops on the same labware, again and again,
//! each reaching wells none of the earlier passes did.
use crate::model::difference::Event;

/// The longest pass looked for, in ops.
const PASS: usize = 8;

/// `events` with each run of passes as one pass over all their wells.
pub(super) fn folded(events: Vec<Event<'_>>) -> Vec<Event<'_>> {
    let mut out = Vec::with_capacity(events.len());
    let mut i = 0;
    while i < events.len() {
        match passes(&events, i) {
            Some((k, n)) => {
                let mut pass: Vec<Event> = events[i..i + k].to_vec();
                for more in events[i + k..i + k * n].chunks(k) {
                    pass.iter_mut().zip(more).for_each(|(e, m)| join(e, m));
                }
                out.extend(pass);
                i += k * n;
            }
            None => {
                out.push(events[i].clone());
                i += 1;
            }
        }
    }
    out
}

/// The shortest pass length at `i` that repeats, and how many passes.
fn passes(events: &[Event], i: usize) -> Option<(usize, usize)> {
    (1..=PASS).find_map(|k| {
        let mut n = 1;
        while i + (n + 1) * k <= events.len() && fits(events, i, k, n) {
            n += 1;
        }
        (n >= 2).then_some((k, n))
    })
}

/// Whether pass `n` (of length `k` from `i`) does what the first does on
/// wells none of the passes before it reached. A pass may load its tips
/// from another tipbox (a quadrant stamp takes a fresh box a pass).
fn fits(events: &[Event], i: usize, k: usize, n: usize) -> bool {
    (0..k).all(|t| {
        let first = &events[i + t];
        let next = &events[i + n * k + t];
        let (Some(_), Some(wells)) = (&first.wells, &next.wells) else {
            return false;
        };
        let known = first.labware.is_some() && next.labware.is_some();
        let tips = first.what == "Load Tips" && first.labware != next.labware;
        let same = first.what == next.what && known && (tips || first.labware == next.labware);
        let earlier = (0..n).map(|p| &events[i + p * k + t]);
        let earlier = earlier
            .filter(|e| e.labware == next.labware)
            .filter_map(|e| e.wells.as_ref());
        let apart = { earlier }.all(|w| wells.keys().all(|x| !w.contains_key(x)));
        same && !wells.is_empty() && apart
    })
}

/// `more`'s wells added to `into`'s; the most a channel moves at once
/// stays the larger pass. Tips from another tipbox count on after the
/// ones already loaded: what a fold keeps is how many tips go on.
fn join(into: &mut Event, more: &Event) {
    let other = into.labware != more.labware;
    if let (Some(w), Some(m)) = (into.wells.as_mut(), more.wells.as_ref()) {
        let base = match other {
            true => w.keys().max().map_or(0, |k| k + 1),
            false => 0,
        };
        w.extend(m.iter().map(|(k, v)| (*k + base, *v)));
    }
    into.most = into.most.zip(more.most).map(|(a, b)| a.max(b));
}

#[cfg(test)]
mod tests {
    use crate::compare;
    use crate::model::deck::{Deck, Head, Kind, Labware};
    use crate::model::op::{Liquid, Offset, Op};
    use crate::model::program::{At, Node, Program};

    fn deck(heads: Vec<Head>) -> Deck {
        let shape = |name: &str, kind| Labware {
            name: format!("{name}@N"),
            kind,
            rows: 16,
            cols: 24,
            ..Labware::default()
        };
        let labware = vec![
            shape("S", Kind::Plate),
            shape("D", Kind::Plate),
            shape("T", Kind::Tipbox),
        ];
        Deck {
            labware,
            heads,
            ..Deck::default()
        }
    }

    fn head(name: &str, rows: u32, cols: u32) -> Head {
        Head {
            name: name.into(),
            rows,
            cols,
            independent: false,
            max_volume: None,
        }
    }

    /// One tip cycle of `head` at `offset`: load, aspirate from S, dispense into D.
    fn cycle(head: &str, offset: Offset, volume: f64) -> Vec<Op> {
        let liquid = |plate: &str| Liquid {
            head: head.into(),
            labware: Some(format!("{plate}@N")),
            offset,
            volume: Some(vec![volume]),
        };
        let tipbox = Some("T@N".to_string());
        vec![
            Op::LoadTips {
                head: head.into(),
                tipbox,
                offset,
            },
            Op::Aspirate(liquid("S")),
            Op::Dispense(liquid("D")),
            Op::EjectTips { head: head.into() },
        ]
    }

    fn program(head: Head, ops: Vec<Op>) -> Program {
        let at = |step| At {
            method: "m".into(),
            step,
        };
        let node = |(step, op)| Node {
            op,
            at: at(step),
            sure: true,
            calls: Vec::new(),
            loops: Vec::new(),
        };
        let ops = ops.into_iter().enumerate().map(node).collect();
        Program {
            deck: deck(vec![head]),
            ops,
            ..Program::default()
        }
    }

    fn quadrants(volume: [f64; 4]) -> Program {
        let at = |row, col| Offset {
            row: Some(row),
            col: Some(col),
        };
        let spots = [at(0, 0), at(0, 1), at(1, 0), at(1, 1)];
        let ops = spots
            .iter()
            .zip(volume)
            .flat_map(|(o, v)| cycle("96SV", *o, v));
        program(head("96SV", 8, 12), ops.collect())
    }

    #[test]
    fn four_quadrant_passes_compare_as_one_384_stamp() {
        let stamp = program(
            head("384SV", 16, 24),
            cycle("384SV", Offset::default(), 5.0),
        );
        assert_eq!(compare(&quadrants([5.0; 4]), &stamp), Vec::new());
    }

    #[test]
    fn a_quadrant_that_moves_other_volume_still_differs() {
        let stamp = program(
            head("384SV", 16, 24),
            cycle("384SV", Offset::default(), 5.0),
        );
        let found = compare(&quadrants([5.0, 5.0, 7.0, 5.0]), &stamp);
        assert!(!found.is_empty(), "{found:?}");
    }
}
