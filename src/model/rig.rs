//! Hardware behind `Configuration/Lynx.config`: which pipette tools an
//! instrument carries, on which gantry arms, with which optional parts.
//! Plain data; sampled in `crate::mock::dims`, built in `crate::mock::rig`.
use crate::model::mock::Head;

/// The instrument's hardware choices. `tools` always holds the head the
/// methods use; SV tools share a Head Motor, a VVP96 stands beside them.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Rig {
    /// In `Head::ALL` order.
    pub tools: Vec<Head>,
    /// Magnetic rod tools on the Head Motor beside the SV tools (LM1800).
    pub rods: Vec<Rod>,
    pub barcode_reader: bool,
    pub io_board: bool,
    /// `BarCode Z Mid.xml` instead of `BarCode Z.xml`.
    pub barcode_mid: bool,
}

/// One gantry arm as written: its name, the names of its axes and the
/// tools it carries. `index` offsets controller addresses per arm.
#[derive(Debug, Clone, PartialEq)]
pub struct Arm {
    pub name: String,
    pub x: String,
    pub y: String,
    pub z: String,
    pub barcode: String,
    pub motor: String,
    pub tools: Vec<Head>,
    pub rods: Vec<Rod>,
    pub index: u8,
}

/// A magnetic rod tool: rides the Head Motor and changes like an SV tool,
/// but runs no liquid steps.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Rod {
    Rod96,
    Rod24,
    Rod6,
}

impl Rod {
    pub const ALL: [Rod; 3] = [Rod::Rod96, Rod::Rod24, Rod::Rod6];

    /// The tool name in `Lynx.config`.
    pub fn as_str(&self) -> &'static str {
        match self {
            Rod::Rod96 => "96MagRod",
            Rod::Rod24 => "24MagRod",
            Rod::Rod6 => "6MagRod",
        }
    }

    pub fn parse(s: &str) -> Option<Rod> {
        Rod::ALL.into_iter().find(|r| r.as_str() == s)
    }
}

impl Arm {
    /// SV tools or rods need the Head Motor and its MultiTool axis.
    pub fn has_motor(&self) -> bool {
        !self.rods.is_empty() || self.tools.iter().any(Head::is_sv)
    }
}
