//! A method as it runs: the deck it runs on and its ops in run order.
use super::deck::Deck;
use super::op::Op;
use serde::{Deserialize, Serialize};

/// One method tree lowered against one workspace. `ops` is the run as far
/// as a reader can know it without running it: loops over known bounds
/// unrolled, Ifs on known values decided, sub-methods inlined. What only the
/// run knows is `None` in an op, an op that may not run is not `sure`, and
/// every place the lowering could not follow is a `gap`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Program {
    pub version: u32,
    /// Who wrote the methods: `lynx` for Dynamic Devices MethodManager 4.
    pub vendor: String,
    /// The workspace the deck is read from.
    pub workspace: String,
    /// The tree's first method, as the vendor names it.
    pub method: String,
    pub deck: Deck,
    pub ops: Vec<Node>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub gaps: Vec<Gap>,
}

/// Where an op came from in the vendor's methods.
#[derive(Debug, Clone, Default, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(default)]
pub struct At {
    pub method: String,
    pub step: usize,
}

/// An op where it came from. `sure` is false when the op sits in a branch
/// or loop the lowering could not decide, so it may not run at all.
/// `calls` are the steps that called into the method the op sits in and
/// `loops` the steps opening the loops running around it, outermost first:
/// the frames of the run, which a trace alone does not show.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Node {
    #[serde(flatten)]
    pub op: Op,
    pub at: At,
    #[serde(default = "yes", skip_serializing_if = "is_yes")]
    pub sure: bool,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub calls: Vec<At>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub loops: Vec<At>,
}

/// A step the lowering could not follow, as the vendor names it, and why.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Gap {
    pub at: At,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub what: String,
    pub why: String,
}

fn yes() -> bool {
    true
}

fn is_yes(b: &bool) -> bool {
    *b
}
