//! Tips on a head exchange (tests/features/import/heads.feature, "Tips"):
//! a tipbox the destination tool cannot load is replaced by the smallest
//! the destination defines that the tool loads and that holds the volume.
//! Mock 96-channel tips load on both VVP96 and 96SV, so each case edits
//! `LoadingDepths` to force a choice.
use super::{edit, index, pair, planned, seeded};
use lynxer::model::install::{Decision, Edit, Install};
use lynxer::model::method::{MM4Method, Step};
use std::path::Path;
use tempfile::TempDir;

/// Give each tip type of `file` the loading depths `change` returns for it.
pub(super) fn depths(file: &Path, change: impl Fn(&str) -> Option<String>) {
    let text = std::fs::read_to_string(file).unwrap();
    let mut out = String::new();
    for (n, record) in text.split("<MMTipType>").enumerate() {
        if n > 0 {
            out.push_str("<MMTipType>");
        }
        let name = record
            .split("<Name>")
            .nth(1)
            .and_then(|r| r.split('<').next());
        let (open, close) = ("<LoadingDepths>", "</LoadingDepths>");
        let span = record.find(open).zip(record.find(close));
        match (name.and_then(&change), span) {
            (Some(new), Some((a, b))) => {
                out.push_str(&record[..a + open.len()]);
                out.push_str(&new);
                out.push_str(&record[b..]);
            }
            _ => out.push_str(record),
        }
    }
    std::fs::write(file, out).unwrap();
}

/// Only a VVP96 loads the system tip the seed-60 stamp loads from.
fn vvp_only(out: &TempDir) {
    let system = out.path().join("ProgramData/Labware/DDX.TipType.config");
    depths(&system, |name| {
        (name == "DDX-96-200F").then(|| "LV;9.3".to_string())
    });
}

/// Every channel of every `name` step moves `volume`.
pub(super) fn volumes(steps: &mut [Step], name: &str, volume: &str) {
    let at = index(steps, name);
    let items = &mut steps[at]
        .properties
        .parameters
        .as_mut()
        .unwrap()
        .items
        .items;
    for item in items.iter_mut() {
        if item.simple[0].value.ends_with(".volume") {
            item.simple[1].value = volume.to_string();
        }
    }
}

pub(super) fn tips(install: &Install) -> Vec<&String> {
    let notes = install.notes.iter();
    notes.filter(|n| n.starts_with("Tips:")).collect()
}

/// The stamp as the import would write it.
fn written(install: &Install) -> MM4Method {
    wrote(install, "01.met")
}

/// The method whose path ends `ends`, as the import would write it.
pub(super) fn wrote(install: &Install, ends: &str) -> MM4Method {
    let edits = install.decisions.iter().flat_map(|d| match d {
        Decision::Confirm { edits, .. } => edits.clone(),
        _ => Vec::new(),
    });
    let bytes = edits.into_iter().find_map(|e| match e {
        Edit::Write { file, bytes } if file.ends_with(ends) => Some(bytes),
        _ => None,
    });
    let bytes = bytes.unwrap_or_else(|| panic!("{ends} is written"));
    MM4Method::from_str(String::from_utf8_lossy(&bytes)).unwrap()
}

fn tipboxes(method: &MM4Method) -> Vec<String> {
    let stacks = method.resource_maps.iter().flat_map(|m| &m.stacks);
    let elems = stacks.flat_map(|s| &s.elements);
    let boxes = elems.filter(|e| e.category == "Tipbox");
    boxes.map(|e| e.labware_name.clone()).collect()
}

#[test]
fn tips_the_destination_tool_loads_stay() {
    let (out, method) = pair("VVP96", "96SV");
    let install = planned(&out, &method);
    assert_eq!(install.blocking, Vec::<String>::new());
    assert!(tips(&install).is_empty(), "{:?}", install.notes);
    assert!(tipboxes(&written(&install)).contains(&"DDX-96-200F".to_string()));
}

#[test]
fn the_smallest_tip_that_holds_the_volume_is_chosen() {
    // 27 uL: a 35 uL tip, the first by name of the two the destination has.
    let (out, method) = pair("VVP96", "96SV");
    vvp_only(&out);
    let install = planned(&out, &method);
    assert_eq!(install.blocking, Vec::<String>::new());
    let told = tips(&install);
    assert!(!told.is_empty(), "{:?}", install.notes);
    // One line per nest the tipbox sits on, over the method tree.
    for line in &told {
        assert!(line.contains("loads 'DDX-96-35NF'"), "{told:?}");
        assert!(line.contains("cannot load 'DDX-96-200F'"), "{told:?}");
        assert!(line.contains("on nest "), "{told:?}");
    }
    let boxes = tipboxes(&written(&install));
    assert!(boxes.contains(&"DDX-96-35NF".to_string()), "{boxes:?}");
    assert!(!boxes.contains(&"DDX-96-200F".to_string()), "{boxes:?}");
    // 100 uL: 35 no longer holds it, 200 does, 1250 is larger than needed.
    let (out, method) = pair("VVP96", "96SV");
    vvp_only(&out);
    edit(&method, |steps| {
        volumes(steps, "Aspirate(VVP96)", "100");
        volumes(steps, "Dispense(VVP96)", "100");
    });
    let install = planned(&out, &method);
    let told = tips(&install);
    assert!(told[0].contains("loads 'MK-96-200F'"), "{told:?}");
}

#[test]
fn of_equal_tips_the_one_filtered_like_the_bundles_is_chosen() {
    let (out, method) = pair("VVP96", "96SV");
    vvp_only(&out);
    // The destination's own 35 uL tip becomes a filtered one.
    for file in ["User.TipType.config", "User.TipboxType.config"] {
        let path = out.path().join("MK200").join(file);
        let text = std::fs::read_to_string(&path).unwrap();
        std::fs::write(&path, text.replace("MK-96-35NF", "MK-96-35F")).unwrap();
    }
    let install = planned(&out, &method);
    let told = tips(&install);
    // DDX-96-35NF comes first by name; the bundle's tip is filtered.
    assert!(told[0].contains("loads 'MK-96-35F'"), "{told:?}");
}

#[test]
fn the_bundles_tipbox_and_tip_type_are_not_installed() {
    // Seed 85 loads from MK100's own MK-96-300NF, which MK200 lacks.
    let (out, method) = seeded(85, "VVP96", "96SV");
    let prompts = |install: &Install| -> Vec<String> {
        let all = install.decisions.iter().map(|d| d.prompt().clone());
        all.filter(|p| p.contains("'MK-96-300NF'")).collect()
    };
    let asked = prompts(&planned(&out, &method));
    assert_eq!(asked.len(), 2, "a tipbox and a tip type: {asked:?}");
    let own = out.path().join("MK100/User.TipType.config");
    depths(&own, |_| Some("LV;8.7".to_string()));
    let install = planned(&out, &method);
    assert_eq!(install.blocking, Vec::<String>::new());
    assert_eq!(prompts(&install), Vec::<String>::new());
    // 7 uL: the 35 uL tips; both filtered, so the first by name.
    let told = tips(&install);
    assert!(told[0].contains("loads 'DDX-96-35F'"), "{told:?}");
    let boxes = tipboxes(&written(&install));
    assert!(boxes.contains(&"DDX-96-35F".to_string()), "{boxes:?}");
    assert!(!boxes.contains(&"MK-96-300NF".to_string()), "{boxes:?}");
}

#[test]
fn a_volume_set_while_the_method_runs_takes_the_bundles_tip_volume() {
    let (out, method) = pair("VVP96", "96SV");
    vvp_only(&out);
    edit(&method, |steps| {
        let at = index(steps, "Dispense(VVP96)");
        let items = &mut steps[at]
            .properties
            .parameters
            .as_mut()
            .unwrap()
            .items
            .items;
        for item in items.iter_mut() {
            if item.simple[0].value.ends_with(".volumeVariable") {
                item.simple[1].value = "run.volume".to_string();
            }
        }
    });
    let install = planned(&out, &method);
    assert_eq!(install.blocking, Vec::<String>::new());
    let known = install
        .notes
        .iter()
        .any(|n| n.contains("only known when the method runs") && n.contains("holds its 200 uL"));
    assert!(known, "{:?}", install.notes);
    // The bundle's tip held 200 uL: the destination's own 200 uL tip.
    assert!(tips(&install)
        .iter()
        .any(|n| n.contains("loads 'MK-96-200F'")));
}

#[test]
fn no_tipbox_the_tool_loads_blocks_and_writes_nothing() {
    let (out, method) = pair("VVP96", "96SV");
    let strip = |file: std::path::PathBuf| depths(&file, |_| Some("LV;5".to_string()));
    strip(out.path().join("MK200/User.TipType.config"));
    strip(out.path().join("ProgramData/Labware/DDX.TipType.config"));
    let before = std::fs::read(out.path().join("MK200/User.TipboxType.config")).unwrap();
    let install = planned(&out, &method);
    // One finding per tipbox the method tree loads from.
    let found = &install.blocking;
    let stamp = found
        .iter()
        .find(|f| f.contains("load tips from 'DDX-96-200F'"));
    // The finding names what the tip must hold (the mock's volume).
    let holds = |f: &String| f.split("holds ").nth(1).is_some_and(|r| r.ends_with(" uL"));
    assert!(stamp.is_some_and(holds), "{found:?}");
    assert!(
        found.iter().all(|f| f.contains("no 8x12 tipbox")),
        "{found:?}"
    );
    assert!(install.decisions.is_empty(), "nothing is asked or written");
    let after = std::fs::read(out.path().join("MK200/User.TipboxType.config")).unwrap();
    assert_eq!(before, after);
}
