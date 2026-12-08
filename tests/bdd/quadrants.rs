//! Steps about `--with quadrants=` (mock.feature): how a 96-channel head
//! writes its four passes on a 384-well plate, and that they are four.
use crate::binding::params;
use crate::stamps::{stamps, wells};
use crate::LynxerWorld;
use cucumber::then;
use lynxer::model::method::{MM4Method, Step};
use std::collections::BTreeSet;

const QUADRANTS: [(i64, i64); 4] = [(0, 0), (0, 1), (1, 0), (1, 1)];

fn base(step: &Step) -> String {
    let name = step.command_name().unwrap_or_default();
    name.split('(').next().unwrap_or_default().to_string()
}

fn value(step: &Step, key: &str) -> Option<String> {
    let found = params(step).into_iter().find(|(n, _)| n == key);
    found.map(|(_, v)| v).filter(|v| !v.is_empty())
}

/// Indexes of the steps named `name`.
fn at(method: &MM4Method, name: &str) -> Vec<usize> {
    let steps = method.steps().iter().enumerate();
    steps
        .filter(|(_, s)| base(s) == name)
        .map(|(i, _)| i)
        .collect()
}

/// The steps between the quadrant loop's Begin Loop and Loop Until.
fn looped(method: &MM4Method) -> &[Step] {
    let begin = *at(method, "Begin Loop").first().expect("a Begin Loop");
    let until = *at(method, "Loop Until").last().expect("a Loop Until");
    &method.steps()[begin + 1..until]
}

#[then(
    regex = r#"^every stamp under "([^"]+)" writes its quadrant passes (one-after-other|looped|loop-around-sub)$"#
)]
fn written(world: &mut LynxerWorld, inst: String, how: String) {
    let dir = world.path(&inst).join("Methods");
    for stamp in stamps(world, &inst).1 {
        let (m, path) = (&stamp.method, stamp.path.display());
        let loads = at(m, "Load Tips").len();
        let literal = at(m, "Dispense").iter().all(|&i| {
            let step = &m.steps()[i];
            value(step, "rowOffset").is_some() && value(step, "rowOffsetVariable").is_none()
        });
        match how.as_str() {
            "one-after-other" => {
                assert_eq!(loads, 4, "{path}");
                assert!(at(m, "Begin Loop").is_empty() && literal, "{path}");
            }
            "looped" => {
                let inside = looped(m);
                let count = |name: &str| inside.iter().filter(|s| base(s) == name).count();
                assert_eq!((loads, count("Load Tips")), (1, 1), "{path}");
                let dispense = inside
                    .iter()
                    .find(|s| base(s) == "Dispense")
                    .expect("dispense");
                assert!(value(dispense, "rowOffsetVariable").is_some(), "{path}");
                assert!(value(dispense, "rowOffset").is_none(), "{path}");
            }
            _ => {
                assert_eq!(loads, 0, "{path}: the caller loads tips");
                let call = looped(m).iter().find(|s| base(s) == "Run Sub");
                let file = value(call.expect("a Run Sub in the loop"), "Filename").unwrap();
                let pass = MM4Method::from_file(dir.join(file.replace('\\', "/"))).unwrap();
                assert_eq!(at(&pass, "Load Tips").len(), 1, "{path}: {file}");
            }
        }
    }
}

#[then(
    regex = r#"^the passes of every stamp under "([^"]+)" land at row and column offsets 0 0, 0 1, 1 0 and 1 1 on every 384-well plate and move one volume$"#
)]
fn lands(world: &mut LynxerWorld, inst: String) {
    let (data, stamps) = stamps(world, &inst);
    for stamp in &stamps {
        let path = stamp.path.display();
        let mut volumes = BTreeSet::new();
        let mut wide = 0;
        assert_eq!(stamp.cycles.len(), 4, "{path}: a pass per quadrant");
        for (cycle, quadrant) in stamp.cycles.iter().zip(QUADRANTS) {
            for m in &cycle.moves {
                volumes.extend(m.volumes.iter().cloned());
                if wells(&data, stamp, &m.plate) == 384 {
                    wide += 1;
                    assert_eq!((m.row, m.column), quadrant, "{path}: {m:?}");
                }
            }
        }
        assert!(wide >= 4, "{path}: no step on a 384-well plate");
        assert_eq!(volumes.len(), 1, "{path}: volumes {volumes:?}");
    }
}

#[then(
    regex = r#"^no step of a stamp under "([^"]+)" on a single-well reservoir carries a row or column offset$"#
)]
fn reservoir_plain(world: &mut LynxerWorld, inst: String) {
    let (data, stamps) = stamps(world, &inst);
    for stamp in &stamps {
        for m in stamp.cycles.iter().flat_map(|c| &c.moves) {
            let single = wells(&data, stamp, &m.plate) == 1;
            assert!(!(single && m.offset), "{}: {m:?}", stamp.path.display());
        }
    }
}

/// (counter, per If on it: the value compared and the variables assigned).
fn ladder(method: &MM4Method) -> (String, Vec<(String, BTreeSet<String>)>) {
    let begin = &method.steps()[*at(method, "Begin Loop").first().expect("a Begin Loop")];
    let counter = value(begin, "VariableName").expect("a counter");
    let mut rungs: Vec<(String, BTreeSet<String>)> = Vec::new();
    let mut open = false;
    for step in looped(method) {
        match base(step).as_str() {
            "If" if value(step, "VariableName").as_ref() == Some(&counter) => {
                rungs.push((value(step, "VariableValue").unwrap(), BTreeSet::new()));
                open = true;
            }
            "End If" => open = false,
            "Expression" | "String Builder" if open => {
                let var = value(step, "AssignToVariable").unwrap();
                rungs.last_mut().unwrap().1.insert(var);
            }
            _ => {}
        }
    }
    (counter, rungs)
}

#[then(
    regex = r#"^every stamp under "([^"]+)" has 4 If steps on the counter of its Begin Loop, comparing it to 1, 2, 3 and 4$"#
)]
fn rungs(world: &mut LynxerWorld, inst: String) {
    for stamp in stamps(world, &inst).1 {
        let method = &stamp.method;
        let begin = &method.steps()[at(method, "Begin Loop")[0]];
        assert_eq!(value(begin, "VariableValue").as_deref(), Some("1"));
        let compared: Vec<String> = ladder(method).1.into_iter().map(|r| r.0).collect();
        assert_eq!(compared, ["1", "2", "3", "4"], "{}", stamp.path.display());
    }
}

#[then(
    regex = r#"^the Loop Until of every stamp under "([^"]+)" steps that counter by 1 until it is 5$"#
)]
fn until(world: &mut LynxerWorld, inst: String) {
    for stamp in stamps(world, &inst).1 {
        let method = &stamp.method;
        let step = &method.steps()[*at(method, "Loop Until").last().unwrap()];
        let got = ["VariableName", "VariableValue", "StepSize", "Operator"].map(|k| value(step, k));
        let counter = ladder(method).0;
        let want = [counter.as_str(), "5", "1", "=="].map(|v| Some(v.to_string()));
        assert_eq!(got, want, "{}", stamp.path.display());
    }
}

#[then(
    regex = r#"^the Load Tips and Eject Tips of every stamp under "([^"]+)" read their tipbox from a variable every one of those Ifs assigns$"#
)]
fn tips_stepped(world: &mut LynxerWorld, inst: String) {
    for stamp in stamps(world, &inst).1 {
        let method = &stamp.method;
        let rungs = ladder(method).1;
        for name in ["Load Tips", "Eject Tips"] {
            let step = &method.steps()[at(method, name)[0]];
            let var = value(step, "plateVariable").unwrap_or_else(|| panic!("{name}: no variable"));
            assert!(
                rungs.iter().all(|(_, set)| set.contains(&var)),
                "{name}: {var}"
            );
        }
    }
}
