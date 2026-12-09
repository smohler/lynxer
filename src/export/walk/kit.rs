//! Hand-built step lists for the walk's tests.
use super::{record, run};
use crate::model::bundle::{Entry, Files};
use crate::model::method::{
    LabwareStack, LabwareStackElem, MM4Method, ParameterDictionary, ParameterItem, SimpleParameter,
    Step, StepSimpleProperty, WorktableResourceMap,
};
use crate::model::pass::{Liquid, Record};

pub(super) fn step(name: &str, with: &[(&str, &str)]) -> Step {
    let simple = |value: &str| SimpleParameter {
        value: value.to_string(),
        param_type: None,
        is_null: false,
    };
    let mut step = Step::default();
    step.properties.simple_properties.push(StepSimpleProperty {
        name: "CommandName".to_string(),
        value: name.to_string(),
    });
    let mut held = ParameterDictionary::default();
    held.items.items = with
        .iter()
        .map(|(k, v)| ParameterItem {
            simple: vec![simple(k), simple(v)],
        })
        .collect();
    step.properties.parameters = Some(held);
    step
}

/// A method of `steps` with a 384-well `DEST`, a single-well `SOURCE` and
/// four tipboxes `TIPS_1`..`TIPS_4` on its deck.
pub(super) fn method(steps: Vec<Step>) -> MM4Method {
    let names = ["DEST", "SOURCE", "TIPS_1", "TIPS_2", "TIPS_3", "TIPS_4"];
    let element = |name: &str| LabwareStackElem {
        name: name.to_string(),
        labware_id: name.split('_').next().unwrap().to_string(),
        ..LabwareStackElem::default()
    };
    let stacks = names.iter().map(|name| LabwareStack {
        location_name: format!("Nest {name}"),
        elements: vec![element(name)],
    });
    let mut method = MM4Method::default();
    method.resource_maps.push(WorktableResourceMap {
        stacks: stacks.collect(),
        ..WorktableResourceMap::default()
    });
    steps.into_iter().for_each(|s| method.add_step(s));
    method
}

/// Walk `methods` (the first is the one exported) over a workspace table.
pub(super) fn walk(methods: Vec<(&str, Vec<Step>)>, table: &[(&str, &str)]) -> Record {
    let paths: Vec<String> = methods
        .iter()
        .map(|(p, _)| format!("Methods/{p}"))
        .collect();
    let entry = |path: &String| Entry {
        path: path.clone(),
        bytes: Vec::new(),
    };
    let files = Files {
        workspace: paths.iter().map(entry).collect(),
        ..Files::default()
    };
    let parsed: Vec<MM4Method> = methods.into_iter().map(|(_, s)| method(s)).collect();
    let table = table.iter().map(|(k, v)| (k.to_string(), v.to_string()));
    let (ops, gaps) = run(&files, &paths, &parsed, table.collect());
    let program = lynx_mir::Program {
        deck: deck(&parsed),
        ops,
        gaps,
        ..lynx_mir::Program::default()
    };
    record(&program)
}

/// Every instance the methods place, as MIR keys them, with a 384-well
/// `dest`, a single-well `source` and 96-tip `tips` definition.
fn deck(methods: &[MM4Method]) -> lynx_mir::Deck {
    let dims = [("dest", (16, 24)), ("source", (1, 1)), ("tips", (8, 12))];
    let maps = methods.iter().flat_map(|m| &m.resource_maps);
    let stacks = maps.flat_map(|r| &r.stacks);
    let placed = stacks.flat_map(|s| s.elements.iter().map(move |e| (s, e)));
    let labware = placed.filter_map(|(s, e)| {
        let id = e.labware_id.to_lowercase();
        let (_, (rows, cols)) = dims.iter().find(|(d, _)| *d == id)?;
        Some(lynx_mir::Labware {
            name: format!("{}@{}", e.name, s.location_name),
            rows: *rows,
            cols: *cols,
            ..lynx_mir::Labware::default()
        })
    });
    lynx_mir::Deck {
        labware: labware.collect(),
        ..lynx_mir::Deck::default()
    }
}

pub(super) fn load(var: &str) -> Step {
    step("Load Tips(96SV)", &[("plateVariable", var)])
}

pub(super) fn eject() -> Step {
    step("Eject Tips(96SV)", &[("plate", "TIPS_1")])
}

/// Aspirate from the reservoir, dispense onto the plate with `at` beside it.
pub(super) fn pair(volume: &str, at: &[(&str, &str)]) -> Vec<Step> {
    let mut dispense = vec![("plate", "DEST"), ("A01.volume", volume)];
    dispense.extend_from_slice(at);
    vec![
        step(
            "Aspirate(96SV)",
            &[("plate", "SOURCE"), ("A01.volume", volume)],
        ),
        step("Dispense(96SV)", &dispense),
    ]
}

pub(super) fn set(var: &str, value: &str) -> Step {
    step(
        "Expression",
        &[("Expression", value), ("AssignToVariable", var)],
    )
}

pub(super) fn when(name: &str, var: &str, op: &str, value: &str) -> Step {
    let held = [
        ("VariableName", var),
        ("Operator", op),
        ("VariableValue", value),
    ];
    step(name, &held)
}

/// Begin Loop over `q` from 1, an If per quadrant setting `row`, `col` and
/// `tips`, then `body`, then Loop Until `q` reaches 5.
pub(super) fn quadrants(body: Vec<Step>) -> Vec<Step> {
    let mut out = vec![step(
        "Begin Loop",
        &[("VariableName", "q"), ("VariableValue", "1")],
    )];
    for (n, (row, col)) in [("0", "0"), ("0", "1"), ("1", "0"), ("1", "1")]
        .iter()
        .enumerate()
    {
        let n = (n + 1).to_string();
        let tips = [("Expression", "TIPS_#q#"), ("AssignToVariable", "tips")];
        out.push(when("If", "q", "==", &n));
        out.extend([
            set("row", row),
            set("col", col),
            step("String Builder", &tips),
        ]);
        out.push(step("End If", &[]));
    }
    out.extend(body);
    out.push(when("Loop Until", "q", "==", "5"));
    out
}

pub(super) const BY_VARIABLE: [(&str, &str); 2] = [
    ("rowOffsetVariable", "row"),
    ("columnOffsetVariable", "col"),
];

pub(super) fn stepped() -> Vec<Step> {
    let mut body = vec![load("tips")];
    body.extend(pair("7", &BY_VARIABLE));
    body.push(eject());
    body
}

/// (tipbox, row, column of the Dispense) of every pass of the only cycle.
pub(super) fn spots(record: &Record) -> Vec<(String, i64, i64)> {
    assert_eq!(record.cycles.len(), 1, "{record:#?}");
    let passes = record.cycles[0].passes.iter();
    passes
        .map(|p| (p.tips.clone(), p.steps[1].row, p.steps[1].column))
        .collect()
}

pub(super) fn four() -> Vec<(String, i64, i64)> {
    let at = [(0, 0), (0, 1), (1, 0), (1, 1)];
    let named = at.iter().enumerate();
    named
        .map(|(n, (r, c))| (format!("TIPS_{}", n + 1), *r, *c))
        .collect()
}

pub(super) fn liquids(record: &Record) -> Vec<&Liquid> {
    let passes = record.cycles.iter().flat_map(|c| &c.passes);
    passes.flat_map(|p| &p.steps).collect()
}
