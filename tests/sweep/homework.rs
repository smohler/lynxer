//! Homework: load every fixture export and every method through the model.
//! `model_coverage` asserts the model drops nothing a fixture file carries.
use lynxer::model::method::MM4Method;
use lynxer::model::traits::MM4File;
use lynxer::model::user::motion::{
    AxisSpeedCollection, GripperSpeedCollection, MotionProfileCollection,
};
use lynxer::model::user::pipette::PipetteSchemeCollection;
use lynxer::model::user::pressure::VVPPressureCollection;
use lynxer::model::workspace::variables::WorkspaceVariables;
use quick_xml::events::Event;
use quick_xml::Reader;
use serde::Serialize;
use std::collections::BTreeMap;
use std::fs::File;
use std::io::BufReader;
use std::path::PathBuf;
use zip::ZipArchive;

const ZIPS: [&str; 7] = [
    "LM100", "LM200", "LM300", "LM400", "LM500", "LM1800", "LO1000",
];

type Counter = BTreeMap<String, usize>;

fn bump(c: &mut Counter, k: impl Into<String>) {
    *c.entry(k.into()).or_insert(0) += 1;
}

fn zip_path(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(format!("tests/data/instruments/{name}.zip"))
}

fn entry_names(path: &PathBuf) -> Vec<String> {
    let archive = ZipArchive::new(BufReader::new(File::open(path).unwrap())).unwrap();
    archive.file_names().map(String::from).collect()
}

fn root_folder(names: &[String]) -> String {
    names
        .iter()
        .filter(|n| !n.starts_with("ProgramData/"))
        .map(|n| n.split('/').next().unwrap().to_string())
        .next()
        .unwrap()
}

// ---------------------------------------------------------------------------
// Pass 2: raw XML vs. the XML re-serialised from the parsed model. Reader
// and writer are symmetric, so a key on one side only is data the model
// drops (raw-only) or invents (written-only). Keys cover element and
// attribute names and their values.
// ---------------------------------------------------------------------------

/// Canonical leaf value: shortest f64 for numbers, lowercase booleans,
/// whitespace runs collapsed. `-530.87000000000012` and `-530.8700000000001`
/// are one key; so are CRLF and LF line breaks inside a note.
fn norm(value: &str) -> String {
    let text = value.split_whitespace().collect::<Vec<_>>().join(" ");
    if let Ok(number) = text.parse::<f64>() {
        return format!("{number}");
    }
    match text.as_str() {
        "True" => "true".to_string(),
        "False" => "false".to_string(),
        _ => text,
    }
}

/// Multiset of `parent/tag`, `tag@attr`, `tag@attr=value` and leaf
/// `parent/tag=text` keys, so a value moved to another element still shows.
fn shape(xml: &str) -> Counter {
    let mut counts = Counter::new();
    let mut reader = Reader::from_str(xml);
    let mut open: Vec<(String, bool)> = Vec::new();
    let mut text = String::new();
    loop {
        let event = match reader.read_event() {
            Ok(Event::Eof) | Err(_) => break,
            Ok(event) => event,
        };
        let is_empty = matches!(event, Event::Empty(_));
        match &event {
            Event::Start(e) | Event::Empty(e) => {
                let name = String::from_utf8_lossy(e.name().as_ref()).to_string();
                let parent = open.last().map(|(tag, _)| tag.as_str()).unwrap_or("");
                let tag = format!("{parent}/{name}");
                if let Some(parent) = open.last_mut() {
                    parent.1 = true;
                }
                bump(&mut counts, tag.clone());
                shape_attributes(&mut counts, &name, e);
                if is_empty {
                    bump(&mut counts, format!("{tag}="));
                } else {
                    open.push((tag, false));
                }
                text.clear();
            }
            Event::Text(t) => text.push_str(&t.unescape().unwrap_or_default()),
            Event::End(_) => {
                if let Some((tag, has_child)) = open.pop() {
                    if !has_child {
                        bump(&mut counts, format!("{tag}={}", norm(&text)));
                    }
                }
                text.clear();
            }
            _ => {}
        }
    }
    counts
}

/// `Capacity` values are skipped: .NET writes the list's allocated capacity,
/// the method writer recomputes it as the element count.
fn shape_attributes(counts: &mut Counter, tag: &str, e: &quick_xml::events::BytesStart) {
    let attrs: Vec<(String, String)> = e
        .attributes()
        .flatten()
        .map(|a| {
            (
                String::from_utf8_lossy(a.key.as_ref()).to_string(),
                a.unescape_value()
                    .map(|v| v.to_string())
                    .unwrap_or_default(),
            )
        })
        .collect();
    let is_capacity = attrs.iter().any(|(k, v)| k == "name" && v == "Capacity");
    for (key, value) in &attrs {
        bump(counts, format!("{tag}@{key}"));
        if !(is_capacity && key == "value") {
            bump(counts, format!("{tag}@{key}={}", norm(value)));
        }
    }
}

fn strip_decl(raw: &str) -> &str {
    let s = raw.trim_start_matches('\u{feff}').trim();
    if s.starts_with("<?") {
        s.split_once("?>").map(|(_, r)| r.trim()).unwrap_or(s)
    } else {
        s
    }
}

/// Keys that `a` has more of than `b`, with the surplus.
fn diff(a: &Counter, b: &Counter) -> Vec<(String, usize)> {
    a.iter()
        .filter(|(k, n)| **n > *b.get(*k).unwrap_or(&0))
        .map(|(k, n)| (k.clone(), n - b.get(k).unwrap_or(&0)))
        .collect()
}

/// (raw-only keys, written-only keys)
type Delta = (Vec<(String, usize)>, Vec<(String, usize)>);
type Checker = fn(&str) -> Result<Delta, String>;

fn compare(raw: &str, written: &str) -> Delta {
    let (a, b) = (shape(strip_decl(raw)), shape(written));
    (diff(&a, &b), diff(&b, &a))
}

fn check_config<T: MM4File + Serialize>(raw: &str) -> Result<Delta, String> {
    let write = |xml: &str| -> Result<String, String> {
        let value = T::from_str(xml).map_err(|e| format!("parse: {e}"))?;
        quick_xml::se::to_string(&value).map_err(|e| format!("write: {e}"))
    };
    let written = write(raw)?;
    idempotent(&written, &write(&written)?)?;
    Ok(compare(raw, &written))
}

fn check_method(raw: &str) -> Result<Delta, String> {
    let write = |xml: &str| -> Result<String, String> {
        MM4Method::from_str(xml)
            .map(|m| m.to_xml_string())
            .map_err(|e| format!("parse: {e}"))
    };
    let written = write(raw)?;
    idempotent(&written, &write(&written)?)?;
    Ok(compare(raw, &written))
}

/// Writer output must be a fixpoint: re-parsing and re-writing it changes nothing.
fn idempotent(first: &str, second: &str) -> Result<(), String> {
    if first == second {
        return Ok(());
    }
    let at = first
        .bytes()
        .zip(second.bytes())
        .position(|(a, b)| a != b)
        .unwrap_or(first.len().min(second.len()));
    let lo = at.saturating_sub(60);
    Err(format!(
        "not idempotent at byte {at}: first={:?} second={:?}",
        &first[lo..(at + 60).min(first.len())],
        &second[lo..(at + 60).min(second.len())]
    ))
}

/// Backups, copies and generated runtime files. Under `ProgramData` only
/// `Labware/` itself and the root hold live definitions: a folder a lab
/// made there is a backup, whatever its (hashed) name.
fn skip(rel: &str) -> bool {
    let lower = rel.to_ascii_lowercase();
    let parts: Vec<&str> = lower.split('/').collect();
    let system = parts.first() == Some(&"programdata");
    if system && (parts.len() > 3 || (parts.len() == 3 && parts[1] != "labware")) {
        return true;
    }
    [
        "backup",
        " - copy",
        ".bak",
        "/old/",
        "_old",
        "-old",
        ".old.",
        "scripts/",
        "output/",
        "worklists/",
        "processes/",
    ]
    .iter()
    .any(|s| lower.contains(s))
}

/// The model type owning a fixture path, relative to the instrument root
/// (`ProgramData/...` for system files). `None`: no model type.
fn classify(rel: &str) -> Option<(&'static str, Checker)> {
    use lynxer::model::configuration::hardware::{Hardware, TipLoadingDepths};
    use lynxer::model::configuration::warp3::Warp3Config;
    use lynxer::model::configuration::worktable::{ToolFilter, Worktable};
    use lynxer::model::configuration::ServerConfig;
    use lynxer::model::user::layout::LabwareLayout;
    use lynxer::model::user::plate::Plates;
    use lynxer::model::user::tips::{TipCollection, TipboxCollection};
    use lynxer::model::workspace::iolabels::IoLabels;
    use lynxer::model::workspace::order::InitializeOrder;
    use lynxer::model::workspace::recent::RecentFiles;
    use lynxer::model::workspace::scripts::CustomScriptDependencies;
    use lynxer::model::workspace::settings::WorkspaceSettings;
    use lynxer::model::workspace::MM4Workspace;

    let file = rel.rsplit('/').next().unwrap_or(rel);
    let system = rel.starts_with("ProgramData/");
    let hit: (&'static str, Checker) = if rel.ends_with(".met") {
        ("Methods/*.met", check_method)
    } else if rel.ends_with(".worktable") || rel.ends_with(".worktable.xml") {
        ("Methods/*.worktable", check_config::<LabwareLayout>)
    } else if rel == "Workspace.config" {
        ("Workspace.config", check_config::<MM4Workspace>)
    } else if rel.ends_with(".Worktable.config") {
        ("*.Worktable.config", check_config::<Worktable>)
    } else if rel.ends_with(".Worktable.ToolFilter.config") {
        ("*.ToolFilter.config", check_config::<ToolFilter>)
    } else if file == "User.Labware.config" || file == "User.WasteType.config" {
        ("User.Labware|WasteType.config", check_config::<Plates>)
    } else if file == "User.TipType.config" {
        ("User.TipType.config", check_config::<TipCollection>)
    } else if file == "User.TipboxType.config" {
        ("User.TipboxType.config", check_config::<TipboxCollection>)
    } else if system && file.ends_with(".TipType.config") {
        (
            "ProgramData DD*.TipType.config",
            check_config::<TipCollection>,
        )
    } else if system && file.ends_with(".TipboxType.config") {
        (
            "ProgramData DD*.TipboxType.config",
            check_config::<TipboxCollection>,
        )
    } else if file == "User.PipetteScheme.config" {
        (
            "User.PipetteScheme.config",
            check_config::<PipetteSchemeCollection>,
        )
    } else if file == "User.VVPPressure.config" {
        (
            "User.VVPPressure.config",
            check_config::<VVPPressureCollection>,
        )
    } else if file == "User.MotionProfile.config" {
        (
            "User.MotionProfile.config",
            check_config::<MotionProfileCollection>,
        )
    } else if file == "User.AxisSpeed.config" {
        ("User.AxisSpeed.config", check_config::<AxisSpeedCollection>)
    } else if file == "User.GripperSpeed.config" {
        (
            "User.GripperSpeed.config",
            check_config::<GripperSpeedCollection>,
        )
    } else if file == "WorkspaceVariables.config" {
        (
            "WorkspaceVariables.config",
            check_config::<WorkspaceVariables>,
        )
    } else if file == "WorkspaceSettings.config" {
        (
            "WorkspaceSettings.config",
            check_config::<WorkspaceSettings>,
        )
    } else if file == "WorkspaceIoLabels.config" {
        ("WorkspaceIoLabels.config", check_config::<IoLabels>)
    } else if file == "WorkspaceRecentFiles.config" {
        ("WorkspaceRecentFiles.config", check_config::<RecentFiles>)
    } else if file == "CustomScriptReferences.config" {
        (
            "CustomScriptReferences.config",
            check_config::<CustomScriptDependencies>,
        )
    } else if file == "InitializeOrder.xml" {
        ("InitializeOrder.xml", check_config::<InitializeOrder>)
    } else if rel == "Configuration/Lynx.config" {
        ("Configuration/Lynx.config", check_config::<Hardware>)
    } else if rel == "Configuration/Lynx.TipLoadDepthFile.txt" {
        (
            "Configuration/Lynx.TipLoadDepthFile.txt",
            check_config::<TipLoadingDepths>,
        )
    } else if rel.starts_with("Configuration/") && rel.ends_with(".xml") {
        ("Configuration/*.xml (Warp3)", check_config::<Warp3Config>)
    } else if file == "methodmanager.server.config" {
        (
            "ProgramData/methodmanager.server.config",
            check_config::<ServerConfig>,
        )
    } else {
        return None;
    };
    Some(hit)
}

#[derive(Default)]
struct TypeStats {
    files: usize,
    failures: Vec<String>,
    dropped: Counter,
    added: Counter,
}

#[derive(Default)]
struct Audit {
    types: BTreeMap<&'static str, TypeStats>,
    unmodeled: Counter,
}

impl Audit {
    fn file(&mut self, rel: &str, raw: &str, label: &str) {
        if skip(rel) || raw.is_empty() {
            return;
        }
        let Some((kind, checker)) = classify(rel) else {
            bump(&mut self.unmodeled, pattern(rel));
            return;
        };
        let stats = self.types.entry(kind).or_default();
        stats.files += 1;
        match checker(raw) {
            Err(err) => stats.failures.push(format!("{label}: {err}")),
            Ok((dropped, added)) => {
                for (key, _) in dropped {
                    bump(&mut stats.dropped, key);
                }
                for (key, _) in added {
                    bump(&mut stats.added, key);
                }
            }
        }
    }

    fn problems(&self) -> Vec<String> {
        let mut out = Vec::new();
        for (kind, stats) in &self.types {
            out.extend(stats.failures.iter().map(|f| format!("{kind}: {f}")));
            if !stats.dropped.is_empty() {
                out.push(format!("{kind} drops {}", summary(&stats.dropped)));
            }
            if !stats.added.is_empty() {
                out.push(format!("{kind} invents {}", summary(&stats.added)));
            }
        }
        out
    }
}

/// File name with digits removed, under its top-level folder.
fn pattern(rel: &str) -> String {
    let (dir, file) = rel.rsplit_once('/').unwrap_or(("", rel));
    let file: String = file.chars().filter(|c| !c.is_ascii_digit()).collect();
    match dir.split('/').next() {
        Some("") | None => file,
        Some(top) => format!("{top}/{file}"),
    }
}

fn summary(counts: &Counter) -> String {
    if counts.is_empty() {
        return "none".to_string();
    }
    let shown: Vec<String> = counts
        .iter()
        .take(8)
        .map(|(k, n)| format!("{k}[{n}]"))
        .collect();
    match counts.len().saturating_sub(8) {
        0 => shown.join(", "),
        more => format!("{}, +{more} more", shown.join(", ")),
    }
}

fn read_entry(path: &PathBuf, name: &str) -> String {
    let mut archive = ZipArchive::new(BufReader::new(File::open(path).unwrap())).unwrap();
    let mut s = String::new();
    std::io::Read::read_to_string(&mut archive.by_name(name).unwrap(), &mut s).unwrap_or(0);
    s
}

fn walk(dir: &std::path::Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            walk(&path, out);
        } else {
            out.push(path);
        }
    }
}

fn rel_to(path: &std::path::Path, base: &std::path::Path) -> String {
    path.strip_prefix(base)
        .unwrap()
        .to_string_lossy()
        .replace('\\', "/")
}

/// Loose fixtures outside the export zips: unpacked workspaces, system
/// definitions and stand-alone methods, keyed the way zip entries are.
fn loose_fixtures() -> Vec<(String, PathBuf)> {
    let data = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/data");
    let mut out = Vec::new();
    for workspace in std::fs::read_dir(data.join("workspaces"))
        .unwrap()
        .flatten()
    {
        let mut files = Vec::new();
        walk(&workspace.path(), &mut files);
        out.extend(
            files
                .into_iter()
                .map(|p| (rel_to(&p, &workspace.path()), p)),
        );
    }
    for (dir, prefix) in [("system", "ProgramData"), ("methods", "Methods")] {
        let mut files = Vec::new();
        walk(&data.join(dir), &mut files);
        out.extend(files.into_iter().map(|p| {
            let name = p.file_name().unwrap().to_string_lossy().to_string();
            (format!("{prefix}/{name}"), p)
        }));
    }
    out
}

#[test]
fn model_coverage() {
    let mut audit = Audit::default();
    for name in ZIPS {
        let path = zip_path(name);
        let names = entry_names(&path);
        let root = format!("{}/", root_folder(&names));
        for entry in names.iter().filter(|e| !e.ends_with('/')) {
            let rel = entry.strip_prefix(&root).unwrap_or(entry);
            audit.file(rel, &read_entry(&path, entry), &format!("{name}:{rel}"));
        }
    }
    let data = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/data");
    for (rel, path) in loose_fixtures() {
        let raw = std::fs::read_to_string(&path).unwrap_or_default();
        audit.file(&rel, &raw, &rel_to(&path, &data));
    }

    println!("\n===== MODEL COVERAGE (type: files, failures, raw-only keys, written-only keys)");
    for (kind, s) in &audit.types {
        println!(
            "  {:<40} files={:<3} failed={:<2} raw-only={} written-only={}",
            kind,
            s.files,
            s.failures.len(),
            summary(&s.dropped),
            summary(&s.added)
        );
    }
    println!("\n===== FILES WITH NO MODEL TYPE (pattern: count)");
    for (k, n) in &audit.unmodeled {
        println!("  {:<60} {}", k, n);
    }
    let problems = audit.problems();
    assert!(
        problems.is_empty(),
        "model is not lossless:\n{}",
        problems.join("\n")
    );
}
