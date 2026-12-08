//! Go To Label and Go To Step walked as MM4 runs them (smohler/lynxer-archive#70). The
//! Concentrator's `Edge/Go To.met` dispenses 500 uL three times through a
//! Label and an If'd Go To (tests/data/mm4/Concentrator-Edge-goto-offset-mm4-1.log
//! on test/design-problem: three Dispense CommandStarted).
use super::kit::*;
use crate::model::method::Step;
use crate::model::pass::Record;

fn label(name: &str) -> Step {
    step("Label", &[("Data", name)])
}

fn to_label(name: &str) -> Step {
    step(
        "Go To Label",
        &[("TargetLabel", name), ("TargetLabelVariable", "")],
    )
}

/// (volume, walked in doubt) of every liquid step, and the gap steps.
fn runs(record: &Record) -> (Vec<(f64, bool)>, Vec<usize>) {
    let seen = liquids(record)
        .iter()
        .map(|l| (l.volumes[0], l.unsure.contains(&"run".to_string())))
        .collect();
    (seen, record.unresolved.iter().map(|u| u.step).collect())
}

/// `n = 0`, Label `again`, a dispense of 5, `n += 1`, `If n < 3` around
/// `jump`, End If, then a dispense of 9.
fn again(jump: Step, test: (&str, &str, &str)) -> Vec<Step> {
    let mut steps = vec![set("n", "0"), load("TIPS_1"), label("again")];
    steps.extend(pair("5", &[]));
    steps.push(set("n", "#n#+1"));
    steps.extend([
        when("If", test.0, test.1, test.2),
        jump,
        step("End If", &[]),
    ]);
    steps.extend(pair("9", &[]));
    steps
}

#[test]
fn a_go_to_on_a_decided_if_runs_the_span_again() {
    let record = walk(
        vec![("Top.met", again(to_label("again"), ("n", "<", "3")))],
        &[],
    );
    let (seen, gaps) = runs(&record);
    let five = [(5., false), (5., false)];
    assert_eq!(
        seen,
        [&five[..], &five, &five, &[(9., false), (9., false)]].concat()
    );
    assert!(gaps.is_empty(), "{:?}", record.unresolved);
}

#[test]
fn go_to_step_counts_from_zero() {
    let jump = step(
        "Go To Step",
        &[("TargetStep", "2"), ("TargetStepVariable", "")],
    );
    let record = walk(vec![("Top.met", again(jump, ("n", "<", "2")))], &[]);
    assert_eq!(runs(&record).0.len(), 6, "two passes, then the 9");
}

#[test]
fn an_undecided_jump_back_loses_what_the_span_assigns() {
    let mut steps = again(to_label("again"), ("asked", "==", "1"));
    steps.extend(pair("7", &[("rowOffsetVariable", "n")]));
    let record = walk(vec![("Top.met", steps)], &[]);
    let (seen, gaps) = runs(&record);
    assert!(
        seen.iter().all(|(_, doubt)| !doubt),
        "every step runs at least once"
    );
    assert_eq!(
        gaps,
        [6, 7, 12],
        "the If, the Go To, the dispense reading n"
    );
    let n = &liquids(&record)[5];
    assert_eq!(n.unsure, ["row"], "n is 1 or more");
}

#[test]
fn a_jump_forward_skips_or_leaves_the_rest_in_doubt() {
    let skip = |test: (&str, &str, &str)| {
        let mut steps = vec![
            set("n", "1"),
            load("TIPS_1"),
            when("If", test.0, test.1, test.2),
        ];
        steps.extend([to_label("on"), step("End If", &[])]);
        steps.extend(pair("2", &[]));
        steps.push(label("on"));
        steps.extend(pair("3", &[]));
        runs(&walk(vec![("Top.met", steps)], &[]))
    };
    assert_eq!(
        skip(("n", "==", "1")),
        (vec![(3., false), (3., false)], vec![])
    );
    let (seen, gaps) = skip(("asked", "==", "1"));
    assert_eq!(seen, [(2., true), (2., true), (3., true), (3., true)]);
    assert_eq!(gaps, [2, 3]);
}

#[test]
fn a_jump_the_walk_cannot_take_is_a_gap_and_doubt() {
    let mut into = vec![load("TIPS_1"), to_label("inside")];
    into.extend([step(
        "Begin Loop",
        &[("VariableName", "i"), ("VariableValue", "1")],
    )]);
    into.push(label("inside"));
    into.push(step(
        "Loop Until",
        &[
            ("VariableName", "i"),
            ("VariableValue", "3"),
            ("Operator", "=="),
        ],
    ));
    into.extend(pair("4", &[]));
    let record = walk(vec![("Top.met", into)], &[]);
    let gap = &record.unresolved[0];
    assert_eq!(gap.step, 1);
    assert!(gap.why.contains("inside a block"), "{}", gap.why);
    let mut missing = vec![load("TIPS_1"), to_label("nowhere")];
    missing.extend(pair("4", &[]));
    let (seen, gaps) = runs(&walk(vec![("Top.met", missing)], &[]));
    assert_eq!((seen, gaps), (vec![(4., true), (4., true)], vec![1]));
}

#[test]
fn an_endless_jump_back_stops_with_a_gap() {
    let steps = vec![label("top"), to_label("top")];
    let record = walk(vec![("Top.met", steps)], &[]);
    let gap = &record.unresolved[0];
    assert_eq!(gap.step, 1);
    assert!(gap.why.contains("more than"), "{}", gap.why);
}
