//! The walk on small hand-built step lists.
use super::kit::*;
use super::value::{fill, number, Vars};
use crate::model::pass::Record;
use crate::model::pass::Value;

#[test]
fn four_cycles_written_out_are_four_passes_of_one() {
    let mut steps = Vec::new();
    for (n, (row, col)) in [("0", "0"), ("0", "1"), ("1", "0"), ("1", "1")]
        .iter()
        .enumerate()
    {
        steps.push(step(
            "Load Tips(96SV)",
            &[("plate", &format!("TIPS_{}", n + 1))],
        ));
        steps.extend(pair("7", &[("rowOffset", row), ("columnOffset", col)]));
        steps.push(eject());
    }
    let record = walk(vec![("Top.met", steps)], &[]);
    assert_eq!(spots(&record), four());
    assert!(record.unresolved.is_empty());
    let dispense = &record.cycles[0].passes[3].steps[1];
    assert_eq!((dispense.rows, dispense.cols, dispense.step), (16, 24, 14));
    assert_eq!(dispense.volumes, [7.0]);
    assert_eq!(record.cycles[0].passes[0].steps[0].rows, 1, "the reservoir");
}

#[test]
fn a_loop_over_fixed_bounds_is_run_through() {
    let record = walk(vec![("Top.met", quadrants(stepped()))], &[]);
    assert_eq!(spots(&record), four());
    assert!(record.unresolved.is_empty(), "{:?}", record.unresolved);
    let pass = &record.cycles[0].passes[2];
    assert_eq!(pass.loops[0].step, 0);
    assert_eq!(pass.load.as_ref().unwrap().step, 21);
}

#[test]
fn assignments_cross_a_run_sub() {
    let call = step("Run Sub", &[("Filename", "Subs\\Pass.met")]);
    let top = quadrants(vec![call]);
    let record = walk(vec![("Top.met", top), ("Subs/Pass.met", stepped())], &[]);
    assert_eq!(spots(&record), four());
    let pass = &record.cycles[0].passes[0];
    assert_eq!(
        (pass.via[0].method.as_str(), pass.via[0].step),
        ("Methods/Top.met", 21)
    );
    assert_eq!(pass.steps[0].method, "Methods/Subs/Pass.met");
}

#[test]
fn a_table_variable_holds_until_the_run_sets_it() {
    let by_variable = [
        ("plate", "DEST"),
        ("A01.volume", "1"),
        ("A01.volumeVariable", "vol"),
    ];
    let mut steps = vec![load("TIPS_1"), step("Dispense(96SV)", &by_variable)];
    steps.push(step("User Input", &[("VariableName", "vol")]));
    steps.push(step("Dispense(96SV)", &by_variable));
    let record = walk(vec![("Top.met", steps)], &[("vol", "12.5")]);
    let moved = liquids(&record);
    assert_eq!(
        (moved[0].volumes.as_slice(), moved[0].unsure.len()),
        (&[12.5][..], 0)
    );
    assert!(moved[1].volumes.is_empty());
    assert_eq!(moved[1].unsure, ["volume"]);
    let [lost] = record.unresolved.as_slice() else {
        panic!("{:?}", record.unresolved);
    };
    assert_eq!((lost.method.as_str(), lost.step), ("Methods/Top.met", 3));
    assert_eq!(lost.command, "Dispense(96SV)");
    assert!(
        lost.why.contains("User Input at Methods/Top.met step 2"),
        "{}",
        lost.why
    );
}

#[test]
fn an_else_if_chain_takes_the_arm_that_holds() {
    let mut steps = vec![set("n", "2"), load("TIPS_1"), when("If", "n", "==", "1")];
    steps.extend(pair("1", &[]));
    steps.push(when("Else If", "n", "Matches", "2"));
    steps.extend(pair("2", &[]));
    steps.push(step("Else", &[]));
    steps.extend(pair("3", &[]));
    steps.push(step("End If", &[]));
    let record = walk(vec![("Top.met", steps)], &[]);
    let volumes: Vec<f64> = liquids(&record).iter().map(|l| l.volumes[0]).collect();
    assert_eq!(volumes, [2.0, 2.0]);
    assert!(record.unresolved.is_empty());
}

#[test]
fn an_if_the_walk_cannot_decide_walks_both_arms_in_doubt() {
    let mut steps = vec![
        set("row", "0"),
        load("TIPS_1"),
        when("If", "asked", "==", "1"),
    ];
    steps.push(set("row", "1"));
    steps.extend(pair("5", &[]));
    steps.push(step("Else", &[]));
    steps.extend(pair("6", &[]));
    steps.push(step("End If", &[]));
    steps.extend(pair("7", &[("rowOffsetVariable", "row")]));
    let record = walk(vec![("Top.met", steps)], &[]);
    let moved = liquids(&record);
    let doubt: Vec<bool> = moved
        .iter()
        .map(|l| l.unsure.contains(&"run".to_string()))
        .collect();
    assert_eq!(doubt, [true, true, true, true, false, false]);
    assert_eq!(moved[5].unsure, ["row"], "set in one arm only");
    let at: Vec<usize> = record.unresolved.iter().map(|u| u.step).collect();
    assert_eq!(at, [2, 11], "the If, then the Dispense that read the row");
}

#[test]
fn a_script_or_an_open_loop_is_never_guessed() {
    let mut steps = vec![set("row", "1"), step("Run Script", &[("Filename", "x.cs")])];
    steps.push(step(
        "Begin Loop",
        &[("VariableName", "i"), ("VariableValue", "1")],
    ));
    steps.push(load("TIPS_1"));
    steps.extend(pair("7", &[("rowOffsetVariable", "row")]));
    steps.push(eject());
    steps.push(when("Loop Until", "i", ">", "#count#"));
    let record = walk(vec![("Top.met", steps)], &[("count", "3")]);
    assert_eq!(record.cycles.len(), 1);
    assert_eq!(
        record.cycles[0].passes.len(),
        1,
        "the body runs once for sure"
    );
    assert_eq!(liquids(&record)[1].unsure, ["row"]);
    let named: Vec<(usize, &str)> = record
        .unresolved
        .iter()
        .map(|u| (u.step, u.command.as_str()))
        .collect();
    assert_eq!(named, [(5, "Dispense(96SV)"), (7, "Loop Until")]);
    assert!(record.unresolved[0]
        .why
        .contains("Run Script at Methods/Top.met step 1"));
}

#[test]
fn arithmetic_is_evaluated_and_nothing_else() {
    assert_eq!(number("2*(3 - 1) + 4"), Some(8.0));
    assert_eq!(number("-1 * 2.5"), Some(-2.5));
    assert_eq!(number("(4 - 1) % 2"), Some(1.0));
    assert_eq!(number("6 / 2"), Some(3.0));
    assert_eq!(
        number("7 / 2"),
        None,
        "whole or fractional division is MethodManager's call"
    );
    assert_eq!(number("Floor(7 / 2)"), None);
    assert_eq!(number("1 2"), None);
}

#[test]
fn a_format_1_manifest_loads_without_the_record() {
    let text = "format = 1\nmethod = \"Methods/A.met\"\n[tree]\nmethods = [\"Methods/A.met\"]\n";
    let old: crate::model::manifest::Manifest = toml::from_str(text).expect("loads");
    assert_eq!((old.format, old.passes), (1, Record::default()));
    assert_eq!(crate::model::manifest::FORMAT, 2);
}

#[test]
fn a_formatted_token_is_filled_or_lost_never_left_raw() {
    let vars: Vars = [("n".to_string(), Value::Known("3".to_string()))].into();
    assert_eq!(fill(&vars, "T_#n,D2#_#n#").as_deref(), Ok("T_03_3"));
    assert_eq!(fill(&vars, "plate #1 of 3").as_deref(), Ok("plate #1 of 3"));
    assert!(
        fill(&vars, "T_#n,F2#").is_err(),
        "a format the walk does not apply"
    );
    assert!(fill(&vars, "T_#made,D2#").is_err());
    let build = |text| {
        let held = [("Expression", text), ("AssignToVariable", "tips")];
        step("String Builder", &held)
    };
    let script = step("Run Script", &[("Filename", "x.cs")]);
    let steps = vec![set("n", "1"), build("TIPS_#n,D1#"), load("tips"), eject()];
    let after = vec![script, build("TIPS_#made,D2#"), load("tips")];
    let record = walk(vec![("Top.met", [steps, after].concat())], &[]);
    let passes: Vec<_> = record.cycles.iter().flat_map(|c| &c.passes).collect();
    assert_eq!(
        (passes[0].tips.as_str(), passes[0].unsure.len()),
        ("TIPS_1", 0)
    );
    assert_eq!(
        (passes[1].tips.as_str(), &passes[1].unsure[..]),
        ("", &["tips".to_string()][..])
    );
    let [lost] = record.unresolved.as_slice() else {
        panic!("{:?}", record.unresolved);
    };
    assert_eq!((lost.step, lost.command.as_str()), (6, "Load Tips(96SV)"));
    assert!(
        lost.why.contains("Run Script at Methods/Top.met step 4"),
        "{}",
        lost.why
    );
}

#[test]
fn a_plate_variable_nobody_set_is_not_read_as_the_plate_beside_it() {
    let held = [
        ("plate", "SOURCE"),
        ("plateVariable", "ghost.plate"),
        ("A01.volume", "5"),
    ];
    let steps = vec![load("TIPS_1"), step("Aspirate(96SV)", &held)];
    let record = walk(vec![("Top.met", steps)], &[]);
    let moved = liquids(&record);
    assert_eq!(
        (moved[0].plate.as_str(), &moved[0].unsure[..]),
        ("", &["plate".to_string()][..])
    );
    let [lost] = record.unresolved.as_slice() else {
        panic!("{:?}", record.unresolved);
    };
    assert_eq!(lost.step, 1);
    assert!(lost.why.contains("ghost.plate"), "{}", lost.why);
}
