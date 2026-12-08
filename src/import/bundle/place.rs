//! Every nest the bundle's methods use goes to a destination nest: the same
//! name if the destination has it, else a free nest of the same footprint,
//! else any free nest. Waste goes to the destination's waste. A nest an
//! earlier import of the tree placed goes where it went then, while that
//! destination nest is still there: labware set up on the destination deck
//! does not move because the tree gained or lost a nest elsewhere.
use crate::model::configuration::worktable::{MMLocation, WorktableKind};
use crate::model::install::{Placed, Side};
use std::collections::{BTreeMap, BTreeSet};

/// Whether a destination nest can take a bundle nest, in one placement pass.
type Pass = fn(&MMLocation, &MMLocation) -> bool;

/// Footprint tolerance (mm) on Length and Width.
const TOLERANCE: f64 = 2.0;

/// The receipt's key for a bundle nest on a worktable.
pub fn key(worktable: &str, nest: &str) -> String {
    format!("{worktable}#{nest}")
}

/// `pins` holds where earlier imports placed each nest, by [`key`].
pub fn place(
    bundle: &Side,
    dest: &Side,
    worktables: &BTreeSet<String>,
    pins: &BTreeMap<String, String>,
) -> Vec<Placed> {
    let mut out = Vec::new();
    for name in worktables {
        let Some(kind) = WorktableKind::from_name(name) else {
            continue;
        };
        let (Some(ours), Some(theirs)) = (bundle.data.worktable(kind), dest.data.worktable(kind))
        else {
            continue;
        };
        let pinned = |nest: &MMLocation| pins.get(&key(name, &nest.name)).cloned();
        let pinned = ours.locations().iter().map(pinned).collect();
        let to = assign(ours.locations(), theirs.locations(), pinned);
        out.extend(ours.locations().iter().zip(to).filter_map(|(from, to)| {
            Some(Placed {
                worktable: name.clone(),
                from: from.name.clone(),
                to: to?,
            })
        }));
    }
    out
}

/// A destination nest per bundle nest, in the bundle's order. `pinned`
/// holds, per bundle nest, where an earlier import placed it.
fn assign(
    ours: &[MMLocation],
    theirs: &[MMLocation],
    pinned: Vec<Option<String>>,
) -> Vec<Option<String>> {
    let mut taken: BTreeSet<String> = BTreeSet::new();
    let mut to: Vec<Option<String>> = vec![None; ours.len()];
    for (i, (nest, pin)) in ours.iter().zip(pinned).enumerate() {
        let there = |t: &&MMLocation| Some(&t.name) == pin.as_ref() && t.is_waste == nest.is_waste;
        let still = theirs.iter().filter(|t| !is_marker(t)).find(there);
        if let Some(t) = still.filter(|t| t.is_waste || !taken.contains(&t.name)) {
            taken.insert(t.name.clone());
            to[i] = Some(t.name.clone());
        }
    }
    let passes: [Pass; 3] = [
        |a, b| a.name == b.name && a.is_waste == b.is_waste,
        |a, b| !a.is_waste && !b.is_waste && fits(a, b),
        |a, b| a.is_waste == b.is_waste,
    ];
    for pass in passes {
        for (i, nest) in ours.iter().enumerate() {
            if to[i].is_some() {
                continue;
            }
            let free = theirs
                .iter()
                .filter(|t| !is_marker(t))
                .find(|t| (t.is_waste || !taken.contains(&t.name)) && pass(nest, t));
            if let Some(t) = free {
                taken.insert(t.name.clone());
                to[i] = Some(t.name.clone());
            }
        }
    }
    to
}

/// The zero-footprint `WORKTABLESOURCETAG<time>` stamp every export's
/// worktable carries: MM4 does not offer it as a nest, so a stack placed
/// there is missing (tests/data/mm4/MK17532318403586101658-shuffle.log).
pub fn is_marker(l: &MMLocation) -> bool {
    l.name.starts_with("WORKTABLESOURCETAG")
}

/// A nest a labware stack can sit on.
pub fn is_nest(l: &MMLocation) -> bool {
    !l.is_waste && !is_marker(l)
}

/// Whether two nests share a footprint.
pub fn fits(a: &MMLocation, b: &MMLocation) -> bool {
    (a.length - b.length).abs() <= TOLERANCE && (a.width - b.width).abs() <= TOLERANCE
}
