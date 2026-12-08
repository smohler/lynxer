//! The bundle checked against its own manifest: whether its files are the
//! ones export wrote, and what export knew that the files cannot say. A
//! bundle without a manifest has no findings.
use crate::export::manifest::held;
use crate::model::bundle::Uses;
use crate::model::install::Side;
use crate::model::manifest::Manifest;

/// (files changed since export, notes).
pub fn check(
    bundle: &Side,
    manifest: Option<&Manifest>,
    uses: &Uses,
) -> (Vec<String>, Vec<String>) {
    let Some(manifest) = manifest else {
        return (Vec::new(), Vec::new());
    };
    let edited = edited(bundle, manifest);
    let source = &manifest.source;
    let mut notes = Vec::new();
    for file in &manifest.tree.missing {
        notes.push(format!(
            "'{file}' is run by the methods but was not found on {source} at export; the bundle does not hold it"
        ));
    }
    for command in &manifest.uses.unknown {
        notes.push(format!(
            "lynxer {} did not know the '{command}' command; of what it names only its variables were exported",
            manifest.lynxer
        ));
    }
    let reread = reread(&manifest.uses, uses);
    if edited.is_empty() && !reread.is_empty() {
        notes.push(format!(
            "This lynxer reads the bundle's {} differently than lynxer {}, which exported it",
            reread.join(", "),
            manifest.lynxer
        ));
    }
    (edited, notes)
}

/// Every bundle file whose bytes are not the ones the manifest pinned.
fn edited(bundle: &Side, manifest: &Manifest) -> Vec<String> {
    let held = held(&bundle.files);
    let pinned = &manifest.files;
    let gone = pinned.keys().filter(|p| !held.contains_key(*p));
    let mut out: Vec<String> = gone.map(|p| format!("{p} (removed)")).collect();
    for (path, digest) in &held {
        match pinned.get(path) {
            Some(then) if then == digest => {}
            Some(_) => out.push(format!("{path} (changed)")),
            None => out.push(format!("{path} (added)")),
        }
    }
    out.sort();
    out
}

/// The sets an unchanged bundle's methods name now that export read otherwise.
fn reread(then: &Uses, now: &Uses) -> Vec<&'static str> {
    [
        ("labware", then.labware_ids != now.labware_ids),
        ("labware names", then.labware_names != now.labware_names),
        // Export widens these two with what labware and motion profiles name.
        ("tip types", !now.tiptypes.is_subset(&then.tiptypes)),
        ("profiles", !now.profiles.is_subset(&then.profiles)),
        ("variables", then.variables != now.variables),
        ("assigned variables", then.assigned != now.assigned),
        ("worktables", then.worktables != now.worktables),
        ("locations", then.locations != now.locations),
        ("devices", then.devices != now.devices),
        ("heads", then.heads != now.heads),
        ("unknown commands", then.unknown != now.unknown),
    ]
    .into_iter()
    .filter_map(|(name, differs)| differs.then_some(name))
    .collect()
}
