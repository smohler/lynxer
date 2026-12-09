//! A head step that reads its tipbox, plate or offsets from variables the
//! method sets while it runs (a quadrant loop puts each pass's tipbox and
//! offsets into them), going to a head whose command has no slot for them
//! (VVP96 Load Tips, Eject Tips, Aspirate, Dispense and Mix take fixed
//! values). Export's record of passes says what each pass held at that very
//! step, so the step is written once per set of values the passes used,
//! each naming its own, under Ifs on the variables that tell them apart:
//! `If tips Matches TIPS_3`, the step on TIPS_3, `End If`, `If tips Matches
//! TIPS_4`, ... The loop, its Ifs and its assignments stay as they are. A
//! step a pass ran with a value only the run knew stays and blocks.
use super::build::{item, params, plain, typed};
use super::quadrant::land;
use crate::import::bundle::notice::jumps;
use crate::mock::catalog::command;
use crate::model::head::{Report, Swap};
use crate::model::method::{MM4Method, ParameterItem, Step};
use crate::model::pass::{Pass, Record, Site};
use std::collections::BTreeMap;

/// The variable parameters the record answers for.
const SLOTS: [&str; 3] = ["plateVariable", "rowOffsetVariable", "columnOffsetVariable"];

/// (variable parameter, variable it reads) of one step.
type Reads = Vec<(&'static str, String)>;

/// Write each such step of `methods` (at `paths`) per set of values;
/// `table` holds the workspace variables, which the step rewrite fixes.
pub(super) fn dispatch(
    record: &Record,
    (paths, methods): (&[String], &mut [MM4Method]),
    swap: &Swap,
    table: &BTreeMap<String, String>,
    report: &mut Report,
) {
    for (path, method) in paths.iter().zip(methods.iter_mut()) {
        let (mut out, mut lands, mut changed) = (Vec::new(), Vec::new(), false);
        for (n, step) in method.steps().iter().enumerate() {
            lands.push(out.len());
            let site = Site {
                method: path.clone(),
                step: n,
            };
            let reads = reads(step, swap, table);
            match values(record, &site, &reads).filter(|_| !reads.is_empty()) {
                Some(sets) => {
                    out.extend(written(step, &reads, &sets));
                    changed = true;
                    report
                        .notes
                        .push(note(&site, step, &reads, swap, sets.len()));
                }
                None => out.push(step.clone()),
            }
        }
        if changed {
            let end = out.len();
            jumps(&mut out, |_, target| *lands.get(target).unwrap_or(&end));
            *method.steps_mut() = out;
        }
    }
}

/// The variables a step of the old head reads that the destination's
/// command has no slot for and the table does not fix.
fn reads(step: &Step, swap: &Swap, table: &BTreeMap<String, String>) -> Reads {
    let name = step.command_name().unwrap_or_default();
    let Some(base) = name.strip_suffix(&format!("({})", swap.from)) else {
        return Vec::new();
    };
    let Some(target) = command(&format!("{base}({})", swap.to)) else {
        return Vec::new();
    };
    let has = |key: &str| target.params.iter().any(|p| p.name == key);
    let held = params(step);
    let read = |slot: &&'static str| -> Option<(&'static str, String)> {
        let slot: &'static str = slot;
        let var = held.iter().find(|(k, _)| k == slot)?.1.value.clone();
        let literal = slot.trim_end_matches("Variable");
        // A literal offset is carried over whatever the catalog lists
        // (`value::offsets`); a plate needs a slot.
        let lands = slot != "plateVariable" || has(literal);
        let open = !var.is_empty() && !table.contains_key(&var) && !has(slot) && lands;
        open.then_some((slot, var))
    };
    SLOTS.iter().filter_map(read).collect()
}

/// The values each pass ran `site` with, one per read, every distinct set
/// once in the order the passes ran; `None` when a pass ran it with a
/// value only the run knew, or no pass ran it.
fn values(record: &Record, site: &Site, reads: &Reads) -> Option<Vec<Vec<String>>> {
    let mut out: Vec<Vec<String>> = Vec::new();
    for pass in record.cycles.iter().flat_map(|c| &c.passes) {
        let Some(set) = held(pass, site, reads) else {
            continue;
        };
        let set = set?;
        if !out.contains(&set) {
            out.push(set);
        }
    }
    (!out.is_empty()).then_some(out)
}

/// What `pass` held at `site` for each read: `None` when the pass did not
/// run the step, `Some(None)` when it did with a value the run alone knew.
fn held(pass: &Pass, site: &Site, reads: &Reads) -> Option<Option<Vec<String>>> {
    let tips = pass.load.as_ref() == Some(site) || pass.eject.as_ref() == Some(site);
    if tips {
        let known = !pass.tips.is_empty() && !pass.unsure.iter().any(|u| u == "tips");
        let one = reads.iter().all(|(slot, _)| *slot == "plateVariable");
        return Some((known && one).then(|| vec![pass.tips.clone(); reads.len()]));
    }
    let liquid = pass
        .steps
        .iter()
        .find(|l| l.method == site.method && l.step == site.step)?;
    let unsure = |what: &str| liquid.unsure.iter().any(|u| u == what);
    let value = |slot: &str| match slot {
        "plateVariable" => (!unsure("plate")).then(|| liquid.plate.clone()),
        "rowOffsetVariable" => (!unsure("row")).then(|| liquid.row.to_string()),
        _ => (!unsure("column")).then(|| liquid.column.to_string()),
    };
    Some(reads.iter().map(|(slot, _)| value(slot)).collect())
}

/// `step` once per set of values, each under Ifs on the variables whose
/// value tells the sets apart (one set needs none).
fn written(step: &Step, reads: &Reads, sets: &[Vec<String>]) -> Vec<Step> {
    let fixed = |set: &[String]| {
        let mut held = step.clone();
        let literal = |key: &str| value(step, key).parse::<u8>().unwrap_or(0);
        let mut at = (literal("rowOffset"), literal("columnOffset"));
        let mut lands = false;
        for ((slot, _), value) in reads.iter().zip(set) {
            let n = value.parse::<u8>().unwrap_or(0);
            match *slot {
                "plateVariable" => plate(&mut held, value),
                "rowOffsetVariable" => (at.0, lands) = (n, true),
                _ => (at.1, lands) = (n, true),
            }
        }
        if lands {
            land(&mut held, Some(at));
        }
        held
    };
    let varies = |i: usize| sets.iter().any(|s| s[i] != sets[0][i]);
    let mut out = Vec::new();
    for set in sets {
        let guards: Vec<(&str, &str)> = (0..reads.len())
            .filter(|i| sets.len() > 1 && varies(*i))
            .map(|i| (reads[i].1.as_str(), set[i].as_str()))
            .collect();
        out.extend(guards.iter().map(|(var, value)| when(step, var, value)));
        out.push(fixed(set));
        out.extend(
            guards
                .iter()
                .filter_map(|_| command("End If").map(|c| plain(step, c, &[]))),
        );
    }
    out
}

/// `If var Matches value`.
fn when(like: &Step, var: &str, value: &str) -> Step {
    let pairs = [
        ("VariableName", var),
        ("VariableValue", value),
        ("Operator", "Matches"),
        ("UseValueVariable", "False"),
    ];
    let cmd = command("If").expect("the catalog has If");
    plain(like, cmd, &pairs)
}

fn value(step: &Step, key: &str) -> String {
    let held = params(step).into_iter().find(|(k, _)| k == key);
    held.map(|(_, v)| v.value.clone()).unwrap_or_default()
}

/// `step` naming the fixed `plate`, its plate variable left empty; a step
/// that only had the variable gets the plate right before it.
fn plate(step: &mut Step, name: &str) {
    let Some(dict) = step.properties.parameters.as_mut() else {
        return;
    };
    let items = &mut dict.items.items;
    let key = |i: &ParameterItem, k: &str| i.simple.first().is_some_and(|s| s.value == k);
    match items.iter().position(|i| key(i, "plate")) {
        Some(at) => items[at].simple[1].value = name.to_string(),
        None => {
            let at = items
                .iter()
                .position(|i| key(i, "plateVariable"))
                .unwrap_or(0);
            items.insert(at, item("plate", typed(STRING, name)));
        }
    }
    for held in items.iter_mut().filter(|i| key(i, "plateVariable")) {
        held.simple[1].value.clear();
    }
}

const STRING: &str = "System.String, mscorlib";

fn note(site: &Site, step: &Step, reads: &Reads, swap: &Swap, sets: usize) -> String {
    let vars: Vec<&str> = reads.iter().map(|(_, v)| v.as_str()).collect();
    format!(
        "{} step {}: {} reads {} while the method runs, which a {} step cannot; it is written once for each of the {sets} values the passes used, chosen by an If on the variable",
        site.method.trim_start_matches("Methods/"),
        site.step,
        step.command_name().unwrap_or_default(),
        vars.join(", "),
        swap.to
    )
}
