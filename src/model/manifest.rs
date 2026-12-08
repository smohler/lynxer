//! A bundle's manifest (`manifest.toml` beside `Workspace.config`): what
//! `lynxer export` learned walking the method tree, kept so `lynxer import`
//! can check the bundle against it instead of trusting a recomputation.
//! Plain data; nothing here varies between two exports of the same tree.
use crate::model::bundle::{Tree, Uses};
use crate::model::pass::Record;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// The manifest's path under the bundle's workspace root.
pub const MANIFEST: &str = "manifest.toml";
/// The bundle's tree as a MIR program on its source workspace's deck.
pub const MIR: &str = "method.mir";

/// The layout of the manifest; raised when a field changes meaning. Format
/// 2 added `passes`; a format-1 manifest loads with the record empty.
pub const FORMAT: u32 = 2;

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Manifest {
    pub format: u32,
    /// The lynxer version that wrote the bundle; its command catalog decided
    /// what each parameter names.
    pub lynxer: String,
    /// The workspace the tree was exported from (`MK100`).
    pub source: String,
    /// The exported method, as a path under the workspace root.
    pub method: String,
    pub tree: Tree,
    pub uses: Uses,
    /// SHA-256 of every other file in the bundle, by its path under the
    /// workspace root (`Methods/...`) or under `ProgramData/`.
    pub files: BTreeMap<String, String>,
    /// Every pass of every tip cycle the tree runs (format 2 on).
    pub passes: Record,
}
