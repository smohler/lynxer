//! The names a lab chose, gathered from every input together, so a name
//! one workspace defines and another only uses hashes alike in both.
//!
//! A nest, labware, tip type or profile is hashed only when an input
//! defines it: one a method names that no input defines lives elsewhere
//! (MM4's system labware in ProgramData, another workspace), and hashing
//! it would break the reference, so it is kept and reported.
use crate::model::{Names, Tree};
use crate::{cut, method, pattern, script, stop, text, xml};
use lynxer::export::uses::{unknown, uses};
use lynxer::model::bundle::Uses;
use lynxer::model::method::MM4Method;
use std::collections::BTreeSet;

/// Every name `trees` hold.
pub fn names(trees: &[Tree]) -> Names {
    let mut found = Names {
        stop: stop::words(),
        ..Names::default()
    };
    let mut devices = stop::devices();
    let mut methods = Vec::new();
    for tree in trees {
        for entry in &tree.entries {
            folders(tree.zipped, &entry.path, &mut found);
            let Some(text) = text::decode(&entry.bytes) else {
                continue;
            };
            let path = format!("{}/{}", tree.name, entry.path);
            file(&path, &text.text, &mut found, &mut devices, &mut methods);
        }
    }
    let used = uses(&methods);
    variables(&methods, &used, &devices, &mut found);
    named(&methods, &used, &mut found);
    labels(&methods, &mut found);
    settle(&mut found, &methods);
    found
}

/// The folders `path` sits in that a lab made: every one below the
/// workspace or ProgramData root (a zip's first folder is that root) but
/// what MM4 installs (`Methods`, `Labware`: stop words, dropped later) and
/// what `Configuration` holds, which Lynx.config names by path.
fn folders(zipped: bool, path: &str, found: &mut Names) {
    let low = path.to_lowercase();
    let mut parts: Vec<&str> = low.split('/').collect();
    parts.pop();
    let from = usize::from(zipped).min(parts.len());
    for part in &parts[from..] {
        if *part == "configuration" || part.starts_with('.') {
            return;
        }
        found.files.insert(part.to_string());
    }
}

/// The vendor's words, numbers, names found by part and names no input
/// defines taken out of what is hashed.
fn settle(found: &mut Names, methods: &[MM4Method]) {
    let stop = found.stop.clone();
    found
        .coded
        .retain(|n| stop.contains(n) && stop::chosen(n, &BTreeSet::new()));
    for set in [&mut found.variables, &mut found.names, &mut found.files] {
        set.retain(|n| stop::chosen(n, &stop));
    }
    found
        .kept
        .retain(|n| stop::chosen(n, &stop) && !found.names.contains(n));
    cut::settle(found, pattern::patterns(methods, &stop));
    let spaced = found.names.iter().chain(&found.files).chain(&found.pieces);
    found.spaced = spaced.filter(|n| n.contains(' ')).cloned().collect();
    found.spaced.sort_by_key(|n| std::cmp::Reverse(n.len()));
}

/// What one file defines, by where it sits and what it is called.
fn file(
    path: &str,
    text: &str,
    found: &mut Names,
    devices: &mut BTreeSet<String>,
    methods: &mut Vec<MM4Method>,
) {
    let low = path.to_lowercase();
    let parts: Vec<&str> = low.split('/').collect();
    let file = parts.last().copied().unwrap_or_default();
    if let Some(at) = parts
        .iter()
        .position(|p| *p == "methods" || *p == "scripts")
    {
        let inside = parts[at + 1..parts.len() - 1].iter().map(|p| p.to_string());
        found.coded.extend(inside.clone());
        found.files.extend(inside);
    }
    let stem = file.rsplit_once('.').map(|(stem, _)| stem.to_string());
    found
        .coded
        .extend(stem.filter(|_| low.ends_with(".met") || low.ends_with(".cs")));
    match file.rsplit_once('.') {
        Some((stem, "met")) => {
            found.files.insert(stem.to_string());
            methods.extend(method::parse(text));
        }
        Some((stem, "cs")) => {
            found.files.insert(stem.to_string());
            let set = script::variables(text);
            found.variables.extend(set.iter().map(|v| v.to_lowercase()));
        }
        _ if text.trim_start().starts_with('<') => config(&low, file, text, found, devices),
        _ => {}
    }
}

/// What an XML file defines. Its `Name`s are the lab's in the variable
/// table, a worktable (nests) and a `User.*` file (labware, tips,
/// profiles); in any other config (devices, tools, axes, system labware)
/// they are the vendor's, as is every `Category` and `ComponentName`.
fn config(low: &str, file: &str, text: &str, found: &mut Names, devices: &mut BTreeSet<String>) {
    let lower = |tag: &str| xml::texts(text, tag).into_iter().map(|n| n.to_lowercase());
    found
        .stop
        .extend(lower("Category").chain(lower("ComponentName")));
    let names = lower("Name");
    let config = file.ends_with(".config");
    if file == "workspacevariables.config" {
        found.variables.extend(names);
    } else if config && (file.starts_with("user.") || file.contains(".worktable")) {
        found.names.extend(names);
    } else if file == "workspace.config" {
        let names: Vec<_> = names.collect();
        devices.extend(names.iter().cloned());
        found.stop.extend(names);
    } else if config && (low.contains("configuration/") || low.contains("programdata/")) {
        found.stop.extend(names);
    }
}

/// The variables the methods assign and read, by the catalog and by MM4's
/// key naming. One a method only reads under a device's name
/// (`Lynx.Left.CurrentTool`) is MM4's, not the lab's.
fn variables(methods: &[MM4Method], used: &Uses, devices: &BTreeSet<String>, found: &mut Names) {
    let device = |v: &String| {
        let first = v.split('.').next().unwrap_or_default().to_lowercase();
        v.contains('.') && devices.contains(&first)
    };
    let low = |v: &String| v.to_lowercase();
    found.variables.extend(used.assigned.iter().map(low));
    found
        .variables
        .extend(used.variables.iter().filter(|v| !device(v)).map(low));
    let steps = methods.iter().flat_map(|m| m.steps());
    let items = steps.flat_map(|s| s.properties.parameters.iter().flat_map(|d| &d.items.items));
    let pairs = items.filter_map(|i| Some((&i.simple.first()?.value, &i.simple.get(1)?.value)));
    let named = pairs.filter(|(k, v)| unknown(k, v).is_some() && !device(v));
    found.variables.extend(named.map(|(_, v)| v.to_lowercase()));
}

/// The nests, labware, tip types and profiles the methods name (kept
/// unless an input defines them), the labware instances they place
/// (always the lab's) and the commands they run (always MM4's).
fn named(methods: &[MM4Method], used: &Uses, found: &mut Names) {
    for set in [
        &used.locations,
        &used.labware_names,
        &used.tiptypes,
        &used.profiles,
    ] {
        found.kept.extend(set.iter().map(|v| v.to_lowercase()));
    }
    let commands = methods
        .iter()
        .flat_map(|m| m.steps())
        .filter_map(|s| s.command_name());
    found.stop.extend(commands.map(|c| c.to_lowercase()));
    let maps = methods.iter().flat_map(|m| &m.resource_maps);
    let elems = maps.flat_map(|m| &m.stacks).flat_map(|s| &s.elements);
    found.names.extend(elems.map(|e| e.name.to_lowercase()));
}

/// Where a method names a label it jumps to: the label step itself and
/// every Go To that targets it, by (command, parameter).
pub const LABELS: &[(&str, &str)] = &[
    ("Label", "Data"),
    ("Go To Label", "TargetLabel"),
    ("If", "GotoLabel"),
    ("Else If", "GotoLabel"),
];

/// The labels the methods jump to, which a lab names (`pressure it`).
fn labels(methods: &[MM4Method], found: &mut Names) {
    for step in methods.iter().flat_map(|m| m.steps()) {
        let command = step.command_name().unwrap_or_default();
        let keys = LABELS.iter().filter(|(c, _)| *c == command);
        let values = keys.filter_map(|(_, key)| step.get_parameter(key));
        found.names.extend(
            values
                .filter(|v| !v.trim().is_empty())
                .map(|v| v.to_lowercase()),
        );
    }
}
