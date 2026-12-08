//! One pipetting head standing in for another on import
//! (tests/features/import/heads.feature). Plain data.
use crate::model::pass::Site as Step;
use std::collections::{BTreeMap, BTreeSet};

/// The head the bundle's methods were written for and the destination's
/// head they are rewritten to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Swap {
    pub from: String,
    pub to: String,
}

/// What a translated step may name: the destination's profiles by kind, and
/// the bundle's table variables no method assigns, with their values.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Names {
    pub schemes: Vec<String>,
    pub pressures: Vec<String>,
    pub motions: Vec<String>,
    pub variables: BTreeMap<String, String>,
}

/// What translating a bundle did, and what stopped it.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Report {
    /// Steps rewritten, added or removed.
    pub steps: usize,
    /// Methods with at least one such step.
    pub methods: usize,
    pub notes: Vec<String>,
    pub blocking: Vec<String>,
    /// Tipboxes of the destination standing in for the bundle's.
    pub tips: Vec<Choice>,
}

/// What a tipbox must fit to load on a destination pipette tool, from the
/// destination's `Configuration/Lynx.config`.
#[derive(Debug, Clone, PartialEq)]
pub struct Tool {
    pub name: String,
    /// `MandrelType`: the key a tip type's `LoadingDepths` names it by.
    pub mandrel: String,
    /// `TipRows` x `TipColumns`: the tipbox format the tool loads.
    pub rows: u32,
    pub cols: u32,
    /// `MaxVolume`: the most a channel holds, when the tool says.
    pub max: Option<f64>,
}

/// A nest of the bundle's methods holding a labware definition: what one
/// tipbox choice covers. Methods that share the worktable share the nest.
#[derive(Debug, Clone, Default, PartialEq, Eq, PartialOrd, Ord)]
pub struct Spot {
    /// Labware definition id.
    pub id: String,
    pub worktable: String,
    pub nest: String,
}

/// A destination tipbox loaded in place of one of the bundle's, which the
/// destination tool cannot load: one per nest, sized for the tip cycles
/// that load from that nest.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Choice {
    /// The destination tool the tips load on.
    pub tool: String,
    /// The bundle's tipbox and the nest it sits on, then its name and tip
    /// type name.
    pub at: Spot,
    pub was: String,
    pub was_tip: String,
    /// The destination's tipbox: definition id, name, tip type name.
    pub id: String,
    pub tipbox: String,
    pub tip: String,
    /// The instances it replaces in the bundle's methods.
    pub sites: Vec<Site>,
}

/// One labware instance on a nest of a method's worktable.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Site {
    pub worktable: String,
    pub nest: String,
    pub instance: String,
}

/// What writing one method's tip cycles once per quadrant needs to know,
/// settled before any step is rewritten (384SV down to a 96-channel head).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Quadrants {
    /// Tipbox instance a cycle loads from -> the instances the second,
    /// third and fourth pass load from, each on a nest of its own.
    pub tips: BTreeMap<String, Vec<String>>,
    /// Labware instance -> rows and columns of its definition.
    pub wells: BTreeMap<String, (u32, u32)>,
}

/// What folding four quadrant passes into one 384SV cycle does to the
/// bundle's methods, settled from the manifest's record before any step is
/// rewritten (a 96-channel head up to 384SV).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Fold {
    /// Method path -> the steps that go: the second, third and fourth pass
    /// written out, or the loop that stepped the quadrants with its Ifs
    /// and assignments.
    pub gone: BTreeMap<String, BTreeSet<usize>>,
    /// The liquid steps of the pass that stays; they lose their offsets.
    pub kept: BTreeSet<Step>,
    /// Load Tips and Eject Tips of a pass a loop stepped -> the tipbox
    /// instance the first pass loaded from.
    pub tips: BTreeMap<Step, String>,
    /// (method path, tipbox instance) the passes that go loaded from.
    pub freed: BTreeSet<(String, String)>,
    /// Variables only the steps that go set: the loop counter, the offset
    /// and tipbox variables.
    pub stepped: BTreeSet<String>,
    /// What the fold decided that the operator should know.
    pub notes: Vec<String>,
}
