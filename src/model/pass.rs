//! What a method tree pipettes, as `lynxer export` reads it off the tree's
//! MIR program, in the order it runs (tests/features/import/heads.feature, Quadrants and
//! Volumes): every tip cycle, every pass of it, and for each liquid step of
//! a pass the labware, the row and column offset in effect and the volume
//! per well. Written into the manifest so import can tell four quadrant
//! passes from one stamp however the method wrote them. Plain data.
use serde::{Deserialize, Serialize};

/// The walk's findings. `unresolved` names every step where the walk met
/// something only the run knows; nothing in `cycles` is ever a guess.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Record {
    pub cycles: Vec<Cycle>,
    pub unresolved: Vec<Unresolved>,
}

/// Passes that ran one after another doing the same work (the same liquid
/// steps' commands on the same labware of the same method) at offsets no
/// earlier pass of the cycle had: four quadrant passes are one cycle, a
/// plain stamp is a cycle of one pass.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Cycle {
    pub passes: Vec<Pass>,
}

/// One run from a Load Tips to its Eject Tips.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Pass {
    /// The tipbox instance loaded; empty when only the run knows.
    pub tips: String,
    /// What is not known of the pass: `run` (the Load Tips sits in a branch
    /// or loop the walk could not decide), `tips`, `eject` (as `run`, for
    /// the Eject Tips).
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub unsure: Vec<String>,
    /// The Load Tips step; absent when liquid moved with no Load Tips seen.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub load: Option<Site>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub eject: Option<Site>,
    /// The Run Sub steps the walk was inside at the Load Tips, outermost first.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub via: Vec<Site>,
    /// The Begin Loop steps running around the Load Tips, outermost first.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub loops: Vec<Site>,
    pub steps: Vec<Liquid>,
}

/// A step: its method's path under the workspace root and its 0-based index.
#[derive(Debug, Clone, Default, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(default)]
pub struct Site {
    pub method: String,
    pub step: usize,
}

/// One Aspirate, Dispense or Mix as it ran on one pass.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Liquid {
    pub method: String,
    pub step: usize,
    /// The command as written, with its head: `Dispense(96SV)`.
    pub command: String,
    /// The labware instance, and its definition's rows and columns (0 when
    /// the method's resource maps do not place it).
    pub plate: String,
    pub rows: u32,
    pub cols: u32,
    /// The offsets in effect; 0 where the step carries none.
    pub row: i64,
    pub column: i64,
    /// The volume per well: one value when every channel moves the same,
    /// else a value per channel in the step's own channel order.
    /// Empty when the step writes no volume at all, as the fleet's
    /// `Dispense(384SV)` steps do, or when it is `unsure`.
    pub volumes: Vec<f64>,
    /// What is not known of the step: `run`, `plate`, `row`, `column`,
    /// `volume`. The matching field then holds its empty value.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub unsure: Vec<String>,
}

/// A step the walk could not follow, and why.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Unresolved {
    pub method: String,
    pub step: usize,
    pub command: String,
    pub why: String,
}

/// What the walk knows of a variable: its value, or why it has none.
#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    Known(String),
    Lost(String),
}

/// How a run of steps ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Flow {
    Next,
    Break,
    Exit,
    Abort,
    /// A Go To Label or Go To Step at step `from` of the method running,
    /// on its way to step `to` of that method.
    Jump {
        from: usize,
        to: usize,
    },
}
