//! An import planned against one workspace: what blocks, what is reported,
//! and the decisions the user confirms, each with the edits it makes
//! (tests/features/import/carryover.feature). Plain data.

/// One edit to a file of the destination workspace, by path under its root.
#[derive(Debug, Clone, PartialEq)]
pub enum Edit {
    /// Append a record (its XML text) inside the file's `container` element.
    Add {
        file: String,
        container: String,
        record: String,
    },
    /// Swap the `tag` record named `name` for another.
    Replace {
        file: String,
        container: String,
        tag: String,
        name: String,
        record: String,
    },
    /// Write a whole file (a method or a script).
    Write { file: String, bytes: Vec<u8> },
    /// Delete a file an earlier import wrote.
    Delete { file: String },
}

/// A change to the destination the user decides on.
#[derive(Debug, Clone, PartialEq)]
pub enum Decision {
    /// Yes applies the edits; no cancels the import.
    Confirm { prompt: String, edits: Vec<Edit> },
    /// The destination's value stays by default; replace applies the edits.
    Conflict { prompt: String, replace: Vec<Edit> },
    /// The file stays by default; remove applies the edits.
    Remove { prompt: String, edits: Vec<Edit> },
}

impl Edit {
    /// The workspace file the edit changes.
    pub fn file(&self) -> &str {
        match self {
            Edit::Add { file, .. }
            | Edit::Replace { file, .. }
            | Edit::Write { file, .. }
            | Edit::Delete { file } => file,
        }
    }
}

impl Decision {
    pub fn prompt(&self) -> &String {
        match self {
            Decision::Confirm { prompt, .. }
            | Decision::Conflict { prompt, .. }
            | Decision::Remove { prompt, .. } => prompt,
        }
    }
}

/// The planned import.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Install {
    /// The bundle's workspace name (`MK100`), used in renamed definitions.
    pub source: String,
    pub destination: String,
    /// The exported method the bundle's manifest names; empty without one.
    pub method: String,
    /// Findings that stop the import before any prompt.
    pub blocking: Vec<String>,
    /// What lynxer did without asking: placements, tuned plates, reuse.
    pub notes: Vec<String>,
    /// Bundle files that no longer match the manifest written at export.
    pub edited: Vec<String>,
    pub decisions: Vec<Decision>,
    /// Where each bundle nest is placed, by `<worktable>#<nest>`.
    pub nests: std::collections::BTreeMap<String, String>,
    /// Where each bundle file lands and the digest of what lands there.
    pub landed: std::collections::BTreeMap<String, crate::model::receipt::Landed>,
    /// What the destination's methods assign, to keep for the next import.
    pub scans: crate::model::receipt::Scans,
}

/// One labware stack moved from a bundle nest to a destination nest.
#[derive(Debug, Clone, PartialEq)]
pub struct Placed {
    pub worktable: String,
    pub from: String,
    pub to: String,
}

/// One workspace read for an import: every file, and the loaded definitions.
#[derive(Debug, Clone)]
pub struct Side {
    pub files: crate::model::bundle::Files,
    pub data: crate::model::zip::InstrumentData,
    /// The bundle's methods parsed once, by path under the workspace root,
    /// kept in step with their bytes in `files`. Empty for the destination,
    /// whose methods are read only where they are needed.
    pub methods: std::collections::BTreeMap<String, crate::model::method::MM4Method>,
}

/// Renames the bundle's methods take on the destination, old to new.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Rewrites {
    pub locations: std::collections::BTreeMap<String, String>,
    pub labware_ids: std::collections::BTreeMap<String, String>,
    pub labware_names: std::collections::BTreeMap<String, String>,
    /// Table variables added renamed because the destination holds the name.
    pub variables: std::collections::BTreeMap<String, String>,
}
