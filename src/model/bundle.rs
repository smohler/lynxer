//! What one method tree uses from its workspace: the plain data `lynxer
//! export` slices a workspace by (tests/features/import/export.feature).
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

/// Every name and id the methods of a tree mention, by what it names.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Uses {
    /// Labware, tipbox and waste GUIDs (resource maps and `labware-id` params).
    pub labware_ids: BTreeSet<String>,
    /// Labware type names (`labware-name` params, resource-map `LabwareName`).
    pub labware_names: BTreeSet<String>,
    pub tiptypes: BTreeSet<String>,
    /// Profile names: pipette schemes, pressures, motion, axis and gripper speeds.
    pub profiles: BTreeSet<String>,
    /// Variables read before the method assigns them.
    pub variables: BTreeSet<String>,
    /// Variables the methods assign (Set Variable, loops, timestamps, ...).
    pub assigned: BTreeSet<String>,
    /// Worktable variants the resource maps bind (`Left`, `Right`).
    pub worktables: BTreeSet<String>,
    pub locations: BTreeSet<String>,
    /// Device GUIDs, lowercase, and device names from resource maps.
    pub devices: BTreeSet<String>,
    /// Tool heads named in command parentheticals (`96SV`, `VVP96`, `Gripper`).
    pub heads: BTreeSet<String>,
    /// Commands the catalog does not know: what their parameters name went unread.
    pub unknown: BTreeSet<String>,
}

/// One file of a workspace: its path under the workspace root (or under
/// `ProgramData/` for system definitions) and its bytes.
#[derive(Debug, Clone, PartialEq)]
pub struct Entry {
    pub path: String,
    pub bytes: Vec<u8>,
}

/// A workspace read whole: its root folder name and every file below it.
#[derive(Debug, Clone, Default)]
pub struct Files {
    pub root: String,
    /// Paths relative to `root`, `/`-separated.
    pub workspace: Vec<Entry>,
    /// Paths relative to the `ProgramData/` sibling.
    pub system: Vec<Entry>,
    /// Workspace files left on disk, read only when asked for: only an
    /// import's destination folder leaves its methods there.
    pub deferred: Option<Deferred>,
}

/// Files of a live workspace folder not read in: the folder, and each
/// file's path under it, `/`-separated.
#[derive(Debug, Clone, Default)]
pub struct Deferred {
    pub dir: std::path::PathBuf,
    pub paths: Vec<String>,
}

/// A method tree found in a workspace: method and script paths relative to
/// the workspace root, plus Run Sub targets that are missing.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Tree {
    pub methods: Vec<String>,
    pub scripts: Vec<String>,
    pub missing: Vec<String>,
}

/// One record of a MethodManager XML file: its direct `Name` and `Id`
/// children and its byte span in the file's text.
#[derive(Debug, Clone, PartialEq)]
pub struct Span {
    pub name: String,
    pub id: String,
    pub start: usize,
    pub end: usize,
}
