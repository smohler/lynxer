//! Labware matched on the destination in the spec's order: the same plate
//! (same GUID or name, same well grid) uses the destination's; a different
//! plate under a taken GUID or name is added renamed; the same values under
//! another GUID and name reuse the destination's; otherwise it is added.
use super::receipt::own;
use crate::export::files::text;
use crate::export::prune::spans;
use crate::model::bundle::Entry;
use crate::model::install::{Decision, Edit, Rewrites, Side};
use crate::model::receipt::Installed;
use crate::model::user::plate::Plate;
use uuid::Uuid;

/// What a bundle definition becomes on the destination.
enum Match {
    Same(Plate, bool),
    Renamed(String, String),
    Reuse(Plate),
    Add,
}

pub fn labware(
    bundle: &Side,
    dest: &Side,
    prior: &Installed,
    rw: &mut Rewrites,
) -> (Vec<Decision>, Vec<String>) {
    let (mut decisions, mut notes) = (Vec::new(), Vec::new());
    let theirs = definitions(dest);
    for (def, file) in definitions(bundle) {
        let Some(record) = record(bundle, &def.id) else {
            continue;
        };
        let found = decide(&def, &theirs, bundle.data.name());
        let stale = matches!(&found, Match::Same(t, true) if t.id == def.id);
        if stale && own(prior, dest, file, "MMLabware", &def.name) {
            decisions.push(update(&def, file, record, bundle.data.name()));
            continue;
        }
        let (target, decision, note) = outcome(found, &def, file, record, dest.data.name());
        decisions.extend(decision);
        notes.extend(note);
        rw.labware_ids.insert(def.id.clone(), target.id.clone());
        rw.labware_names
            .insert(def.name.clone(), target.name.clone());
    }
    (decisions, notes)
}

/// The definition the methods name on the destination, the decision to ask,
/// and what to report, for one match.
fn outcome(
    found: Match,
    def: &Plate,
    file: &str,
    record: String,
    to: &str,
) -> (Plate, Option<Decision>, Option<String>) {
    match found {
        Match::Same(t, tuned) => {
            let note = format!(
                "Labware '{}' is tuned differently on {to}; using {to}'s",
                def.name
            );
            (t, None, tuned.then_some(note))
        }
        Match::Reuse(t) => {
            let prompt = format!(
                "Use '{}': same definition as {to}'s, for '{}'",
                t.name, def.name
            );
            let edits = Vec::new();
            (t, Some(Decision::Confirm { prompt, edits }), None)
        }
        Match::Renamed(id, name) => renamed(def, file, &record, to, id, name),
        Match::Add => {
            let decision = add(format!("Add labware '{}'", def.name), file, record);
            (def.clone(), Some(decision), None)
        }
    }
}

fn decide(def: &Plate, theirs: &[(Plate, &str)], source: &str) -> Match {
    let taken = theirs
        .iter()
        .find(|(t, _)| t.id == def.id || t.name == def.name);
    if let Some((t, _)) = taken {
        if (t.rows, t.cols) == (def.rows, def.cols) {
            return Match::Same(t.clone(), labels(t) != labels(def));
        }
        // A different plate: added renamed, once.
        let name = format!("{} ({source})", def.name);
        let id = Uuid::new_v5(
            &Uuid::NAMESPACE_OID,
            format!("{source}:{}", def.id).as_bytes(),
        );
        return match theirs.iter().find(|(t, _)| t.id == id.to_string()) {
            Some((t, _)) => Match::Same(t.clone(), false),
            None => Match::Renamed(id.to_string(), name),
        };
    }
    match theirs.iter().find(|(t, _)| labels(t) == labels(def)) {
        Some((t, _)) => Match::Reuse(t.clone()),
        None => Match::Add,
    }
}

/// A definition without its labels: what makes two plates the same plate.
fn labels(p: &Plate) -> Plate {
    Plate {
        id: String::new(),
        name: String::new(),
        read_only: false,
        display: false,
        manufacturer: String::new(),
        part_number: None,
        notes: None,
        color: String::new(),
        well_color: None,
        ..p.clone()
    }
}

/// Plates and tipboxes, user then system, with the user file each lands in.
fn definitions(side: &Side) -> Vec<(Plate, &'static str)> {
    let d = &side.data;
    let plates = d
        .plates
        .plates
        .iter()
        .flatten()
        .map(|p| (p.clone(), "User.Labware.config"));
    let boxes = [&d.tipboxes, &d.system_tipboxes]
        .into_iter()
        .flat_map(|c| c.tipboxes.iter().flatten())
        .map(|p| (p.clone(), "User.TipboxType.config"));
    plates.chain(boxes).collect()
}

/// The `MMLabware` record text with this GUID in any of the bundle's files.
fn record(side: &Side, id: &str) -> Option<String> {
    let files = side.files.workspace.iter().chain(&side.files.system);
    files
        .filter(|e| e.path.ends_with(".config"))
        .find_map(|e: &Entry| {
            let xml = text(e).ok()?;
            let span = spans(xml, "MMLabware")
                .ok()?
                .into_iter()
                .find(|s| s.id == id)?;
            Some(xml[span.start..span.end].to_string())
        })
}

fn rename(record: &str, def: &Plate, id: &str, name: &str) -> String {
    let escaped = quick_xml::escape::escape(name);
    record
        .replacen(
            &format!("<Id>{}</Id>", def.id),
            &format!("<Id>{id}</Id>"),
            1,
        )
        .replacen(
            &format!("<Name>{}</Name>", quick_xml::escape::escape(&def.name)),
            &format!("<Name>{escaped}</Name>"),
            1,
        )
}

/// Replace a definition an earlier import added, unchanged since, with the
/// bundle's; the methods already name it.
fn update(def: &Plate, file: &str, record: String, source: &str) -> Decision {
    Decision::Confirm {
        prompt: format!(
            "Update labware '{}' (added from {source} before, unchanged since)",
            def.name
        ),
        edits: vec![Edit::Replace {
            file: file.to_string(),
            container: "ArrayOfMMLabware".to_string(),
            tag: "MMLabware".to_string(),
            name: def.name.clone(),
            record,
        }],
    }
}

fn add(prompt: String, file: &str, record: String) -> Decision {
    let container = "ArrayOfMMLabware".to_string();
    let edits = vec![Edit::Add {
        file: file.to_string(),
        container,
        record,
    }];
    Decision::Confirm { prompt, edits }
}

/// A different plate under a taken GUID or name, added as `<name> (<source>)`.
fn renamed(
    def: &Plate,
    file: &str,
    record: &str,
    to: &str,
    id: String,
    name: String,
) -> (Plate, Option<Decision>, Option<String>) {
    let prompt = format!("Add labware '{name}' ({to} has a different '{}')", def.name);
    let decision = add(prompt, file, rename(record, def, &id, &name));
    (
        Plate {
            id,
            name,
            ..def.clone()
        },
        Some(decision),
        None,
    )
}
