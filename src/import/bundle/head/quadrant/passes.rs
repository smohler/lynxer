//! Each tip cycle written once per quadrant, after its steps were rewritten
//! for the 96-channel head.
use super::{labware, Table, LIQUID, QUADRANTS, WIDE};
use crate::import::bundle::head::build::{item, params, typed};
use crate::import::bundle::head::tool::depths;
use crate::import::bundle::notice::jumps;
use crate::model::head::Quadrants;
use crate::model::method::Step;

const INT: &str = "System.Int32, mscorlib";
const OFFSETS: [&str; 4] = [
    "rowOffset",
    "rowOffsetVariable",
    "columnOffset",
    "columnOffsetVariable",
];

/// Why a `from` step cannot be written once per quadrant: only work on a
/// 384-well plate or a single-well reservoir splits into four passes that
/// leave every well as the 384SV left it.
pub(in crate::import::bundle::head) fn check(
    step: &Step,
    at: &str,
    from: &str,
    quads: &Quadrants,
    table: &Table,
) -> Result<(), String> {
    let name = step.command_name().unwrap_or_default();
    let base = name.strip_suffix(&format!("({from})")).unwrap_or_default();
    let held = labware(step, quads, table);
    let own = "each quadrant pass needs a tipbox of its own";
    let lost = "only known when the method runs";
    match (base, held) {
        ("Load Tips", Some(tips)) if quads.tips.contains_key(&tips) => Ok(()),
        ("Load Tips", Some(tips)) => Err(format!(
            "{at}: {name} loads tips from '{tips}', which the method places on no nest; {own}"
        )),
        ("Load Tips", None) => Err(format!(
            "{at}: {name} reads its tipbox from a variable {lost}; {own}"
        )),
        (verb, None) if LIQUID.contains(&verb) => Err(format!(
            "{at}: {name} reads its plate from a variable {lost}; lynxer cannot tell which wells a quadrant pass reaches"
        )),
        (verb, Some(plate)) if LIQUID.contains(&verb) => {
            let wells = quads.wells.get(&plate).copied();
            format(step, wells).map_err(|why| format!("{at}: {name} works on '{plate}', {why}"))
        }
        _ => Ok(()),
    }
}

/// Whether a liquid step on labware of `wells` rows and columns splits
/// into quadrant passes.
fn format(step: &Step, wells: Option<(u32, u32)>) -> Result<(), String> {
    let held = params(step);
    let moved = held.iter().any(|(key, value)| {
        let literal = !matches!(value.value.trim(), "" | "0");
        let variable = key.ends_with("Variable") && !value.value.is_empty();
        OFFSETS.contains(&key.as_str()) && (literal || variable)
    });
    match wells {
        Some(WIDE) if moved => Err(
            "a 384-well plate, with a row or column offset of its own; a quadrant pass sets both"
                .to_string(),
        ),
        Some(WIDE) | Some((1, 1)) => Ok(()),
        Some((8, 12)) => Err(
            "a 96-well plate, four 384SV tips to a well; a 96-channel head has one tip to a well"
                .to_string(),
        ),
        Some((rows, cols)) => Err(format!(
            "labware of {rows}x{cols} wells; lynxer writes quadrant passes for 384-well plates and single-well reservoirs only"
        )),
        None => Err("which the bundle does not define".to_string()),
    }
}

/// Every tip cycle loads and ejects in the same loop or If, so that it
/// can be written again as a whole.
pub(super) fn level(steps: &[Step], label: &str, cycles: &[(usize, usize)]) -> Result<(), String> {
    let depths = depths(steps);
    for &(first, last) in cycles {
        let floor = depths[first];
        if depths[last] != floor || depths[first..=last].iter().any(|d| *d < floor) {
            return Err(format!(
                "{label} step {last}: tips are loaded in one loop or If and ejected in another; lynxer cannot write that tip cycle once per quadrant"
            ));
        }
    }
    Ok(())
}

/// Write every tip cycle (`cycles`, as `simple::own_tips` found them) four
/// times, a quadrant each; the steps added. A Go To Step keeps its target:
/// inside its own pass when both sit in one cycle, else the first pass.
pub(in crate::import::bundle::head) fn passes(
    steps: &mut Vec<Step>,
    label: &str,
    cycles: &[(usize, usize)],
    quads: &Quadrants,
    table: &Table,
) -> Result<usize, String> {
    level(steps, label, cycles)?;
    let (mut out, mut from) = (Vec::new(), Vec::new());
    let mut at = 0;
    for &(first, last) in cycles {
        out.extend(steps[at..first].iter().cloned());
        from.extend((at..first).map(|n| (n, 0)));
        for pass in 0..QUADRANTS.len() {
            let written = steps[first..=last].iter();
            out.extend(written.map(|s| quadrant(s, pass, quads, table)));
            from.extend((first..=last).map(|n| (n, pass)));
        }
        at = last + 1;
    }
    out.extend(steps[at..].iter().cloned());
    from.extend((at..steps.len()).map(|n| (n, 0)));
    let added = out.len() - steps.len();
    jumps(&mut out, |here, target| {
        let (jump, pass) = from[here];
        let cycle = cycles.iter().find(|(a, b)| (*a..=*b).contains(&jump));
        let inside = cycle.is_some_and(|(a, b)| (*a..=*b).contains(&target));
        let pass = if inside { pass } else { 0 };
        let found = from.iter().position(|at| *at == (target, pass));
        found.unwrap_or(target + added)
    });
    *steps = out;
    Ok(added)
}

/// One step of a tip cycle as pass `pass` runs it.
fn quadrant(step: &Step, pass: usize, quads: &Quadrants, table: &Table) -> Step {
    let mut step = step.clone();
    let name = step.command_name().unwrap_or_default();
    let base = name.split('(').next().unwrap_or_default();
    let held = labware(&step, quads, table);
    match base {
        "Load Tips" | "Eject Tips" => {
            let more = held.and_then(|tips| quads.tips.get(&tips));
            if let Some(tips) = more.filter(|_| pass > 0) {
                retip(&mut step, &tips[pass - 1], |held| {
                    quads.tips.contains_key(held)
                });
            }
        }
        verb if LIQUID.contains(&verb) => {
            let wide = held.and_then(|plate| quads.wells.get(&plate)) == Some(&WIDE);
            land(&mut step, wide.then_some(QUADRANTS[pass]));
        }
        _ => {}
    }
    step
}

/// Have a tip step name the tipbox `tips`. One whose plate variable holds
/// an instance (`placed`) names the new one there; one that read its
/// tipbox from a variable names the tipbox itself, as a plate picked from
/// the worktable.
pub(super) fn retip(step: &mut Step, tips: &str, placed: impl Fn(&str) -> bool) {
    let Some(dict) = step.properties.parameters.as_mut() else {
        return;
    };
    let items = &mut dict.items.items;
    let at = |key: &str| items.iter().position(|i| i.simple[0].value == key);
    let variable = at("plateVariable").filter(|v| !items[*v].simple[1].value.is_empty());
    match (variable, at("plate")) {
        (Some(v), _) if placed(&items[v].simple[1].value) => {
            items[v].simple[1].value = tips.to_string();
        }
        (Some(v), Some(p)) => {
            items[v].simple[1].value.clear();
            items[p].simple[1].value = tips.to_string();
        }
        (Some(v), None) => {
            items[v].simple[0].value = "plate".to_string();
            items[v].simple[1].value = tips.to_string();
        }
        (None, Some(p)) => items[p].simple[1].value = tips.to_string(),
        (None, None) => {}
    }
}

/// Leave a liquid step with exactly the literal row and column offset of
/// `at`, right after its plate as the fleet writes them; with none on a
/// single-well reservoir.
pub(in crate::import::bundle::head) fn land(step: &mut Step, at: Option<(u8, u8)>) {
    let Some(dict) = step.properties.parameters.as_mut() else {
        return;
    };
    let items = &mut dict.items.items;
    items.retain(|i| !OFFSETS.contains(&i.simple[0].value.as_str()));
    let Some((row, column)) = at else {
        return;
    };
    let plate = items
        .iter()
        .rposition(|i| matches!(i.simple[0].value.as_str(), "plate" | "plateVariable"));
    let after = plate.map_or(items.len(), |at| at + 1);
    let new = [("rowOffset", row), ("columnOffset", column)];
    let new = new.map(|(key, value)| item(key, typed(INT, &value.to_string())));
    items.splice(after..after, new);
}
