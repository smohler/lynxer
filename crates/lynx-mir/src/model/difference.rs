//! Where a destination program does other work than its source: the same
//! method tree lowered on the workspace it was exported from and on the one
//! it was imported into. Plain data.
use super::program::At;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Difference {
    pub kind: Change,
    /// The op on the source program; `None` for an op only the destination has.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source: Option<At>,
    /// The op on the destination program; `None` for an op it lost.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub destination: Option<At>,
    pub message: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Change {
    /// A well is given or drawn a different volume.
    VolumeDiffers,
    /// The op reaches other wells (or tips) than it did.
    WellsDiffer,
    /// An op of the source the destination does not run.
    OpMissing,
    /// An op the destination runs that the source did not.
    OpAdded,
    /// A step the lowering could not follow on the destination only.
    NewGap,
    /// A channel moves more than the destination head holds, though not
    /// more than the source head did.
    Stroke,
}

/// A tip load or liquid op as the comparison sees it: what it does, on
/// which labware by instance name (no nest; `None` off the deck), and the volume each well it
/// reaches gets; `wells` is `None` when the reach is unknown, a well's
/// volume `None` when only the run knows it (always for a tip load).
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Event<'a> {
    pub at: &'a At,
    pub what: &'static str,
    pub labware: Option<String>,
    pub cols: u32,
    pub wells: Option<BTreeMap<usize, Option<f64>>>,
    /// The most one channel moves in this op, for an Aspirate or Mix.
    pub most: Option<f64>,
    /// The most one channel of the op's head holds; `None` when unknown.
    pub range: Option<f64>,
}
