//! A 384SV method written for a 96-channel head
//! (tests/features/import/heads.feature, "Quadrants"). A 384SV reaches
//! every well of a 384-well plate at once; a 96-channel head reaches one
//! well in four, and the other three by stepping one well down, one across
//! or both. So each tip cycle (Load Tips, its liquid steps, Eject Tips) is
//! written four times: every step on a 384-well plate takes the pass's
//! literal `rowOffset` and `columnOffset`, a step on a single-well
//! reservoir takes none, and each pass loads fresh tips from a tipbox of
//! its own, on a nest the method leaves empty.
//!
//! The other way, four quadrant passes of a 96-channel head fold into one
//! 384SV cycle with no offset (`fold`), read off the manifest's record of
//! passes (`plan`, `record`) however the method wrote them (`shape`,
//! `ladder`).
mod fold;
mod ladder;
mod nests;
mod passes;
mod plan;
mod record;
mod shape;

pub(super) use fold::fold;
pub(super) use nests::{nests, spread};
pub(super) use passes::{check, land, passes};
pub(super) use plan::record;

use super::need::{instance, Table, LIQUID};
use crate::model::head::{Quadrants, Swap};
use crate::model::method::Step;

/// (row, column) offset of each pass, in the order the passes run.
const QUADRANTS: [(u8, u8); 4] = [(0, 0), (0, 1), (1, 0), (1, 1)];
/// Rows and columns of the plate a 384SV fills in one pass.
const WIDE: (u32, u32) = (16, 24);

/// Whether `swap` takes 384SV work down to a 96-channel head.
pub(super) fn down(swap: &Swap) -> bool {
    swap.from == "384SV" && matches!(swap.to.as_str(), "96SV" | "VVP96")
}

/// Whether `swap` folds a 96-channel head's quadrant passes up to 384SV.
fn up(swap: &Swap) -> bool {
    swap.to == "384SV" && matches!(swap.from.as_str(), "96SV" | "VVP96")
}

/// The index a step now at `n` had in the method as the bundle wrote it,
/// before a fold took the steps `gone` (ascending) out: findings name
/// steps where whoever exported the method finds them.
pub(super) fn origin(gone: &[usize], n: usize) -> usize {
    gone.iter()
        .fold(n, |at, gone| at + usize::from(*gone <= at))
}

/// The labware instance a step works on, among those the method places.
fn labware(step: &Step, quads: &Quadrants, table: &Table) -> Option<String> {
    instance(step, table, |name| quads.wells.contains_key(name))
}
