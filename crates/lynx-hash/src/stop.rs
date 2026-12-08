//! What MM4 and the vendor define, from lynxer's command catalog: command
//! and device names, parameter keys and the values of parameters that name
//! nothing. A lab's name equal to one of these stays, so a value that
//! means something to MM4 is never hashed.
use crate::collect::LABELS;
use crate::strip::PROSE;
use lynxer::export::uses::reference;
use lynxer::mock::catalog::{COMMANDS, DEVICES};
use std::collections::BTreeSet;

/// Folder and file words MM4 itself uses.
const WORDS: &[&str] = &[
    "none",
    "true",
    "false",
    "methods",
    "scripts",
    "configuration",
    "programdata",
    "labware",
    "lynx",
    "output",
    "processes",
];

/// The vendor's words, lowercase.
pub fn words() -> BTreeSet<String> {
    let mut out: BTreeSet<String> = WORDS.iter().map(|w| w.to_string()).collect();
    for device in DEVICES {
        out.insert(device.name.to_lowercase());
        out.insert(device.class_name.to_lowercase());
    }
    for command in COMMANDS {
        out.insert(command.name.to_lowercase());
        for param in command.params.iter().filter(|p| !p.name.contains('{')) {
            out.insert(param.name.to_lowercase());
            let lab = |(c, p): &&(&str, &str)| *c == command.name && *p == param.name;
            let text = LABELS.iter().chain(PROSE).any(|pair| lab(&pair));
            let plain = reference(param).is_none() && !text;
            out.extend(param.default.filter(|_| plain).map(str::to_lowercase));
        }
    }
    out
}

/// Whether `name` is one a lab chose: not the vendor's, not a number, and
/// long enough to mean something.
pub fn chosen(name: &str, stop: &BTreeSet<String>) -> bool {
    let name = name.trim();
    let marker = name.starts_with(MARKER);
    name.chars().count() >= 2 && name.parse::<f64>().is_err() && !stop.contains(name) && !marker
}

/// The zero-footprint location MM4 stamps on every exported worktable
/// (`WORKTABLESOURCETAG<time>`), which lynxer tells from a nest by name.
const MARKER: &str = "worktablesourcetag";

/// The device names of the catalog: a variable read under one
/// (`Lynx.Left.CurrentTool`) belongs to MM4.
pub fn devices() -> BTreeSet<String> {
    DEVICES.iter().map(|d| d.name.to_lowercase()).collect()
}
