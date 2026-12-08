//! The bundle's files: each workspace file a method tree needs, cut down to
//! the records the tree uses.
use crate::export::errors::ExportError;
use crate::export::prune::prune;
use crate::model::bundle::{Entry, Files, Tree, Uses};
use crate::model::zip::active_system_file;

/// Whether a record stays, given its `Name` and `Id`.
type Filter = Box<dyn Fn(&str, &str) -> bool>;

/// Which records of a file to keep, by the file's path.
enum Keep {
    Copy,
    Records(&'static str, Filter),
}

pub fn slice(files: &Files, tree: &Tree, uses: &Uses) -> Result<Vec<Entry>, ExportError> {
    let mut out = Vec::new();
    for entry in &files.workspace {
        if let Some(keep) = workspace_rule(&entry.path, tree, uses) {
            let path = format!("{}/{}", files.root, entry.path);
            out.extend(apply(entry, keep, path)?);
        }
    }
    for entry in &files.system {
        if let Some(keep) = system_rule(&entry.path, uses) {
            out.extend(apply(entry, keep, format!("ProgramData/{}", entry.path))?);
        }
    }
    Ok(out)
}

fn apply(entry: &Entry, keep: Keep, path: String) -> Result<Option<Entry>, ExportError> {
    let bytes = match keep {
        Keep::Copy => entry.bytes.clone(),
        Keep::Records(tag, keep) => {
            let xml = std::str::from_utf8(&entry.bytes)
                .map_err(|_| ExportError::Encoding(entry.path.clone()))?;
            let kept =
                prune(xml, tag, keep).map_err(|e| ExportError::Xml(entry.path.clone(), e))?;
            if tag == "MMLocation" && !kept.contains("<MMLocation>") {
                return Ok(None);
            }
            kept.into_bytes()
        }
    };
    Ok(Some(Entry { path, bytes }))
}

fn workspace_rule(path: &str, tree: &Tree, uses: &Uses) -> Option<Keep> {
    if tree.methods.iter().chain(&tree.scripts).any(|p| p == path) {
        return Some(Keep::Copy);
    }
    let rule = match path {
        "Workspace.config" => {
            let devices = uses.devices.clone();
            records("Device", move |n, id| {
                devices.contains(n) || devices.contains(&id.to_lowercase())
            })
        }
        "Configuration/Lynx.config" => by_name("PipetteTool", &uses.heads),
        "WorkspaceVariables.config" => by_name("Variable", &uses.variables),
        "CustomScriptReferences.config" if !tree.scripts.is_empty() => Keep::Copy,
        "User.Labware.config" | "User.TipboxType.config" | "User.WasteType.config" => labware(uses),
        "User.TipType.config" => by_name("MMTipType", &uses.tiptypes),
        _ => return profile(path, uses).or_else(|| worktable(path, uses)),
    };
    Some(rule)
}

fn profile(path: &str, uses: &Uses) -> Option<Keep> {
    let tag = match path {
        "User.PipetteScheme.config" => "MMPipetteScheme",
        "User.VVPPressure.config" => "MMPipettePressure",
        "User.MotionProfile.config" => "MMMotionProfile",
        "User.AxisSpeed.config" => "MMAxisSpeed",
        "User.GripperSpeed.config" => "MMGripperSpeed",
        _ => return None,
    };
    Some(by_name(tag, &uses.profiles))
}

/// `Configuration/Lynx.<Left|Right>.Worktable.config`, cut to the bound
/// locations. Complete is a merged view no method binds.
fn worktable(path: &str, uses: &Uses) -> Option<Keep> {
    let kind = path
        .strip_prefix("Configuration/Lynx.")?
        .strip_suffix(".Worktable.config")?;
    (kind != "Complete").then(|| by_name("MMLocation", &uses.locations))
}

fn system_rule(path: &str, uses: &Uses) -> Option<Keep> {
    let name = path.strip_prefix("Labware/")?;
    if active_system_file(name, ".TipType.config") {
        Some(by_name("MMTipType", &uses.tiptypes))
    } else if active_system_file(name, ".TipboxType.config") {
        Some(labware(uses))
    } else {
        None
    }
}

fn labware(uses: &Uses) -> Keep {
    let (ids, names) = (uses.labware_ids.clone(), uses.labware_names.clone());
    records("MMLabware", move |n, id| {
        ids.contains(id) || names.contains(n)
    })
}

fn by_name(tag: &'static str, names: &std::collections::BTreeSet<String>) -> Keep {
    let names = names.clone();
    records(tag, move |n, _| names.contains(n))
}

fn records(tag: &'static str, keep: impl Fn(&str, &str) -> bool + 'static) -> Keep {
    Keep::Records(tag, Box::new(keep))
}
