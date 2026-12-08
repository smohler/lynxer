//! If / Else If / Else chains walked as MM4 runs them (smohler/lynxer-archive#73): every If or
//! Else If arm whose condition holds runs, Else only when none before it
//! did. MM4 1.4.9217 on the Concentrator's `Edge/Else If.met` with n = 1 ran
//! A1, A2, A4 and B2, B3 (tests/data/mm4/Concentrator-Edge-elseif-mm4-1.log
//! on test/design-problem).
use super::kit::*;
use crate::model::method::Step;

/// `If` on the first condition, `Else If` on the rest, a dispense of its
/// own volume in each arm, an `Else` arm when `otherwise` is given.
fn chain(arms: &[(&str, &str, &str)], otherwise: Option<&str>) -> Vec<Step> {
    let mut steps = Vec::new();
    for (k, (op, value, volume)) in arms.iter().enumerate() {
        let name = if k == 0 { "If" } else { "Else If" };
        steps.push(when(name, "n", op, value));
        steps.extend(pair(volume, &[]));
    }
    if let Some(volume) = otherwise {
        steps.push(step("Else", &[]));
        steps.extend(pair(volume, &[]));
    }
    steps.push(step("End If", &[]));
    steps
}

fn volumes(steps: Vec<Step>) -> Vec<f64> {
    let record = walk(vec![("Top.met", steps)], &[]);
    assert!(record.unresolved.is_empty(), "{:?}", record.unresolved);
    let moved = liquids(&record);
    assert!(moved.iter().all(|l| l.unsure.is_empty()), "all sure");
    moved.iter().map(|l| l.volumes[0]).collect()
}

#[test]
fn every_else_if_that_holds_runs_as_mm4_ran_them() {
    let mut steps = vec![set("n", "1"), load("TIPS_1")];
    let a = [
        ("==", "1", "1"),
        ("==", "1", "2"),
        ("==", "2", "3"),
        ("<", "5", "4"),
    ];
    steps.extend(chain(&a, Some("5")));
    let b = [("==", "2", "6"), ("==", "1", "7"), ("==", "1", "8")];
    steps.extend(chain(&b, Some("9")));
    assert_eq!(volumes(steps), [1., 1., 2., 2., 4., 4., 7., 7., 8., 8.]);
}

#[test]
fn else_runs_only_when_no_arm_before_it_did() {
    let mut steps = vec![set("n", "3"), load("TIPS_1")];
    steps.extend(chain(&[("==", "1", "1"), ("==", "2", "2")], Some("3")));
    assert_eq!(volumes(steps), [3., 3.]);
}

#[test]
fn a_condition_sees_what_the_arms_before_it_assigned() {
    let mut steps = vec![set("n", "1"), load("TIPS_1"), when("If", "n", "==", "1")];
    steps.push(set("n", "2"));
    steps.push(when("Else If", "n", "==", "2"));
    steps.extend(pair("3", &[]));
    steps.push(step("Else", &[]));
    steps.extend(pair("4", &[]));
    steps.push(step("End If", &[]));
    assert_eq!(volumes(steps), [3., 3.]);
}

/// (volume, walked in doubt) of every liquid step, and the unresolved steps.
fn runs(steps: Vec<Step>) -> (Vec<(f64, bool)>, Vec<usize>) {
    let record = walk(vec![("Top.met", steps)], &[]);
    let seen = liquids(&record)
        .iter()
        .map(|l| (l.volumes[0], l.unsure.contains(&"run".to_string())))
        .collect();
    (seen, record.unresolved.iter().map(|u| u.step).collect())
}

/// `If n == 1` with dispense 1, an `Else If` on `asked` (never set) with
/// `undecided` then dispense 2, `Else If n == 1` with dispense 3, `Else`
/// with dispense 4.
fn undecided(undecided: Vec<Step>) -> Vec<Step> {
    let mut steps = vec![set("n", "1"), load("TIPS_1"), when("If", "n", "==", "1")];
    steps.extend(pair("1", &[]));
    steps.push(when("Else If", "asked", "==", "1"));
    steps.extend(undecided);
    steps.extend(pair("2", &[]));
    steps.push(when("Else If", "n", "==", "1"));
    steps.extend(pair("3", &[]));
    steps.push(step("Else", &[]));
    steps.extend(pair("4", &[]));
    steps.push(step("End If", &[]));
    steps
}

#[test]
fn only_the_undecided_arm_is_in_doubt() {
    let (seen, at) = runs(undecided(vec![]));
    let want = [
        (1., false),
        (1., false),
        (2., true),
        (2., true),
        (3., false),
        (3., false),
    ];
    assert_eq!(seen, want, "n is still 1; the If ran, so no Else");
    assert_eq!(at, [5], "the Else If on 'asked'");
}

#[test]
fn what_an_undecided_arm_assigns_leaves_later_arms_in_doubt() {
    let (seen, at) = runs(undecided(vec![set("n", "2")]));
    let want = [
        (1., false),
        (1., false),
        (2., true),
        (2., true),
        (3., true),
        (3., true),
    ];
    assert_eq!(seen, want, "n may be 2 now; the If ran, so no Else");
    assert_eq!(at, [5, 9], "the Else If on 'asked', then on the lost 'n'");
}

#[test]
fn else_is_in_doubt_when_no_arm_surely_ran() {
    let mut steps = vec![
        set("n", "3"),
        load("TIPS_1"),
        when("If", "asked", "==", "1"),
    ];
    steps.extend(pair("1", &[]));
    steps.push(when("Else If", "n", "==", "1"));
    steps.extend(pair("2", &[]));
    steps.push(step("Else", &[]));
    steps.extend(pair("3", &[]));
    steps.push(step("End If", &[]));
    let (seen, at) = runs(steps);
    assert_eq!(seen, [(1., true), (1., true), (3., true), (3., true)]);
    assert_eq!(at, [2]);
}

#[test]
fn else_reads_the_state_no_arm_changed() {
    let mut steps = vec![
        set("row", "0"),
        load("TIPS_1"),
        when("If", "asked", "==", "1"),
    ];
    steps.push(set("row", "1"));
    steps.extend(pair("1", &[]));
    steps.push(step("Else", &[]));
    steps.extend(pair("2", &[("rowOffsetVariable", "row")]));
    steps.push(step("End If", &[]));
    steps.extend(pair("3", &[("rowOffsetVariable", "row")]));
    let record = walk(vec![("Top.met", steps)], &[]);
    let moved = liquids(&record);
    let unsure: Vec<Vec<String>> = moved.iter().map(|l| l.unsure.clone()).collect();
    let run = || vec!["run".to_string()];
    assert_eq!(
        unsure[3],
        run(),
        "the Else runs only if the If did not: row is 0"
    );
    assert_eq!(unsure[5], ["row"], "after the chain row may be 0 or 1");
    let at: Vec<usize> = record.unresolved.iter().map(|u| u.step).collect();
    assert_eq!(at, [2, 11], "the If, then the Dispense after the chain");
}
