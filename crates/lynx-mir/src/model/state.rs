//! What the check knows at one point of the run.
use std::collections::BTreeMap;

/// A head's tips. `Unknown` once an op that may not have run touched them.
#[derive(Debug, Clone, PartialEq)]
pub enum Tips {
    Off,
    /// Which channels carry a tip (a load at an offset tips only the
    /// channels over the tipbox), what each holds in uL (`None` once only
    /// the run knows) and the `capacity` of the kind loaded, when known.
    On {
        tipped: Vec<bool>,
        holds: Option<Vec<f64>>,
        capacity: Option<f64>,
    },
    Unknown,
}

#[derive(Debug, Clone, Default)]
pub struct State {
    pub tips: BTreeMap<String, Tips>,
    /// The tip kind each head loads next.
    pub kind: BTreeMap<String, Option<String>>,
    /// The least each well of a labware holds, row-major; absent until
    /// something is dispensed into it.
    pub wells: BTreeMap<String, Vec<f64>>,
    /// Whether the lid is on; absent when unknown.
    pub lids: BTreeMap<String, bool>,
    /// A head the pass has not seen may hold anything: at the start (a
    /// caller or an earlier run may have loaded it) and after an opaque step.
    pub fog: bool,
}
