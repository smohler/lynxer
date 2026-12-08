//! 384SV work going down to a 96-channel head
//! (tests/features/import/heads.feature, "Quadrants"): each tip cycle is
//! written four times, a quadrant each, with fresh tips from a tipbox on a
//! nest of its own; work that does not split into quadrants blocks.
use super::tips::wrote;
use super::{index, planned, stamped};
use lynxer::model::method::{MM4Method, Step};
use std::collections::BTreeSet;
use std::path::Path;

const QUADRANTS: [(&str, &str); 4] = [("0", "0"), ("0", "1"), ("1", "0"), ("1", "1")];

/// (name, value) of every parameter of a step, in order.
pub(super) fn held(step: &Step) -> Vec<(String, String)> {
    let items = step.properties.parameters.iter();
    let items = items.flat_map(|p| &p.items.items);
    items
        .map(|i| (i.simple[0].value.clone(), i.simple[1].value.clone()))
        .collect()
}

pub(super) fn value(step: &Step, key: &str) -> Option<String> {
    held(step).into_iter().find(|(k, _)| k == key).map(|p| p.1)
}

pub(super) fn name(step: &Step) -> String {
    step.command_name().unwrap_or_default()
}

/// Per tip cycle: the tipbox it loads from, then (verb, plate, row offset,
/// column offset) of each liquid step.
type Cycle = (
    String,
    Vec<(String, String, Option<String>, Option<String>)>,
);

pub(super) fn cycles(method: &MM4Method) -> Vec<Cycle> {
    let mut out: Vec<Cycle> = Vec::new();
    for step in method.steps() {
        let name = name(step);
        let verb = name.split('(').next().unwrap().to_string();
        let plate = value(step, "plate").unwrap_or_default();
        match verb.as_str() {
            "Load Tips" => out.push((plate, Vec::new())),
            "Aspirate" | "Dispense" | "Mix" => {
                let (row, column) = (value(step, "rowOffset"), value(step, "columnOffset"));
                out.last_mut().unwrap().1.push((verb, plate, row, column));
            }
            _ => {}
        }
    }
    out
}

/// What MethodManager needs of any method: no parameter named twice in a
/// step, and a file that reads back as it was written.
fn sound(method: &MM4Method) {
    for (n, step) in method.steps().iter().enumerate() {
        let keys: Vec<String> = held(step).into_iter().map(|p| p.0).collect();
        let once: BTreeSet<&String> = keys.iter().collect();
        assert_eq!(once.len(), keys.len(), "step {n} {}: {keys:?}", name(step));
    }
    let back = MM4Method::from_str(method.to_xml_string()).unwrap();
    assert_eq!(&back, method);
}

/// The nest each instance of the method sits on, and its labware.
pub(super) fn nest(method: &MM4Method, instance: &str) -> (String, String) {
    let stacks = method.resource_maps.iter().flat_map(|m| &m.stacks);
    let mut on = stacks.filter(|s| s.elements.iter().any(|e| e.name == instance));
    let stack = on
        .next()
        .unwrap_or_else(|| panic!("{instance} is not placed"));
    let elem = stack.elements.iter().find(|e| e.name == instance).unwrap();
    (stack.location_name.clone(), elem.labware_name.clone())
}

/// Every tip cycle of a written method lands on its quadrant, with tips
/// from a 96-tip box on a nest of its own.
fn lands(after: &MM4Method, to: &str) {
    sound(after);
    let heads = after.steps().iter().map(name).filter(|n| n.ends_with(')'));
    let other: Vec<String> = heads.filter(|n| !n.ends_with(&format!("({to})"))).collect();
    assert_eq!(other, Vec::<String>::new(), "{to}");
    let passes = cycles(after);
    assert_eq!(passes.len() % 4, 0, "{to}");
    for (n, (_, liquid)) in passes.iter().enumerate() {
        let (row, column) = QUADRANTS[n % 4];
        let want = (Some(row.to_string()), Some(column.to_string()));
        assert!(!liquid.is_empty(), "{to}");
        for step in liquid {
            assert_eq!((step.2.clone(), step.3.clone()), want, "{to} {step:?}");
        }
    }
    let nests: BTreeSet<String> = passes.iter().map(|c| nest(after, &c.0).0).collect();
    assert_eq!(nests.len(), passes.len(), "{to}: a nest per tipbox");
    let boxes: BTreeSet<String> = passes.iter().map(|c| nest(after, &c.0).1).collect();
    assert!(boxes.iter().all(|b| b.contains("-96-")), "{to}: {boxes:?}");
}

#[test]
fn every_tip_cycle_is_written_once_per_quadrant() {
    for to in ["96SV", "VVP96"] {
        let (out, method) = stamped(80, "plates=384,", "384SV", to);
        let before = cycles(&MM4Method::from_file(&method).unwrap());
        let install = planned(&out, &method);
        assert_eq!(install.blocking, Vec::<String>::new(), "{to}");
        lands(&wrote(&install, "01.met"), to);
        lands(&wrote(&install, "02.met"), to);
        let after = cycles(&wrote(&install, "01.met"));
        assert_eq!(after.len(), before.len() * 4, "{to}");
        let verbs = |c: &Cycle| {
            c.1.iter()
                .map(|s| (s.0.clone(), s.1.clone()))
                .collect::<Vec<_>>()
        };
        assert!(after.iter().all(|c| verbs(c) == verbs(&before[0])), "{to}");
        let told = install.decisions.iter().map(|d| d.prompt().clone());
        let asked: Vec<String> = told.filter(|p| p.starts_with("Translate")).collect();
        assert_eq!(asked.len(), 1, "{to}: {asked:?}");
        let start = format!("Translate 384SV to {to}: ");
        assert!(asked[0].starts_with(&start), "{asked:?}");
    }
}

#[test]
fn the_tool_commands_name_the_destination_tool() {
    let (out, method) = stamped(80, "plates=384,", "384SV", "96SV");
    let after = wrote(&planned(&out, &method), "01.met");
    let steps = after.steps();
    for command in ["Load Tool(96SV)", "Unload Tool(96SV)"] {
        let tool = value(&steps[index(steps, command)], "selectedTool");
        assert_eq!(tool.as_deref(), Some("96SV"), "{command}");
    }
    let opening = value(&steps[0], "Comment").unwrap();
    let start = "lynxer:revalidate:: 384SV steps rewritten for 96SV";
    assert!(opening.starts_with(start), "{opening}");
}

/// Rewrite MK100's stamp, steps and resource maps.
pub(super) fn change(path: &Path, change: impl FnOnce(&mut MM4Method)) {
    let mut method = MM4Method::from_file(path).unwrap();
    change(&mut method);
    std::fs::write(path, format!("\u{feff}{}", method.to_xml_string())).unwrap();
}

/// An instance the method places whose labware name holds `like`.
fn instance(method: &MM4Method, like: &str) -> String {
    let stacks = method.resource_maps.iter().flat_map(|m| &m.stacks);
    let mut elems = stacks.flat_map(|s| &s.elements);
    let found = elems.find(|e| e.labware_name.contains(like));
    found
        .unwrap_or_else(|| panic!("no {like} placed"))
        .name
        .clone()
}

/// Have the first `command` step of the stamp work on labware like `like`.
fn onto(path: &Path, command: &str, like: &str) {
    change(path, |method| {
        let plate = instance(method, like);
        let at = index(method.steps(), command);
        super::set(&mut method.steps_mut()[at], "plate", &plate);
    });
}

#[test]
fn a_step_on_a_single_well_reservoir_takes_no_offset() {
    for to in ["96SV", "VVP96"] {
        // Without `plates=` the deck also holds reservoirs and 96-well plates.
        let (out, method) = stamped(80, "", "384SV", to);
        onto(&method, "Aspirate(384SV)", "RES1");
        let install = planned(&out, &method);
        assert_eq!(install.blocking, Vec::<String>::new(), "{to}");
        let after = wrote(&install, "01.met");
        sound(&after);
        let passes = cycles(&after);
        assert_eq!(passes.len(), 4, "{to}");
        for (n, (_, liquid)) in passes.iter().enumerate() {
            let (row, column) = QUADRANTS[n];
            for (verb, _, r, c) in liquid {
                let want = (verb != "Aspirate").then(|| (row.to_string(), column.to_string()));
                assert_eq!(r.clone().zip(c.clone()), want, "{to} pass {n} {verb}");
            }
        }
        let aspirates = after
            .steps()
            .iter()
            .filter(|s| name(s).starts_with("Aspirate("));
        for step in aspirates {
            let offsets = held(step).into_iter().filter(|(k, _)| k.contains("Offset"));
            let offsets: Vec<_> = offsets
                .filter(|(k, _)| !k.starts_with(['x', 'y']))
                .collect();
            assert_eq!(offsets, Vec::new(), "{to}");
        }
    }
}

#[test]
fn four_tips_to_a_well_of_a_96_well_plate_block() {
    let (out, method) = stamped(80, "", "384SV", "96SV");
    onto(&method, "Dispense(384SV)", "96");
    let found = planned(&out, &method).blocking;
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(
        found[0].contains("a 96-well plate, four 384SV tips to a well"),
        "{found:?}"
    );
    let at = index(
        MM4Method::from_file(&method).unwrap().steps(),
        "Dispense(384SV)",
    );
    let step = format!("Stamp 384SV 01.met step {at}: Dispense(384SV)");
    assert!(found[0].starts_with(&step), "{found:?}");
}
