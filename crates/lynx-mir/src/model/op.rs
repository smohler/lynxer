//! What a method does, one event at a time. `None` is what only the run knows.
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "op", rename_all = "kebab-case")]
pub enum Op {
    /// The head will load tips of this kind.
    SetTips {
        head: String,
        tip: Option<String>,
    },
    LoadTips {
        head: String,
        tipbox: Option<String>,
        #[serde(default)]
        offset: Offset,
    },
    EjectTips {
        head: String,
    },
    /// The head is told it holds no tips (MM4's `Set Tip Type(None)`).
    ForgetTips {
        head: String,
    },
    Aspirate(Liquid),
    Dispense(Liquid),
    /// Up and down in the same wells: needs tips, moves nothing.
    Mix(Liquid),
    LidOff {
        labware: Option<String>,
    },
    LidOn {
        labware: Option<String>,
    },
    /// A step that may change what MIR tracks in ways it cannot follow (a
    /// script, a device): everything known before it is forgotten.
    Opaque {
        what: String,
    },
}

/// One liquid step of a head on a labware. `volume` is per channel in the
/// head's column-major order, a single value when all channels agree,
/// empty when the step names none (a dispense with none dispenses all), and
/// `None` when only the run knows.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Liquid {
    pub head: String,
    pub labware: Option<String>,
    pub offset: Offset,
    pub volume: Option<Vec<f64>>,
}

/// Where the head's first channel sits, in wells from A1.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Offset {
    pub row: Option<i64>,
    pub col: Option<i64>,
}

impl Default for Offset {
    fn default() -> Self {
        Offset {
            row: Some(0),
            col: Some(0),
        }
    }
}
