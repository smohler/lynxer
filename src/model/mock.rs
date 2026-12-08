//! Knobs of one generated instrument (`lynxer mock`) and the in-memory
//! instrument they produce. Plain data; sampled in `crate::mock::dims`,
//! built in `crate::mock::instrument`, written by `crate::mock::write`.
use crate::model::configuration::hardware::{Hardware, TipLoadingDepths};
use crate::model::configuration::warp3::Warp3Config;
use crate::model::configuration::worktable::{ToolFilter, Worktable, WorktableKind};
use crate::model::method::MM4Method;
pub use crate::model::refs::{Refs, Style};
use crate::model::rig::Rig;
use crate::model::user::motion::{
    AxisSpeedCollection, GripperSpeedCollection, MotionProfileCollection,
};
use crate::model::user::pipette::PipetteSchemeCollection;
use crate::model::user::plate::Plates;
use crate::model::user::pressure::VVPPressureCollection;
use crate::model::user::tips::{TipCollection, TipboxCollection};
use crate::model::workspace::iolabels::IoLabels;
use crate::model::workspace::order::InitializeOrder;
use crate::model::workspace::recent::RecentFiles;
use crate::model::workspace::scripts::CustomScriptDependencies;
use crate::model::workspace::settings::WorkspaceSettings;
use crate::model::workspace::variables::WorkspaceVariables;
use crate::model::workspace::MM4Workspace;

/// Tool head; picks the command family (`Aspirate(VVP96)` vs `Aspirate(96SV)`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Head {
    Vvp96,
    Sv96,
    Sv24,
    Sv384,
}

impl Head {
    pub const ALL: [Head; 4] = [Head::Vvp96, Head::Sv96, Head::Sv24, Head::Sv384];

    /// The parenthetical in command names.
    pub fn as_str(&self) -> &'static str {
        match self {
            Head::Vvp96 => "VVP96",
            Head::Sv96 => "96SV",
            Head::Sv24 => "24SV",
            Head::Sv384 => "384SV",
        }
    }

    pub fn parse(s: &str) -> Option<Head> {
        Head::ALL
            .iter()
            .copied()
            .find(|h| h.as_str().eq_ignore_ascii_case(s))
    }

    /// SV heads ride the shared Head Motor; a VVP96 is its own pipettor.
    pub fn is_sv(&self) -> bool {
        *self != Head::Vvp96
    }

    /// Channels the head addresses.
    pub fn channels(&self) -> u32 {
        match self {
            Head::Vvp96 | Head::Sv96 => 96,
            Head::Sv24 => 24,
            Head::Sv384 => 384,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Layout {
    Left,
    Dual,
}

impl Layout {
    pub const ALL: [Layout; 2] = [Layout::Left, Layout::Dual];

    pub fn as_str(&self) -> &'static str {
        match self {
            Layout::Left => "Left",
            Layout::Dual => "Left+Right+Complete",
        }
    }
}

/// Worktable location naming style seen in the fleet.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Naming {
    LocNn,
    Alpha,
    Bravo,
}

impl Naming {
    pub const ALL: [Naming; 3] = [Naming::LocNn, Naming::Alpha, Naming::Bravo];

    pub fn as_str(&self) -> &'static str {
        match self {
            Naming::LocNn => "Loc_NN",
            Naming::Alpha => "lynx_730i_alpha_N",
            Naming::Bravo => "bravo_N",
        }
    }

    pub fn location(&self, n: usize) -> String {
        match self {
            Naming::LocNn => format!("Loc_{n:02}"),
            Naming::Alpha => format!("lynx_730i_alpha_{n}"),
            Naming::Bravo => format!("bravo_{n}"),
        }
    }
}

/// Which read-only vendor definitions ship in `ProgramData/Labware`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Sysdefs {
    Ddx,
    DdiDdx,
    DdxOld,
}

impl Sysdefs {
    pub const ALL: [Sysdefs; 3] = [Sysdefs::Ddx, Sysdefs::DdiDdx, Sysdefs::DdxOld];

    pub fn as_str(&self) -> &'static str {
        match self {
            Sysdefs::Ddx => "ddx",
            Sysdefs::DdiDdx => "ddi-ddx",
            Sysdefs::DdxOld => "ddx-old",
        }
    }
}

/// Older exports omit the newer optional labware fields.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Generation {
    Current,
    Old,
}

impl Generation {
    pub const ALL: [Generation; 2] = [Generation::Current, Generation::Old];

    pub fn as_str(&self) -> &'static str {
        match self {
            Generation::Current => "current",
            Generation::Old => "old",
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Dimensions {
    /// The head the methods use; always one of `rig.tools`.
    pub head: Head,
    pub rig: Rig,
    pub layout: Layout,
    pub naming: Naming,
    /// SBS locations per worktable.
    pub locations: usize,
    /// User plate definitions.
    pub labware: usize,
    /// User tip types.
    pub tips: usize,
    /// `WorkspaceVariables.config` entries.
    pub variables: usize,
    /// Integration devices beyond Core and Lynx (`LiCONiC`, `Lunatic`, `BioShake`).
    pub devices: Vec<String>,
    pub sysdefs: Sysdefs,
    pub generation: Generation,
    /// Root folder `MKnnn Workspace` instead of `MKnnn`.
    pub workspace_name: bool,
    /// Byte order marks on every file.
    pub quirks: bool,
    /// Scripts, Output, Worklists and a nested backup zip.
    pub clutter: bool,
    /// Methods only name what an MM4 test-mode run can resolve.
    pub runnable: bool,
    /// `--with tour`: methods that run every command the rig can (implies `runnable`).
    pub tour: bool,
    /// `--with references`: a value a step could take from a variable sometimes does.
    pub references: bool,
    /// `--with varied-channels`: a quarter of VVP96 methods vary their channels.
    pub varied: bool,
    /// `--with branches`: every arm of an If does work, not only its first.
    pub branches: bool,
    /// `--with wild`: methods drawn outside the templates' rules, kept only
    /// when the MIR check finds nothing (`mock/method/wild.rs`).
    pub wild: bool,
    /// How this workspace's programmer names variables.
    pub style: Style,
    /// `--with plates=` / `quadrants=`: what the stamp template works.
    pub stamp: Option<crate::model::stamp::Stamp>,
}

/// Read-only vendor definitions for one `ProgramData/Labware/<stem>` pair;
/// `decoy` marks the `_old` copy the loaders must skip.
#[derive(Debug, Clone)]
pub struct SystemDefs {
    pub stem: String,
    pub decoy: bool,
    pub tips: TipCollection,
    pub tipboxes: TipboxCollection,
}

/// A generated method with the sub-methods and scripts it depends on.
#[derive(Debug, Clone)]
pub struct GeneratedMethod {
    /// Path under `Methods/` without `.met`, `/`-separated: `Transfer VVP96 01`
    /// or `Prep/Steps/Stamp 96SV 03`.
    pub name: String,
    pub method: MM4Method,
    /// Script stems written under `Scripts/`.
    pub scripts: Vec<String>,
    /// Workspace variables this method added (`--with references`).
    pub variables: Vec<crate::model::workspace::variables::Variable>,
    /// Methods only this one runs (a quadrant pass), written beside it.
    pub helpers: Vec<GeneratedMethod>,
}

/// One generated instrument in memory, before writing.
#[derive(Debug, Clone)]
pub struct Instrument {
    pub name: String,
    /// Folder or zip root: `MK100` or `MK100 Workspace`.
    pub root: String,
    pub dims: Dimensions,
    pub workspace: MM4Workspace,
    pub worktables: Vec<(WorktableKind, Worktable, ToolFilter)>,
    pub plates: Plates,
    pub tipboxes: TipboxCollection,
    pub tips: TipCollection,
    pub system: Vec<SystemDefs>,
    pub schemes: PipetteSchemeCollection,
    pub pressures: VVPPressureCollection,
    pub motions: MotionProfileCollection,
    pub axis_speeds: AxisSpeedCollection,
    pub gripper_speeds: GripperSpeedCollection,
    pub variables: WorkspaceVariables,
    pub settings: WorkspaceSettings,
    pub iolabels: IoLabels,
    pub recent: RecentFiles,
    pub scripts: CustomScriptDependencies,
    pub init_order: InitializeOrder,
    pub tip_load_depths: TipLoadingDepths,
    /// `Configuration/Lynx.config`.
    pub hardware: Hardware,
    /// Warp3 files beside it, by file name.
    pub warp3: Vec<(String, Warp3Config)>,
    pub methods: Vec<GeneratedMethod>,
    /// `Load<n>`/`Unload<n>` per SV tool, written to `Methods/`.
    pub tool_methods: Vec<(String, MM4Method)>,
}
