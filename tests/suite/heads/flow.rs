//! What a rewritten method must keep of the flow around its head steps
//! (tests/features/import/heads.feature): a Dispense that empties its tips
//! names one amount only when no loop or If changes what the tips hold,
//! and a Go To Step still names its step when tool commands go or come.
use super::quadrants::{change, name, value};
use super::room::{jump, logic};
use super::tips::wrote;
use super::{index, pair, planned, stamped};
use lynxer::model::method::MM4Method;

/// Put `open` before the first Aspirate(384SV) of the stamp and `close`
/// after its first `last` step.
fn around(path: &std::path::Path, open: &str, close: &str, last: &str) {
    let (open, close) = (logic(open), logic(close));
    change(path, |method| {
        let steps = method.steps_mut();
        let first = index(steps, "Aspirate(384SV)");
        steps.insert(index(steps, last) + 1, close);
        steps.insert(first, open);
    });
}

#[test]
fn liquid_taken_up_in_a_loop_or_an_if_is_no_one_amount_to_dispense() {
    let blocks = [("Begin Loop", "Loop Until"), ("If", "End If")];
    for (open, close) in blocks {
        let (out, method) = stamped(80, "plates=384,", "384SV", "96SV");
        around(&method, open, close, "Aspirate(384SV)");
        let found = planned(&out, &method).blocking;
        assert_eq!(found.len(), 1, "{open}: {found:?}");
        assert!(found[0].contains("empties its tips"), "{found:?}");
        assert!(found[0].contains("in a loop or If"), "{found:?}");
    }
}

/// A loop that takes up and empties in every turn leaves the tips as it
/// found them: each turn dispenses what it aspirated.
#[test]
fn a_loop_around_aspirate_and_dispense_names_one_turn() {
    let (out, method) = stamped(80, "plates=384,", "384SV", "96SV");
    let before = MM4Method::from_file(&method).unwrap();
    let aspirate = &before.steps()[index(before.steps(), "Aspirate(384SV)")];
    let taken = value(aspirate, "A01.volume");
    around(&method, "Begin Loop", "Loop Until", "Dispense(384SV)");
    let install = planned(&out, &method);
    assert_eq!(install.blocking, Vec::<String>::new());
    let after = wrote(&install, "01.met");
    let poured = after.steps().iter().filter(|s| name(s) == "Dispense(96SV)");
    let poured: Vec<Option<String>> = poured.map(|s| value(s, "A01.volume")).collect();
    assert_eq!(poured, vec![taken; 4]);
}

/// The step every Go To Step of a method names, by command.
fn targets(method: &MM4Method) -> Vec<String> {
    let steps = method.steps();
    let jumps = steps.iter().filter(|s| name(s) == "Go To Step");
    let at = jumps.map(|s| value(s, "TargetStep").unwrap().parse::<usize>().unwrap());
    at.map(|n| steps.get(n).map_or("past the end".to_string(), name))
        .collect()
}

#[test]
fn a_go_to_step_keeps_its_target_when_tool_commands_are_dropped() {
    for to in ["96SV", "VVP96"] {
        let (out, method) = stamped(80, "plates=384,", "384SV", to);
        change(&method, |method| {
            let steps = method.steps_mut();
            let sub = index(steps, "Run Sub");
            assert!(
                sub > index(steps, "Load Tool(384SV)"),
                "a tool command first"
            );
            steps.push(jump(sub));
        });
        let install = planned(&out, &method);
        assert_eq!(install.blocking, Vec::<String>::new(), "{to}");
        assert_eq!(targets(&wrote(&install, "01.met")), ["Run Sub"], "{to}");
    }
}

/// A jump from outside the head steps to their first passes the Load Tool
/// put before it; one from among them does not load the tool again.
#[test]
fn a_go_to_step_keeps_its_target_when_tool_commands_are_put_in() {
    let (out, method) = pair("VVP96", "96SV");
    let mut first = String::new();
    change(&method, |method| {
        let steps = method.steps_mut();
        let head = steps.iter().position(|s| name(s).ends_with("(VVP96)"));
        let head = head.expect("a head step");
        first = name(&steps[head]).replace("VVP96", "96SV");
        steps.push(jump(head));
        steps.insert(head + 1, jump(head));
    });
    let install = planned(&out, &method);
    assert_eq!(install.blocking, Vec::<String>::new());
    let after = wrote(&install, "01.met");
    assert_eq!(targets(&after), [first.as_str(), "Load Tool(96SV)"]);
}
