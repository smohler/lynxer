//! What a tip cycle asks of the tipbox chosen for it on a head exchange
//! (tests/features/import/heads.feature, "Tips"): each nest gets the
//! smallest tip that holds what its own cycles carry, air gaps count, Set
//! Tip Type follows the choice, and a volume above the tool's runs in passes.
use super::tips::{depths, tips, volumes, wrote};
use super::{edit, index, planned, seeded};
use lynxer::mock::run::{run, Args};
use lynxer::model::install::Install;
use lynxer::model::method::{MM4Method, Step};
use std::path::PathBuf;
use tempfile::TempDir;

/// Seed 85 (7 uL from MK100's own MK-96-300NF; its sub-methods load system
/// DDX tips), with every tip MK100 places loadable by a VVP96 only.
fn unloadable() -> (TempDir, PathBuf) {
    let (out, method) = seeded(85, "VVP96", "96SV");
    let own = out.path().join("MK100/User.TipType.config");
    depths(&own, |_| Some("LV;8.7".to_string()));
    let system = out.path().join("ProgramData/Labware/DDX.TipType.config");
    let placed = |name: &str| ["DDX-96-300F", "DDX-96-200F"].contains(&name);
    depths(&system, |name| placed(name).then(|| "LV;8.7".to_string()));
    (out, method)
}

/// Give every channel of the first `name` step `key` = `value`.
fn add(steps: &mut [Step], name: &str, key: &str, value: &str) {
    let at = index(steps, name);
    let items = &mut steps[at]
        .properties
        .parameters
        .as_mut()
        .unwrap()
        .items
        .items;
    let volumes: Vec<_> = items
        .iter()
        .filter(|i| i.simple[0].value.ends_with(".volume"))
        .cloned()
        .collect();
    for mut item in volumes {
        let channel = item.simple[0].value.trim_end_matches(".volume").to_string();
        item.simple[0].value = format!("{channel}.{key}");
        item.simple[1].value = value.to_string();
        items.push(item);
    }
}

/// A Set Tip Type(VVP96) step as the mock's tour writes it, naming `tip`.
fn set_tip(tip: &str) -> Step {
    let out = tempfile::tempdir().unwrap();
    let args = Args {
        seed: 85,
        instruments: 1,
        methods: 1,
        out: out.path().to_path_buf(),
        zip: false,
        with: vec!["tour,tools=VVP96".to_string()],
        cover: false,
        seed_name: false,
        fleet: false,
    };
    run(&args).unwrap();
    let tour = MM4Method::from_file(out.path().join("MK100/Methods/Tour/VVP96.met")).unwrap();
    let mut step = tour.steps()[index(tour.steps(), "Set Tip Type(VVP96)")].clone();
    super::set(&mut step, "tipTypeName", tip);
    step
}

/// The tipbox the method `ends` loads its tips from, as written.
fn loaded(install: &Install, ends: &str) -> String {
    let method = wrote(install, ends);
    let load = &method.steps()[index(method.steps(), "Load Tips(96SV)")];
    let instance = load.get_parameter("plate").expect("a plate");
    let stacks = method.resource_maps.iter().flat_map(|m| &m.stacks);
    let mut elems = stacks.flat_map(|s| &s.elements);
    let held = elems.find(|e| e.name == instance).expect("placed");
    held.labware_name.clone()
}

#[test]
fn each_nest_gets_the_smallest_tip_its_own_cycles_need() {
    let (out, method) = unloadable();
    let big = out
        .path()
        .join("MK100/Methods/Transfers/Stamp VVP96 03.met");
    edit(&big, |steps| {
        volumes(steps, "Aspirate(VVP96)", "100");
        volumes(steps, "Dispense(VVP96)", "100");
    });
    let install = planned(&out, &method);
    assert_eq!(install.blocking, Vec::<String>::new());
    // 100 uL in one sub-method does not size the tips of the others: the
    // destination's smallest that holds it is its own 300 uL tip.
    assert_eq!(loaded(&install, "Stamp VVP96 03.met"), "MK-96-300F");
    for small in ["Stamp VVP96 01.met", "Stamp VVP96 02.met"] {
        let tipbox = loaded(&install, small);
        assert!(tipbox.contains("-35"), "{small}: {tipbox}");
    }
}

#[test]
fn air_gaps_count_toward_what_a_tip_holds() {
    // 7 uL alone takes a 35 uL tip; with 30 uL of air gaps, a larger one.
    let (out, method) = unloadable();
    edit(&method, |steps| {
        volumes(steps, "Aspirate(VVP96)", "7");
        volumes(steps, "Dispense(VVP96)", "7");
    });
    assert!(loaded(&planned(&out, &method), "01.met").contains("-35"));
    edit(&method, |steps| {
        add(steps, "Aspirate(VVP96)", "trailingAirGap", "20");
        add(steps, "Aspirate(VVP96)", "leadingAirGap", "10");
    });
    let install = planned(&out, &method);
    assert_eq!(install.blocking, Vec::<String>::new());
    let tipbox = loaded(&install, "01.met");
    assert!(!tipbox.contains("-35"), "{tipbox}: {:?}", tips(&install));
}

#[test]
fn set_tip_type_names_the_tip_type_chosen() {
    let (out, method) = unloadable();
    edit(&method, |steps| {
        let at = index(steps, "Load Tips(VVP96)");
        steps.insert(at, set_tip("MK-96-300NF"));
    });
    let install = planned(&out, &method);
    assert_eq!(install.blocking, Vec::<String>::new());
    let stamp = wrote(&install, "01.met");
    let step = &stamp.steps()[index(stamp.steps(), "Set Tip Type(96SV)")];
    let named = step.get_parameter("tipTypeName");
    assert_eq!(named.as_deref(), Some("DDX-96-35F"));
    let asked = install.decisions.iter().map(|d| d.prompt().clone());
    let old: Vec<String> = asked.filter(|p| p.contains("'MK-96-300NF'")).collect();
    assert_eq!(
        old,
        Vec::<String>::new(),
        "the old tip type is not installed"
    );
}

#[test]
fn a_volume_above_what_the_tool_holds_runs_in_passes() {
    // The 96SV tool holds 1000 uL: 1500 uL runs as two passes of 750 uL on
    // the same tips, after a note.
    let (out, method) = seeded(85, "VVP96", "96SV");
    edit(&method, |steps| {
        volumes(steps, "Aspirate(VVP96)", "1500");
        volumes(steps, "Dispense(VVP96)", "1500");
    });
    let install = planned(&out, &method);
    assert_eq!(install.blocking, Vec::<String>::new());
    let stamp = wrote(&install, "01.met");
    let named = |s: &&Step| s.command_name().unwrap_or_default();
    let moved = |verb: &str| -> Vec<String> {
        let steps = stamp
            .steps()
            .iter()
            .filter(|s| named(s) == format!("{verb}(96SV)"));
        steps
            .map(|s| s.get_parameter("A01.volume").unwrap_or_default())
            .collect()
    };
    assert_eq!(moved("Aspirate"), ["750", "750"]);
    assert_eq!(moved("Dispense"), ["750", "750"]);
    assert_eq!(moved("Load Tips").len(), 1, "the tips stay on");
    let note = stamp
        .steps()
        .iter()
        .filter_map(|s| s.get_parameter("Comment"));
    let note: Vec<String> = note.filter(|c| c.contains("split")).collect();
    assert_eq!(
        note,
        ["lynxer:note:: split: Aspirate(96SV) moves 1500 uL a channel; the 96SV tool holds 1000 uL, so it runs as 2 passes of 750 uL"]
    );
}

#[test]
fn a_volume_above_the_tool_given_in_parts_blocks() {
    // 1500 uL taken up, 750 given: not one Aspirate and its Dispense.
    let (out, method) = seeded(85, "VVP96", "96SV");
    edit(&method, |steps| {
        volumes(steps, "Aspirate(VVP96)", "1500");
        volumes(steps, "Dispense(VVP96)", "750");
    });
    let found = planned(&out, &method).blocking;
    assert_eq!(found.len(), 1, "{found:?}");
    let says = "Aspirate(96SV) carries 1500 uL per channel (volume plus air gaps); the 96SV tool holds at most 1000 uL, and only an Aspirate followed by its Dispense splits";
    assert!(found[0].contains(says), "{found:?}");
    assert!(
        found[0].starts_with("Stamp VVP96 01.met step "),
        "{found:?}"
    );
}
