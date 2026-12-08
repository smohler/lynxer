//! Method intermediate representation (MIR): a liquid-handling method as a
//! vendor-neutral program over labware, tips and pipetting heads, and a
//! single pass that checks it for semantic errors against the state of
//! every labware over time.
//!
//! This crate knows no vendor. Lowering a vendor's methods into MIR (and,
//! later, raising MIR into another vendor's methods) lives with the code
//! that reads that vendor's files: for Dynamic Devices Lynx, in `lynxer`.
mod check;
mod compare;
pub mod model;
mod query;

pub use check::check;
pub use compare::compare;
pub use model::deck::{Deck, Head, Kind as LabwareKind, Labware, TipKind};
pub use model::difference::{Change, Difference};
pub use model::finding::{Finding, Kind};
pub use model::op::{Liquid, Offset, Op};
pub use model::program::{At, Gap, Node, Program};
pub use query::held;

/// The MIR format version a `.mir` file records. Bump it on any change a
/// reader of an older file could misread.
pub const VERSION: u32 = 2;

/// A program as the JSON a `.mir` file holds.
pub fn to_json(program: &Program) -> String {
    serde_json::to_string_pretty(program).expect("plain data serialises")
}

/// A program from a `.mir` file's JSON.
pub fn from_json(text: &str) -> Result<Program, serde_json::Error> {
    serde_json::from_str(text)
}
