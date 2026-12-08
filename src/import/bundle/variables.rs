//! Table variables the bundle's methods read, matched by name and value.
use super::defs::records;
use super::receipt::own;
use crate::model::bundle::Files;
use crate::model::install::{Decision, Edit, Rewrites, Side};
use crate::model::receipt::Installed;
use std::collections::BTreeSet;

const FILE: &str = "WorkspaceVariables.config";

/// The two workspaces' tables and what the receipt knows, for one import.
struct Tables<'a> {
    theirs: Vec<(String, String)>,
    dest: &'a Side,
    prior: &'a Installed,
    src: &'a str,
}

/// Table variables the bundle's methods read. One the destination lacks is
/// added; one it holds with another value, or one the destination's methods
/// assign (MM4 keeps an assigned value in the table), is added as
/// `<name>_<source>` and the imported methods read that instead, so neither
/// workspace's methods change meaning. `assigns` holds the variables the
/// bundle's methods and the destination's methods assign.
pub fn variables(
    bundle: &Side,
    dest: &Side,
    assigns: [&BTreeSet<String>; 2],
    prior: &Installed,
    rw: &mut Rewrites,
) -> Vec<Decision> {
    let [ours_set, theirs_set] = assigns;
    let (theirs, ours) = (table(&dest.files), table(&bundle.files));
    let src = bundle.data.name();
    // Assigned only: renamed so the run does not overwrite the destination's value.
    for name in ours_set.iter().filter(|n| held(&ours, n).is_none()) {
        if held(&theirs, name).is_some() {
            rw.variables.insert(name.clone(), format!("{name}_{src}"));
        }
    }
    let records = records(&bundle.files, FILE, "Variable", false);
    let tables = Tables {
        theirs,
        dest,
        prior,
        src,
    };
    let mut out = Vec::new();
    for (name, old) in ours {
        let Some((_, record)) = records.iter().find(|(n, _)| *n == name) else {
            continue;
        };
        let assigns = |set: &BTreeSet<String>| set.iter().any(|n| n.eq_ignore_ascii_case(&name));
        let written = assigns(theirs_set) && !assigns(ours_set);
        out.extend(one(&tables, [&name, &old, record], written, rw));
    }
    out
}

/// The decision for one bundle variable `[name, value, record]`, if any.
fn one(
    t: &Tables,
    [name, old, record]: [&str; 3],
    written: bool,
    rw: &mut Rewrites,
) -> Option<Decision> {
    let value = moved(old, rw);
    // An earlier import's variable holding an older value, unchanged since.
    let stale = |target: &str| {
        held(&t.theirs, target).is_some_and(|v| v != value)
            && own(t.prior, t.dest, FILE, "Variable", target)
    };
    if !written && stale(name) {
        return Some(update(record, [name, name, old, &value], t.src));
    }
    let mine = held(&t.theirs, name);
    let at = [name, &value, t.src];
    let Some(target) = landing(at, mine.as_ref(), written, &t.theirs, rw) else {
        let renamed = format!("{name}_{}", t.src);
        let ours = rw.variables.get(name) == Some(&renamed) && stale(&renamed);
        return ours.then(|| update(record, [name, &renamed, old, &value], t.src));
    };
    let why = clash(name, mine, written, t.dest.data.name());
    let prompt = format!("Add variable '{target}' = '{value}'{why}");
    let record = rename_variable(record, name, &target, old, &value);
    Some(add_variable(prompt, record))
}

/// Replace the variable `to` an earlier import added with the bundle's
/// record `[from, to, old value, value]`.
fn update(record: &str, [from, to, old, value]: [&str; 4], src: &str) -> Decision {
    Decision::Confirm {
        prompt: format!(
            "Update variable '{to}' = '{value}' (added from {src} before, unchanged since)"
        ),
        edits: vec![Edit::Replace {
            file: FILE.to_string(),
            container: "Variables".to_string(),
            tag: "Variable".to_string(),
            name: to.to_string(),
            record: rename_variable(record, from, to, old, value),
        }],
    }
}

/// The name variable `[name, value, source]` is added under, renamed when
/// the destination holds another value or assigns it; `None` when the
/// destination already holds what the bundle needs.
fn landing(
    [name, value, src]: [&str; 3],
    mine: Option<&String>,
    written: bool,
    theirs: &[(String, String)],
    rw: &mut Rewrites,
) -> Option<String> {
    match mine {
        None if !written => return Some(name.to_string()),
        Some(mine) if mine == value && !written => return None,
        _ => {}
    }
    let renamed = format!("{name}_{src}");
    rw.variables.insert(name.to_string(), renamed.clone());
    held(theirs, &renamed).is_none().then_some(renamed)
}

/// MM4 matches variable names ignoring case: `Plate` holds what `plate` reads
/// (tests/data/mm4/MK2502877348344245060-shuffle-variable-case.log).
fn held(table: &[(String, String)], name: &str) -> Option<String> {
    table
        .iter()
        .find(|(t, _)| t.eq_ignore_ascii_case(name))
        .map(|(_, v)| v.clone())
}

/// Why a variable arrives renamed, for the prompt; empty when it is not.
fn clash(name: &str, mine: Option<String>, written: bool, to: &str) -> String {
    match mine {
        _ if written => format!(" ({to}'s methods assign '{name}')"),
        Some(mine) => format!(" ({to} has '{name}' = '{mine}')"),
        None => String::new(),
    }
}

/// The record named `to`, holding `value` in place of `old`.
fn rename_variable(record: &str, from: &str, to: &str, old: &str, value: &str) -> String {
    let esc = |s: &str| quick_xml::escape::escape(s).into_owned();
    let tag = |t: &str, v: &str| format!("<{t}>{}</{t}>", esc(v));
    record
        .replacen(&tag("Name", from), &tag("Name", to), 1)
        .replacen(&tag("Value", old), &tag("Value", value), 1)
}

/// A variable's value after the import moves what it names: a nest, a
/// labware type, or a labware GUID.
fn moved(value: &str, rw: &Rewrites) -> String {
    [&rw.locations, &rw.labware_names, &rw.labware_ids]
        .into_iter()
        .find_map(|map| map.get(value).cloned())
        .unwrap_or_else(|| value.to_string())
}

pub(super) fn table(files: &Files) -> Vec<(String, String)> {
    crate::export::files::variables(files)
}

fn add_variable(prompt: String, record: String) -> Decision {
    let (file, container) = (FILE.to_string(), "Variables".to_string());
    let edits = vec![Edit::Add {
        file,
        container,
        record,
    }];
    Decision::Confirm { prompt, edits }
}
