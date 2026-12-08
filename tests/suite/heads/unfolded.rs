//! Quadrant work of a 96-channel head that is not one whole 384 stamp
//! (tests/features/import/heads.feature, "Quadrants" and "Volumes"): each
//! blocks, names the step and says what the distribution is; a volume past
//! the 384SV tool runs in passes. So does a
//! bundle whose manifest cannot say what the passes are.
use super::quadrants::{change, name};
use super::room::jump;
use super::{edit, index, planned, stamped};
use lynxer::export::export;
use lynxer::import::bundle::plan;
use lynxer::model::install::Install;
use lynxer::model::method::Step;
use std::path::Path;

/// A quadrant stamp of `from` written `how`, and a sibling with a 384SV.
fn quadrants(how: &str, from: &str) -> (tempfile::TempDir, std::path::PathBuf) {
    stamped(81, &format!("plates=384,quadrants={how},"), from, "384SV")
}

/// The indexes of the `n`th tip cycle's Load Tips and Eject Tips.
pub(super) fn cycle(steps: &[Step], n: usize) -> (usize, usize) {
    let at = |verb: &str| {
        let found = (0..steps.len()).filter(|i| name(&steps[*i]).starts_with(verb));
        { found }.nth(n).unwrap()
    };
    (at("Load Tips("), at("Eject Tips("))
}

/// Give every liquid step of the `n`th tip cycle the volume `volume`.
fn volume(steps: &mut [Step], n: usize, volume: &str) {
    let span = cycle(steps, n);
    only(steps, span, volume);
}

/// Give every liquid step of steps `span` the volume `volume`.
pub(super) fn only(steps: &mut [Step], span: (usize, usize), volume: &str) {
    for step in &mut steps[span.0..=span.1] {
        let items = step.properties.parameters.iter_mut();
        for item in items.flat_map(|p| &mut p.items.items) {
            if item.simple[0].value.ends_with(".volume") {
                item.simple[1].value = volume.to_string();
            }
        }
    }
}

/// What blocks the 96SV stamp of seed 82 once `differ` rewrote it.
fn blocked(differ: impl FnOnce(&mut Vec<Step>)) -> Vec<String> {
    let (out, method) = stamped(82, "plates=384,", "96SV", "384SV");
    edit(&method, differ);
    planned(&out, &method).blocking
}

#[test]
fn quadrants_that_differ_in_volume_do_not_fit_384sv() {
    let found = blocked(|steps| {
        (0..4).for_each(|n| volume(steps, n, "10"));
        volume(steps, 3, "20");
    });
    assert_eq!(found.len(), 1, "{found:?}");
    let says = "quadrant 4 differs from the others in 'volume' (10, 10, 10, 20); 384SV moves every quadrant alike";
    assert!(found[0].contains(says), "{found:?}");
    assert!(found[0].starts_with("Stamp 96SV 01.met step "), "{found:?}");
    assert!(
        found[0].contains(": Aspirate(96SV), quadrant 4"),
        "{found:?}"
    );
}

#[test]
fn three_quadrants_are_not_a_whole_stamp() {
    let found = blocked(|steps| {
        let (load, eject) = cycle(steps, 3);
        steps.drain(load..=eject);
    });
    assert_eq!(found.len(), 1, "{found:?}");
    let says =
        "a 384-well plate, on 3 of four quadrant passes (row and column offsets 0 0, 0 1, 1 0)";
    assert!(found[0].contains(says), "{found:?}");
    assert!(found[0].starts_with("Stamp 96SV 01.met step "), "{found:?}");
}

#[test]
fn an_offset_only_the_run_knows_blocks_naming_the_step() {
    let found = blocked(|steps| {
        for step in steps
            .iter_mut()
            .filter(|s| name(s).starts_with("Dispense("))
        {
            let items = &mut step.properties.parameters.as_mut().unwrap().items.items;
            let row = items.iter_mut().find(|i| i.simple[0].value == "rowOffset");
            let row = row.unwrap();
            row.simple[0].value = "rowOffsetVariable".to_string();
            row.simple[1].value = "asked.row".to_string();
        }
    });
    assert!(!found.is_empty());
    for finding in &found {
        assert!(
            finding.contains("Dispense(96SV) takes its row from a variable"),
            "{finding}"
        );
        assert!(finding.contains("'asked.row'"), "{finding}");
    }
}

#[test]
fn a_volume_above_what_a_384sv_channel_holds_runs_in_passes() {
    // The 384SV tool holds 80 uL: the folded stamp of 150 uL a channel runs
    // as two passes of 75 uL.
    let (out, method) = stamped(82, "plates=384,", "96SV", "384SV");
    edit(&method, |steps| {
        (0..4).for_each(|n| volume(steps, n, "150"))
    });
    let install = planned(&out, &method);
    assert_eq!(install.blocking, Vec::<String>::new());
    let stamp = super::tips::wrote(&install, "01.met");
    let moved = |verb: &str| -> Vec<String> {
        let steps = stamp
            .steps()
            .iter()
            .filter(|s| name(s) == format!("{verb}(384SV)"));
        steps
            .map(|s| s.get_parameter("A01.volume").unwrap_or_default())
            .collect()
    };
    assert_eq!(moved("Aspirate"), ["75", "75"]);
    // Dispense(384SV) names no volume: each gives what its pass took.
    assert_eq!(moved("Dispense").len(), 2);
}

#[test]
fn a_dispense_of_part_of_what_the_tips_hold_does_not_empty_them() {
    let found = blocked(|steps| {
        for n in 0..4 {
            let (load, eject) = cycle(steps, n);
            let at = load + index(&steps[load..=eject], "Dispense(96SV)");
            only(steps, (at, at), "1");
        }
    });
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(
        found[0].contains("dispenses 1 uL and its tips hold"),
        "{found:?}"
    );
    assert!(
        found[0].contains("a 384SV Dispense names no volume"),
        "{found:?}"
    );
}

#[test]
fn a_plain_96_well_stamp_is_no_384_stamp() {
    let (out, method) = stamped(82, "plates=96,", "96SV", "384SV");
    let found = planned(&out, &method).blocking;
    assert!(!found.is_empty());
    for finding in &found {
        let narrow = finding.contains("a 96-well plate; a 384SV stamps a 384-well plate");
        let single = finding.contains("on 1 of four quadrant passes");
        assert!(narrow || single, "{finding}");
        assert!(finding.contains(".met step "), "{finding}");
    }
}

#[test]
fn a_loop_that_does_other_work_keeps_its_quadrants() {
    let (out, method) = quadrants("looped", "96SV");
    edit(&method, |steps| {
        // A jump to the step after it: other work that changes no step run.
        let at = index(steps, "Load Tips(96SV)");
        steps.insert(at, jump(at + 1));
    });
    let found = planned(&out, &method).blocking;
    assert_eq!(found.len(), 1, "{found:?}");
    let says = "Go To Step runs in the loop that steps the quadrants and does other work";
    assert!(found[0].contains(says), "{found:?}");
}

/// The bundle of MK100's stamp, changed after export by `change`.
fn bundled(out: &Path, method: &Path, change: impl FnOnce(String) -> String) -> Install {
    let name = method.file_name().unwrap().to_string_lossy();
    let (bytes, _) = export(&out.join("MK100"), &name).unwrap();
    let dir = out.join("unpacked");
    let archive = zip::ZipArchive::new(std::io::Cursor::new(bytes));
    archive.unwrap().extract(&dir).unwrap();
    let manifest = dir.join("MK100/manifest.toml");
    let text = std::fs::read_to_string(&manifest).unwrap();
    std::fs::write(&manifest, change(text)).unwrap();
    plan(&dir.join("MK100"), &out.join("MK200")).unwrap()
}

#[test]
fn a_bundle_without_the_record_of_passes_is_exported_again() {
    let (out, method) = quadrants("looped", "96SV");
    let old = bundled(out.path(), &method, |text| {
        let mut manifest: toml::Table = text.parse().unwrap();
        manifest.remove("passes").unwrap();
        manifest.insert("format".to_string(), toml::Value::Integer(1));
        toml::to_string(&manifest).unwrap()
    });
    assert_eq!(old.blocking.len(), 1, "{:?}", old.blocking);
    assert!(
        old.blocking[0].contains("export it again"),
        "{:?}",
        old.blocking
    );
    // Between 96-channel heads nothing needs the record.
    let (out, method) = stamped(61, "plates=384,", "VVP96", "96SV");
    let plain = bundled(out.path(), &method, |text| {
        text.replace("format = 2", "format = 1")
    });
    assert_eq!(plain.blocking, Vec::<String>::new());
}

#[test]
fn methods_changed_after_export_are_exported_again() {
    let (out, method) = quadrants("one-after-other", "96SV");
    let name = method.file_name().unwrap().to_string_lossy().to_string();
    let (bytes, _) = export(&out.path().join("MK100"), &name).unwrap();
    let dir = out.path().join("unpacked");
    let archive = zip::ZipArchive::new(std::io::Cursor::new(bytes));
    archive.unwrap().extract(&dir).unwrap();
    change(&dir.join("MK100/Methods").join(&name), |method| {
        let steps = method.steps_mut();
        let (load, eject) = cycle(steps, 3);
        steps.drain(load..=eject);
    });
    let found = plan(&dir.join("MK100"), &out.path().join("MK200")).unwrap();
    let again = found
        .blocking
        .iter()
        .filter(|b| b.contains("export it again"));
    assert_eq!(again.count(), 1, "{:?}", found.blocking);
}
