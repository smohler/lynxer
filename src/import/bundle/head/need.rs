//! What the bundle's methods ask of the tips they load: per nest holding a
//! tipbox, the largest volume a channel carries between a Load Tips from it
//! and the Eject Tips, a liquid step's volume plus its air gaps.
use super::build::params;
use super::simple::cycles;
use crate::model::head::Spot;
use crate::model::method::{MM4Method, SimpleParameter, Step};
use std::collections::{BTreeMap, BTreeSet};

/// What a channel's tip holds during one liquid step.
const PARTS: [&str; 3] = ["volume", "leadingAirGap", "trailingAirGap"];
/// The commands that move liquid with the tips a head holds.
pub(super) const LIQUID: [&str; 3] = ["Aspirate", "Dispense", "Mix"];

/// Table variables no method assigns, with their values.
pub(super) type Table = BTreeMap<String, String>;

/// Nest and the definition on it -> the largest volume a channel carries
/// in tips `head` steps load from it, over every method that shares the
/// nest; `None` when a volume is not a fixed value.
pub(super) type Needs = BTreeMap<Spot, Option<f64>>;

pub(super) fn needs(methods: &[MM4Method], head: &str, table: &Table) -> Needs {
    let mut out = Needs::new();
    for method in methods {
        let placed = placed(method);
        let on = |step: &Step| instance(step, table, |i| placed.contains_key(i));
        let steps = method.steps();
        for (first, last) in cycles(steps, head) {
            let (mut ids, mut most) = (Vec::new(), Some(0.0));
            for step in &steps[first..=last] {
                let name = step.command_name().unwrap_or_default();
                match name.strip_suffix(&format!("({head})")) {
                    Some("Load Tips") => {
                        let all = || placed.values().flatten().cloned().collect();
                        ids.extend(on(step).map_or_else(all, |i| named(&placed, &i)));
                    }
                    Some("Eject Tips") => {
                        ids.extend(on(step).map(|i| named(&placed, &i)).unwrap_or_default())
                    }
                    Some(base) if LIQUID.contains(&base) => {
                        most = most
                            .zip(carried(step, table))
                            .map(|(a, b): (f64, f64)| a.max(b));
                    }
                    _ => {}
                }
            }
            close(&mut out, ids, most);
        }
    }
    out
}

/// Record one tip cycle against every nest it loads from.
fn close(out: &mut Needs, ids: Vec<Spot>, most: Option<f64>) {
    for id in ids {
        let have = out.entry(id).or_insert(Some(0.0));
        *have = have.zip(most).map(|(a, b)| a.max(b));
    }
}

/// Instance name -> where it sits, over the method's worktables.
pub(super) fn placed(method: &MM4Method) -> BTreeMap<String, Vec<Spot>> {
    let mut out: BTreeMap<String, Vec<Spot>> = BTreeMap::new();
    for map in &method.resource_maps {
        for stack in &map.stacks {
            for elem in &stack.elements {
                out.entry(elem.name.clone()).or_default().push(Spot {
                    id: elem.labware_id.clone(),
                    worktable: map.worktable_name.clone(),
                    nest: stack.location_name.clone(),
                });
            }
        }
    }
    out
}

fn named(placed: &BTreeMap<String, Vec<Spot>>, instance: &str) -> Vec<Spot> {
    placed.get(instance).cloned().unwrap_or_default()
}

/// The labware instance a step works on. A plate variable goes first: it
/// holds a table variable, or an instance the method places (`placed`)
/// itself; one set while the method runs is `None`. Else the plate picked
/// from the worktable.
pub(super) fn instance(
    step: &Step,
    table: &Table,
    placed: impl Fn(&str) -> bool,
) -> Option<String> {
    let held = params(step);
    let of = |key: &str| {
        let found = held.iter().find(|(k, v)| k == key && !v.value.is_empty());
        found.map(|(_, v)| v.value.clone())
    };
    let Some(variable) = of("plateVariable") else {
        return of("plate");
    };
    let named = placed(&variable);
    table.get(&variable).cloned().or(named.then_some(variable))
}

/// What the parameter `key` of a step amounts to, its `<key>Variable`
/// first: `None` when the step names neither, `Some(None)` when only the
/// run knows the number.
pub(super) fn amount(
    held: &[(String, &SimpleParameter)],
    key: &str,
    table: &Table,
) -> Option<Option<f64>> {
    let of = |key: &str| {
        let found = held.iter().find(|(k, v)| k == key && !v.value.is_empty());
        found.map(|(_, v)| v.value.trim())
    };
    match (of(&format!("{key}Variable")), of(key)) {
        (Some(variable), _) => Some(table.get(variable).and_then(|v| v.trim().parse().ok())),
        (None, Some(literal)) => Some(literal.parse().ok()),
        (None, None) => None,
    }
}

/// The most any channel of a liquid step holds: its volume plus air gaps,
/// each a number or a table variable. `None` when one is set while the
/// method runs.
pub(super) fn carried(step: &Step, table: &Table) -> Option<f64> {
    let held = params(step);
    let mut channels: BTreeMap<&str, f64> = BTreeMap::new();
    let mut seen = BTreeSet::new();
    for (key, _) in &held {
        let Some((channel, field)) = key.split_once('.') else {
            continue;
        };
        let part = field.strip_suffix("Variable").unwrap_or(field);
        if !PARTS.contains(&part) || !seen.insert((channel, part)) {
            continue;
        }
        if let Some(amount) = amount(&held, &format!("{channel}.{part}"), table) {
            *channels.entry(channel).or_default() += amount?;
        }
    }
    Some(channels.values().copied().fold(0.0, f64::max))
}
