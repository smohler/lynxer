//! What the check found wrong with a program.
use super::program::At;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Finding {
    pub kind: Kind,
    pub at: At,
    pub message: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Kind {
    /// A liquid step on a head that holds no tips.
    NoTips,
    /// Tips loaded on a head that already holds tips.
    TipsLoaded,
    /// Tips ejected from a head that holds none.
    NoTipsToEject,
    /// Tips asked to hold more than their kind does.
    TipOverfill,
    /// A well given more than it holds.
    WellOverflow,
    /// Pipetting into labware whose lid is on.
    Lidded,
    /// A channel asked to hold more than its head's pipettor moves.
    Stroke,
}
