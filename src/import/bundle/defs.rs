//! Tip types and profiles, matched by name: one the destination lacks is
//! added, one it holds with different values stays the destination's unless
//! the user replaces it, and one an earlier import added that nobody
//! changed since is updated.
use super::receipt::own;
use crate::export::files::text;
use crate::export::prune::spans;
use crate::model::bundle::Files;
use crate::model::install::{Decision, Edit, Side};
use crate::model::receipt::Installed;

/// (user file, container, record tag, what the prompt calls one).
const PROFILES: &[(&str, &str, &str, &str)] = &[
    (
        "User.TipType.config",
        "ArrayOfMMTipType",
        "MMTipType",
        "tip type",
    ),
    (
        "User.PipetteScheme.config",
        "ArrayOfMMPipetteScheme",
        "MMPipetteScheme",
        "pipette scheme",
    ),
    (
        "User.VVPPressure.config",
        "ArrayOfMMPipettePressure",
        "MMPipettePressure",
        "pressure",
    ),
    (
        "User.MotionProfile.config",
        "ArrayOfMMMotionProfile",
        "MMMotionProfile",
        "motion profile",
    ),
    (
        "User.AxisSpeed.config",
        "ArrayOfMMAxisSpeed",
        "MMAxisSpeed",
        "axis speed",
    ),
    (
        "User.GripperSpeed.config",
        "ArrayOfMMGripperSpeed",
        "MMGripperSpeed",
        "gripper speed",
    ),
];

pub fn profiles(bundle: &Side, dest: &Side, prior: &Installed) -> Vec<Decision> {
    let (to, src) = (dest.data.name(), bundle.data.name());
    let mut out = Vec::new();
    for (file, container, tag, label) in PROFILES {
        let theirs = records(&dest.files, file, tag, *tag == "MMTipType");
        for (name, record) in records(&bundle.files, file, tag, *tag == "MMTipType") {
            let (file, container) = (file.to_string(), container.to_string());
            match theirs.iter().find(|(n, _)| *n == name) {
                None => out.push(Decision::Confirm {
                    prompt: format!("Add {label} '{name}'"),
                    edits: vec![Edit::Add {
                        file,
                        container,
                        record,
                    }],
                }),
                Some((_, mine)) if values(mine) != values(&record) => {
                    let replace = vec![Edit::Replace {
                        file,
                        container,
                        tag: tag.to_string(),
                        name: name.clone(),
                        record,
                    }];
                    out.push(match own(prior, dest, replace[0].file(), tag, &name) {
                        true => Decision::Confirm {
                            prompt: format!(
                                "Update {label} '{name}' (added from {src} before, unchanged since)"
                            ),
                            edits: replace,
                        },
                        false => Decision::Conflict {
                            prompt: format!(
                                "The {label} '{name}' differs on {to}: keep {to}'s or replace"
                            ),
                            replace,
                        },
                    })
                }
                Some(_) => {}
            }
        }
    }
    out
}

/// (name, record text) of every `tag` record in a workspace file; with
/// `system`, the ProgramData files of the same kind too.
pub(super) fn records(files: &Files, file: &str, tag: &str, system: bool) -> Vec<(String, String)> {
    let kind = file.trim_start_matches("User.");
    let ours = files.workspace.iter().filter(|e| e.path == file);
    let sys = files
        .system
        .iter()
        .filter(|e| system && e.path.starts_with("Labware/") && e.path.ends_with(kind));
    let mut out = Vec::new();
    for entry in ours.chain(sys) {
        let Ok(xml) = text(entry) else { continue };
        for span in spans(xml, tag).unwrap_or_default() {
            if !out.iter().any(|(n, _)| *n == span.name) {
                out.push((span.name.clone(), xml[span.start..span.end].to_string()));
            }
        }
    }
    out
}

/// A record's text without its `Id` and whitespace: what it holds.
pub(super) fn values(record: &str) -> String {
    let id = record.find("<Id>").zip(record.find("</Id>"));
    let record = match id {
        Some((a, b)) => format!("{}{}", &record[..a], &record[b + 5..]),
        None => record.to_string(),
    };
    record.split_whitespace().collect()
}
