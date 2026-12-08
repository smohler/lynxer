//! What writing a tip cycle four times needs around it
//! (tests/features/import/heads.feature, "Quadrants"): a Dispense that
//! empties its tips names what they hold, a Go To Step still lands where
//! it did, and the three more tipboxes need nests, so a deck with no room
//! for them blocks.
use super::quadrants::{change, cycles, name, nest, value};
use super::tips::wrote;
use super::{index, planned, stamped};
use lynxer::export::export;
use lynxer::import::bundle::plan;
use lynxer::mock::run::{run, Args};
use lynxer::model::install::Install;
use lynxer::model::method::{MM4Method, Step};
use std::collections::BTreeSet;
use tempfile::TempDir;

/// A step of the mock's tour of the Logic commands.
pub(super) fn logic(command: &str) -> Step {
    let out = tempfile::tempdir().unwrap();
    let args = Args {
        seed: 85,
        instruments: 1,
        methods: 1,
        out: out.path().to_path_buf(),
        zip: false,
        with: vec!["tour,tools=96SV".to_string()],
        cover: false,
        seed_name: false,
        fleet: false,
    };
    run(&args).unwrap();
    let tour = MM4Method::from_file(out.path().join("MK100/Methods/Tour/Logic.met")).unwrap();
    tour.steps()[index(tour.steps(), command)].clone()
}

/// A Go To Step as the mock's tour writes it, naming step `target`.
pub(super) fn jump(target: usize) -> Step {
    let mut step = logic("Go To Step");
    super::set(&mut step, "TargetStep", &target.to_string());
    step
}

#[test]
fn a_go_to_step_keeps_its_target_in_every_pass() {
    let (out, method) = stamped(80, "plates=384,", "384SV", "96SV");
    change(&method, |method| {
        let steps = method.steps_mut();
        let (load, eject) = (
            index(steps, "Load Tips(384SV)"),
            index(steps, "Eject Tips(384SV)"),
        );
        // One jump before the cycle to its Load Tips, one inside to its Eject
        // Tips, each the step after it: the walk follows Go To (smohler/lynxer-archive#70), so a
        // jump elsewhere changes what runs, and a step a jump lands on holds
        // no known amount, so neither lands between Load Tips and Dispense.
        steps.insert(eject, jump(eject + 2));
        steps.insert(load, jump(load + 1));
    });
    let install = planned(&out, &method);
    assert_eq!(install.blocking, Vec::<String>::new());
    let after = wrote(&install, "01.met");
    let steps = after.steps();
    let jumps: Vec<usize> = (0..steps.len())
        .filter(|n| name(&steps[*n]) == "Go To Step")
        .collect();
    let targets: Vec<usize> = jumps
        .iter()
        .map(|n| value(&steps[*n], "TargetStep").unwrap().parse().unwrap())
        .collect();
    let ejects = (0..steps.len()).filter(|n| name(&steps[*n]) == "Eject Tips(96SV)");
    assert_eq!(ejects.count(), 4);
    assert_eq!(jumps.len(), 5, "the one before the cycle, one in each pass");
    let next: Vec<usize> = jumps.iter().map(|n| n + 1).collect();
    assert_eq!(targets, next, "each still lands on the step after it");
}

/// Leave every method of MK100 only the nests it puts labware on.
fn crowd(out: &TempDir) {
    for entry in walkdir::WalkDir::new(out.path().join("MK100/Methods")) {
        let path = entry.unwrap().into_path();
        if path.extension().is_some_and(|e| e == "met") {
            change(&path, |method| {
                for map in &mut method.resource_maps {
                    map.stacks.retain(|s| !s.elements.is_empty());
                }
            });
        }
    }
}

/// Leave MK200's deck `keep` nests.
fn shrink(out: &TempDir, keep: usize) {
    let file = out
        .path()
        .join("MK200/Configuration/Lynx.Left.Worktable.config");
    let text = std::fs::read_to_string(&file).unwrap();
    let (mut kept, mut left) = (String::new(), keep);
    for (n, record) in text.split("<MMLocation>").enumerate() {
        let nest = n > 0 && record.contains("<IsWaste>false") && !record.contains("SOURCETAG");
        if nest && left == 0 {
            // Keep what follows the last record: the closing tags.
            kept.push_str(
                record
                    .split("</MMLocation>")
                    .nth(1)
                    .unwrap_or_default()
                    .trim_start(),
            );
            continue;
        }
        left -= usize::from(nest);
        kept.push_str(if n > 0 { "<MMLocation>" } else { "" });
        kept.push_str(record);
    }
    std::fs::write(file, kept).unwrap();
}

/// The import of MK100's second stamp alone, which calls no other method.
fn leaf(out: &TempDir) -> Install {
    let (bytes, _) = export(&out.path().join("MK100"), "Common/Stamp 384SV 02.met").unwrap();
    let bundle = out.path().join("leaf.bdl");
    std::fs::write(&bundle, bytes).unwrap();
    plan(&bundle, &out.path().join("MK200")).unwrap()
}

#[test]
fn a_deck_with_no_room_for_four_tipboxes_blocks() {
    let (out, _) = stamped(80, "plates=384,", "384SV", "96SV");
    crowd(&out);
    // Three nests in use and none to spare: the tipbox nest becomes four.
    let install = leaf(&out);
    assert_eq!(install.blocking, Vec::<String>::new());
    let after = wrote(&install, "02.met");
    let nests: BTreeSet<String> = cycles(&after)
        .iter()
        .map(|c| nest(&after, &c.0).0)
        .collect();
    assert_eq!(nests.len(), 4, "{nests:?}");
    shrink(&out, 4);
    let install = leaf(&out);
    let nests = "The methods place labware on 6 nests of the Left worktable; 'MK200' has 4 nests";
    assert_eq!(install.blocking, vec![nests.to_string()]);
    assert!(install.decisions.is_empty(), "nothing is written");
}

/// A 384SV Dispense names no volume: it empties its tips. The 96-channel
/// step names what they hold; a volume only the run knows cannot follow.
#[test]
fn a_dispense_that_empties_its_tips_names_what_they_hold() {
    for (to, last) in [("96SV", "A01.volume"), ("VVP96", "H12.volume")] {
        let (out, method) = stamped(80, "plates=384,", "384SV", to);
        let before = MM4Method::from_file(&method).unwrap();
        let aspirate = &before.steps()[index(before.steps(), "Aspirate(384SV)")];
        let dispense = &before.steps()[index(before.steps(), "Dispense(384SV)")];
        assert_eq!(value(dispense, "A01.volume"), None);
        let after = wrote(&planned(&out, &method), "01.met");
        let poured = after
            .steps()
            .iter()
            .filter(|s| name(s).starts_with("Dispense("));
        let poured: Vec<Option<String>> = poured.map(|s| value(s, last)).collect();
        assert_eq!(poured, vec![value(aspirate, "A01.volume"); 4], "{to}");
        change(&method, |method| {
            let at = index(method.steps(), "Aspirate(384SV)");
            super::set(
                &mut method.steps_mut()[at],
                "A01.volumeVariable",
                "run.volume",
            );
        });
        let found = planned(&out, &method).blocking;
        assert!(
            found.iter().any(|f| f.contains("empties its tips")),
            "{found:?}"
        );
    }
}
