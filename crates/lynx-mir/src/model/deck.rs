//! What a method runs on: labware instances, tip kinds and pipetting heads.
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Deck {
    pub labware: Vec<Labware>,
    pub tips: Vec<TipKind>,
    pub heads: Vec<Head>,
}

/// A labware instance the methods name, with its definition's shape.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Labware {
    pub name: String,
    pub kind: Kind,
    pub rows: u32,
    pub cols: u32,
    /// An upper bound on what one well holds, in uL; `None` when unknown.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub well_volume: Option<f64>,
    /// For a tipbox, the tip kind it holds.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tip: Option<String>,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Kind {
    #[default]
    Plate,
    Tipbox,
}

/// A tip kind by name and the most it holds, in uL.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct TipKind {
    pub name: String,
    pub capacity: f64,
}

/// A pipetting head: its channels as a grid. `independent` heads move a
/// volume per channel; the others move every channel alike.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Head {
    pub name: String,
    pub rows: u32,
    pub cols: u32,
    pub independent: bool,
    /// The most one channel's pipettor is configured to hold, in uL (Lynx
    /// `MaxVolume`); `None` when unknown.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_volume: Option<f64>,
}
