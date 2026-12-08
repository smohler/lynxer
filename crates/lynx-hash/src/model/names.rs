use std::collections::{BTreeMap, BTreeSet};

/// The names a lab chose, lowercase (MM4 ignores case in variable names,
/// and Windows in file names), with what the vendor defines kept apart.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Names {
    /// Variable names, each hashed whole (`STAGE.input` is one token).
    pub variables: BTreeSet<String>,
    /// Nests, labware, labware instances, tip types and profiles.
    pub names: BTreeSet<String>,
    /// Method and script file stems, and the folders that hold them.
    pub files: BTreeSet<String>,
    /// What MM4 or the vendor defines (commands, parameter keys, devices,
    /// tools, system labware): never hashed, even where a lab reused it.
    pub stop: BTreeSet<String>,
    /// The names and file names with a space in them, longest first: in
    /// running text they are found as text, not as one run of name
    /// characters (`Move Plate,Tip Eject`).
    pub spaced: Vec<String>,
    /// Names a method uses that no input defines (MM4's system tip types
    /// and labware, another workspace's nests): kept as they are.
    pub kept: BTreeSet<String>,
    /// Method, script and folder names that are also vendor words (a
    /// `Methods/Liconic/` folder): hashed only inside a method or script
    /// path, so the device and MM4's own `..\Devices\LiCONiC` keep theirs.
    pub coded: BTreeSet<String>,
    /// The parts of names methods find them by (`Pattern` texts) that are
    /// hashed: the literal in the method and the part in each name alike.
    pub pieces: BTreeSet<String>,
    /// Names a method finds by part, and where in each those parts stand.
    pub parted: BTreeMap<String, Vec<Cut>>,
    /// Parted names a method builds: what stands outside the pieces is the
    /// run's (`_01`, a quadrant) and stays as it is.
    pub built: BTreeSet<String>,
    /// Pattern texts that also find a vendor name or one no input defines:
    /// they stay as written in every piece and parted name.
    pub fixed: BTreeSet<String>,
    /// The run-filled parts of built names that hold a word (three letters
    /// in a row): hashed only with `--strip`, alike wherever they stand
    /// whole (`plate_#n#` finds a labware named `plate_<supplier part no>`).
    pub rests: BTreeSet<String>,
}

/// Part of a name a method works with, and where in a name it must stand
/// for the method to find it there. `built` when the method builds the
/// name around it (`DDX-96-340NF_#n,D2#`): the rest of the name is the
/// run's, not the lab's, and stays as it is.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Pattern {
    pub text: String,
    pub place: Place,
    pub built: bool,
}

/// Where a hashed piece stands in a name, in bytes, and whether a method
/// builds the name around it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Cut {
    pub start: usize,
    pub end: usize,
    pub built: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Place {
    Begin,
    End,
    Anywhere,
}
