//! What a fold up to 384SV leaves in place and what it cannot account
//! for, and a destination carrying two heads the methods could move to
//! (tests/features/import/heads.feature, "Quadrants").
use super::quadrants::{name, value};
use super::room::{jump, logic};
use super::tips::wrote;
use super::unfolded::{cycle, only};
use super::{edit, index, planned, set, stamped};
use lynxer::model::install::Install;
use lynxer::model::method::MM4Method;

const STAMP: &str = "Stamp 96SV 01.met";

/// A quadrant stamp of `from` written `how`, and a sibling carrying `to`.
fn quadrants(how: &str, from: &str, to: &str) -> (tempfile::TempDir, std::path::PathBuf) {
    stamped(81, &format!("plates=384,quadrants={how},"), from, to)
}

/// The index of the first `command` step of the method at `path`.
fn first(path: &std::path::Path, command: &str) -> usize {
    index(MM4Method::from_file(path).unwrap().steps(), command)
}

/// The one translation the import asks to confirm.
fn translation(install: &Install) -> String {
    let asked = install.decisions.iter().map(|d| d.prompt().clone());
    let asked: Vec<String> = asked.filter(|p| p.starts_with("Translate")).collect();
    assert_eq!(asked.len(), 1, "{asked:?}");
    asked[0].clone()
}

#[test]
fn vvp96_channels_that_differ_do_not_fit_384sv() {
    let (out, method) = quadrants("one-after-other", "VVP96", "384SV");
    let at = first(&method, "Aspirate(VVP96)");
    edit(&method, |steps| set(&mut steps[at], "C05.volume", "3"));
    let found = planned(&out, &method).blocking;
    assert_eq!(found.len(), 1, "{found:?}");
    let names =
        format!("Stamp VVP96 01.met step {at}: channel C05 differs from the others in 'volume'");
    assert!(found[0].starts_with(&names), "{found:?}");
    assert!(
        found[0].ends_with("384SV moves every channel alike"),
        "{found:?}"
    );
}

#[test]
fn a_go_to_step_past_the_folded_passes_still_lands_on_its_step() {
    let (out, method) = quadrants("one-after-other", "96SV", "384SV");
    edit(&method, |steps| {
        let (_, eject) = cycle(steps, 3);
        // Once inserted, the jump names the Unload Tool right after it.
        let target = index(steps, "Unload Tool(96SV)") + 1;
        steps.insert(eject + 1, jump(target));
    });
    let install = planned(&out, &method);
    assert_eq!(install.blocking, Vec::<String>::new());
    let after = wrote(&install, STAMP);
    let steps = after.steps();
    let target = value(&steps[index(steps, "Go To Step")], "TargetStep");
    let target: usize = target.unwrap().parse().unwrap();
    assert_eq!(name(&steps[target]), "Unload Tool(384SV)");
}

#[test]
fn a_step_that_still_reads_a_loop_variable_keeps_the_loop() {
    let (out, method) = quadrants("looped", "96SV", "384SV");
    let at = first(&method, "Loop Until") + 1;
    edit(&method, |steps| {
        let dispense = &steps[index(steps, "Dispense(96SV)")];
        let row = value(dispense, "rowOffsetVariable").unwrap();
        let mut note = steps[index(steps, "Comment")].clone();
        set(&mut note, "Comment", &format!("the last row was #{row}#"));
        steps.insert(at, note);
    });
    let found = planned(&out, &method).blocking;
    assert_eq!(found.len(), 1, "{found:?}");
    let names = format!("{STAMP} step {at}: Comment reads '");
    assert!(found[0].starts_with(&names), "{found:?}");
    let says = "which only the loop that stepped the quadrants set";
    assert!(found[0].contains(says), "{found:?}");
}

#[test]
fn a_liquid_step_export_never_saw_run_blocks() {
    let (out, method) = quadrants("looped", "96SV", "384SV");
    let at = first(&method, "Mix(96SV)");
    edit(&method, |steps| {
        let held = steps[at].properties.simple_properties.iter_mut();
        let enabled = { held }.find(|p| p.name == "Enabled").unwrap();
        enabled.value = "False".to_string();
    });
    let found = planned(&out, &method).blocking;
    assert_eq!(found.len(), 1, "{found:?}");
    let names = format!("{STAMP} step {at}: the step did not run when export walked the tree");
    assert!(found[0].starts_with(&names), "{found:?}");
}

/// A fold takes steps out before the rest is rewritten; a finding on a
/// step that stays names it where the exported method has it.
#[test]
fn a_finding_after_a_fold_names_the_step_as_exported() {
    let (out, method) = quadrants("looped", "96SV", "384SV");
    let at = first(&method, "Dispense(96SV)");
    assert!(at > first(&method, "Begin Loop"));
    edit(&method, |steps| only(steps, (at, at), "1"));
    let found = planned(&out, &method).blocking;
    assert_eq!(found.len(), 1, "{found:?}");
    let names = format!("{STAMP} step {at}: ");
    assert!(found[0].starts_with(&names), "{found:?}");
    assert!(found[0].contains("dispenses 1 uL"), "{found:?}");
}

/// VVP96 work moves to 96SV step for step where it can; quadrant passes
/// a loop steps cannot, and fold up to the 384SV the destination also has.
#[test]
fn a_destination_with_two_heads_takes_the_one_the_work_fits() {
    let (out, method) = quadrants("looped", "VVP96", "384SV+96SV");
    let install = planned(&out, &method);
    assert_eq!(install.blocking, Vec::<String>::new());
    let asked = translation(&install);
    assert!(asked.starts_with("Translate VVP96 to 384SV: "), "{asked}");
    let (out, method) = stamped(60, "", "VVP96", "384SV+96SV");
    let install = planned(&out, &method);
    assert_eq!(install.blocking, Vec::<String>::new());
    let asked = translation(&install);
    assert!(asked.starts_with("Translate VVP96 to 96SV: "), "{asked}");
}

#[test]
fn work_that_fits_neither_head_says_why_for_each() {
    let (out, method) = quadrants("looped", "VVP96", "384SV+96SV");
    let at = first(&method, "Aspirate(VVP96)");
    edit(&method, |steps| set(&mut steps[at], "C05.volume", "3"));
    let found = planned(&out, &method).blocking;
    let differs = |head: &str| {
        let start = format!("To {head}: Stamp VVP96 01.met step {at}: ");
        let ours = found.iter().filter(|f| f.starts_with(&start));
        { ours }.any(|f| f.contains("channel C05 differs"))
    };
    assert!(differs("96SV") && differs("384SV"), "{found:?}");
    let other = found.iter().filter(|f| !f.starts_with("To "));
    assert_eq!(other.count(), 0, "{found:?}");
}

/// The String Builder steps of a looped quadrant stamp that set its tipbox
/// variable, and that variable.
fn tip_settings(steps: &[lynxer::model::method::Step]) -> (Vec<usize>, String) {
    let sets = |n: &usize| {
        let s = &steps[*n];
        let set = value(s, "AssignToVariable");
        name(s) == "String Builder" && set.is_some_and(|v| v.ends_with(".tips"))
    };
    let at: Vec<usize> = (0..steps.len()).filter(sets).collect();
    let var = value(&steps[at[0]], "AssignToVariable").unwrap_or_default();
    (at, var)
}

#[test]
fn a_looped_quadrant_stamp_goes_to_vvp96_one_tip_step_per_tipbox() {
    let (out, method) = quadrants("looped", "96SV", "VVP96");
    let install = planned(&out, &method);
    assert_eq!(install.blocking, Vec::<String>::new());
    let after = wrote(&install, STAMP);
    let loads = after
        .steps()
        .iter()
        .filter(|s| name(s) == "Load Tips(VVP96)");
    let plates: Vec<String> = loads
        .map(|s| value(s, "plate").unwrap_or_default())
        .collect();
    assert_eq!(plates.len(), 4, "{plates:?}");
    assert!(plates.iter().all(|p| !p.is_empty()), "{plates:?}");
}

#[test]
fn a_pass_whose_tipbox_comes_from_a_user_input_still_blocks() {
    let (out, method) = quadrants("looped", "96SV", "VVP96");
    let mut var = String::new();
    edit(&method, |steps| {
        let (at, tips) = tip_settings(steps);
        let mut ask = logic("User Input");
        set(&mut ask, "VariableName", &tips);
        steps[at[1]] = ask;
        var = tips;
    });
    let found = planned(&out, &method).blocking;
    let blocks = format!("reads 'plate' from the variable '{var}', which a VVP96 step cannot");
    assert!(found.iter().any(|f| f.contains(&blocks)), "{found:?}");
}
