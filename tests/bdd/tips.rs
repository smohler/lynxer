//! Steps about the tips a method loads after it moved between heads
//! (tests/features/import/heads.feature, "Tips").
use crate::binding::{methods, params};
use crate::bundles::{load, unpack, workspace};
use crate::hardware::hardware;
use crate::heads::{base, installed, read};
use crate::LynxerWorld;
use cucumber::{given, then};
use lynxer::model::method::resource::LabwareStackElem;
use lynxer::model::method::MM4Method;
use lynxer::model::user::tips::Tip;
use lynxer::model::zip::InstrumentData;
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

/// (mandrel, tip rows, tip columns) of a workspace's pipette tool.
fn tool(dir: &Path, name: &str) -> (String, u32, u32) {
    let hw = hardware(dir);
    let tools = hw.pipette_tools.iter();
    let part = tools
        .into_iter()
        .find(|t| t.get("Name").map(String::as_str) == Some(name))
        .unwrap_or_else(|| panic!("no {name} tool"));
    let count = |key: &str, usual| part.get(key).and_then(|v| v.parse().ok()).unwrap_or(usual);
    let mandrel = part.get("MandrelType").expect("a mandrel").clone();
    (mandrel, count("TipRows", 8), count("TipColumns", 12))
}

fn depth(tip: &Tip, mandrel: &str) -> bool {
    let depths = tip.loading_depths.as_deref().unwrap_or_default();
    depths
        .split(',')
        .any(|d| d.split(';').next() == Some(mandrel))
}

/// The workspace's tip type file and the system ones beside it.
fn tip_files(dir: &Path) -> Vec<PathBuf> {
    let mut out = vec![dir.join("User.TipType.config")];
    let system = dir.parent().expect("out").join("ProgramData/Labware");
    for entry in std::fs::read_dir(system).into_iter().flatten().flatten() {
        if entry
            .file_name()
            .to_string_lossy()
            .ends_with(".TipType.config")
        {
            out.push(entry.path());
        }
    }
    out
}

/// Keep, of each tip type `pick` names, only the loading depths `keep` takes.
fn depths(file: &Path, pick: impl Fn(&str) -> bool, keep: impl Fn(&str) -> bool) {
    let text = std::fs::read_to_string(file).expect("tip types");
    let (open, close) = ("<LoadingDepths>", "</LoadingDepths>");
    let mut out = String::new();
    for (n, record) in text.split("<MMTipType>").enumerate() {
        out.push_str(if n > 0 { "<MMTipType>" } else { "" });
        let name = record
            .split("<Name>")
            .nth(1)
            .and_then(|r| r.split('<').next());
        let span = record.find(open).zip(record.find(close));
        match (name.filter(|n| pick(n)), span) {
            (Some(_), Some((a, b))) => {
                let held = record[a + open.len()..b].split(',');
                let left: Vec<&str> = held
                    .filter(|d| keep(d.split(';').next().unwrap()))
                    .collect();
                out.push_str(&record[..a + open.len()]);
                out.push_str(&left.join(","));
                out.push_str(&record[b..]);
            }
            _ => out.push_str(record),
        }
    }
    std::fs::write(file, out).expect("write tip types");
}

#[given(
    regex = r#"^every tipbox the methods of "([^"]+)" place holds tips only its (\S+) tool loads$"#
)]
fn only_own(world: &mut LynxerWorld, name: String, head: String) {
    let dir = workspace(world, &name);
    let (mandrel, _, _) = tool(&dir, &head);
    let data = load(&dir);
    let mut named = BTreeSet::new();
    for (_, method) in methods(&dir.join("Methods")) {
        let stacks = method.resource_maps.iter().flat_map(|m| &m.stacks);
        for elem in stacks.flat_map(|s| &s.elements) {
            named.extend(
                data.tipbox(&elem.labware_id)
                    .and_then(|b| b.tip_type.clone()),
            );
        }
    }
    assert!(!named.is_empty(), "{name} places no tipbox");
    for file in tip_files(&dir) {
        depths(&file, |tip| named.contains(tip), |key| key == mandrel);
    }
}

#[given(regex = r#"^"([^"]+)" has no tipbox its (\S+) tool can load$"#)]
fn none_loads(world: &mut LynxerWorld, name: String, head: String) {
    let dir = workspace(world, &name);
    let (mandrel, _, _) = tool(&dir, &head);
    for file in tip_files(&dir) {
        depths(&file, |_| true, |key| key != mandrel);
    }
}

/// Per Load Tips: its tipbox element, nest, and the most a channel carries.
fn cycles(method: &MM4Method) -> Vec<(LabwareStackElem, String, f64)> {
    let mut out: Vec<(LabwareStackElem, String, f64)> = Vec::new();
    for step in method.steps() {
        let name = step.command_name().unwrap_or_default();
        let held = params(step);
        match base(&name) {
            "Load Tips" => {
                let plate = held.iter().find(|(k, v)| k == "plate" && !v.is_empty());
                let plate = &plate.unwrap_or_else(|| panic!("{name} names no plate")).1;
                let stacks = method.resource_maps.iter().flat_map(|m| &m.stacks);
                let at = stacks
                    .flat_map(|s| s.elements.iter().map(move |e| (e, &s.location_name)))
                    .find(|(e, _)| e.name == *plate)
                    .unwrap_or_else(|| panic!("{plate} is not placed"));
                out.push((at.0.clone(), at.1.clone(), 0.0));
            }
            "Aspirate" | "Dispense" | "Mix" => {
                let part = |k: &str| {
                    [".volume", ".leadingAirGap", ".trailingAirGap"]
                        .iter()
                        .any(|p| k.starts_with("A01") && k.ends_with(p))
                };
                let parts = held.iter().filter(|(k, _)| part(k));
                let carried: f64 = parts.filter_map(|(_, v)| v.parse::<f64>().ok()).sum();
                if let Some(last) = out.last_mut() {
                    last.2 = last.2.max(carried);
                }
            }
            _ => {}
        }
    }
    out
}

fn tip_of<'a>(data: &'a InstrumentData, elem: &LabwareStackElem) -> &'a Tip {
    let tipbox = data
        .tipbox(&elem.labware_id)
        .unwrap_or_else(|| panic!("{} is no tipbox here", elem.labware_name));
    let tip = tipbox.tip_type.as_deref().and_then(|t| data.tiptype(t));
    tip.unwrap_or_else(|| panic!("{} has no tip type", tipbox.name))
}

#[then(
    regex = r#"^every Load Tips installed on "([^"]+)" names a tipbox whose tip type the (\S+) tool has a loading depth for$"#
)]
fn loadable(world: &mut LynxerWorld, name: String, head: String) {
    let dir = workspace(world, &name);
    let ((mandrel, _, _), data) = (tool(&dir, &head), load(&dir));
    let mut seen = 0;
    for (from, method) in installed(world, &name) {
        for (elem, _, _) in cycles(&method) {
            let tip = tip_of(&data, &elem);
            assert!(depth(tip, &mandrel), "{from}: {} on {head}", tip.name);
            seen += 1;
        }
    }
    assert!(seen > 0, "no Load Tips installed");
}

#[then(
    regex = r#"^every tip the method installed on "([^"]+)" loads is the smallest "[^"]+" defines for (\S+) that holds the largest volume a channel carries$"#
)]
fn smallest(world: &mut LynxerWorld, name: String, head: String) {
    let dir = workspace(world, &name);
    let ((mandrel, rows, cols), data) = (tool(&dir, &head), load(&dir));
    let sets = [&data.tipboxes, &data.system_tipboxes];
    let boxes = sets.into_iter().flat_map(|c| c.tipboxes.iter().flatten());
    let fit: Vec<f64> = boxes
        .filter(|b| (b.rows, b.cols) == (rows, cols))
        .filter_map(|b| data.tiptype(b.tip_type.as_deref()?))
        .filter(|t| depth(t, &mandrel))
        .map(|t| t.volume)
        .collect();
    for (from, method) in installed(world, &name) {
        for (elem, _, carried) in cycles(&method) {
            let holds = fit.iter().copied().filter(|v| *v >= carried);
            let least = holds.fold(f64::INFINITY, f64::min);
            let tip = tip_of(&data, &elem);
            assert_eq!(tip.volume, least, "{from}: {} for {carried} uL", tip.name);
        }
    }
}

#[then(
    regex = r#"^the method installed on "([^"]+)" loads tips from (one tipbox|four tipboxes|a quarter) for each tipbox the bundle's loads from$"#
)]
fn boxes_per(world: &mut LynxerWorld, name: String, boxes: String) {
    let bundle = unpack(world, "~/bundle.bdl");
    let count = |method: &MM4Method| {
        let named = cycles(method).into_iter().map(|(elem, _, _)| elem.name);
        named.collect::<BTreeSet<String>>().len()
    };
    for (from, method) in installed(world, &name) {
        let (ours, theirs) = (count(&read(&bundle.join(&from))), count(&method));
        let (want, have) = match boxes.as_str() {
            "four tipboxes" => (ours * 4, theirs),
            "a quarter" => (ours, theirs * 4),
            _ => (ours, theirs),
        };
        assert_eq!(
            want, have,
            "{from}: {ours} in the bundle, {theirs} installed"
        );
    }
}

#[then("stdout names each tipbox chosen and the nest it sits on")]
fn names_choices(world: &mut LynxerWorld) {
    let stdout = String::from_utf8_lossy(&world.output().stdout).to_string();
    let told: Vec<&str> = stdout.lines().filter(|l| l.contains("Tips:")).collect();
    assert!(!told.is_empty(), "no tipbox reported:\n{stdout}");
    let receipts = walkdir::WalkDir::new(world.home()).into_iter().flatten();
    let dest = receipts
        .map(|e| e.into_path())
        .find(|p| p.ends_with(".lynxer/receipt.toml"))
        .expect("a receipt");
    let dest = dest.parent().and_then(Path::parent).expect("workspace");
    let name = dest
        .file_name()
        .expect("name")
        .to_string_lossy()
        .to_string();
    for (from, method) in installed(world, &name) {
        for (elem, nest, _) in cycles(&method) {
            let (tipbox, on) = (
                format!("'{}'", elem.labware_name),
                format!("on nest {nest}"),
            );
            let line = told
                .iter()
                .find(|l| l.contains(&tipbox) && l.ends_with(&on));
            assert!(
                line.is_some(),
                "{from}: no line for {tipbox} {on}:\n{told:?}"
            );
        }
    }
}
