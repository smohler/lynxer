//! What `lynxer import --bundle` left in a workspace, kept in the workspace
//! (`.lynxer/receipt.toml`) so the next import of the same method tree can
//! tell its own earlier work from the workspace's own files. Plain data.
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

/// The receipt's path under the workspace root.
pub const RECEIPT: &str = ".lynxer/receipt.toml";

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Receipt {
    pub install: Vec<Installed>,
}

/// One method tree imported from one source workspace.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Installed {
    pub source: String,
    /// The exported method, as the bundle's manifest names it.
    pub method: String,
    /// Where each bundle file landed, by its path in the bundle.
    pub files: BTreeMap<String, Landed>,
    /// Where each bundle nest was placed, by `<worktable>#<nest>`. A nest
    /// the tree later drops keeps its entry, so it returns to the same place.
    pub nests: BTreeMap<String, String>,
    /// Definitions and variables lynxer added or replaced, as `<file>#<name>`,
    /// with the SHA-256 of the record written, whitespace aside.
    pub records: BTreeMap<String, String>,
    /// Conflicts answered "keep", by prompt, with the digest of what the
    /// bundle offered: the same offer is not made twice.
    pub kept: BTreeMap<String, String>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Landed {
    /// The path in the workspace (`Methods/X (MK100).met` when renamed).
    pub at: String,
    /// SHA-256 of the bytes lynxer wrote there.
    pub digest: String,
}

/// The path, under the workspace root, of what lynxer already read out of
/// the workspace's methods.
pub const SCANS: &str = ".lynxer/assigned.toml";

/// The variables each workspace method assigns, by the SHA-256 of the
/// method file, so an import parses only the methods that changed since the
/// last one. Thrown away when another lynxer version wrote it.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Scans {
    pub lynxer: String,
    pub methods: BTreeMap<String, BTreeSet<String>>,
    /// Each method file as it was when hashed, by its path under the
    /// workspace root: a file that still matches is not hashed again.
    pub seen: BTreeMap<String, Seen>,
}

/// A method file's size and modification time (nanoseconds since the Unix
/// epoch) when it was hashed, and the digest it had.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Seen {
    pub len: u64,
    pub modified: u64,
    pub digest: String,
}
