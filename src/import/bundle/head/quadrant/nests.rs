//! One tipbox nest becomes four. Before tips are chosen, every tipbox a
//! 384SV cycle loads from gains three more instances of itself, each on a
//! nest of the bundle's worktable with the tipbox nest's footprint that
//! the method leaves empty; where the method leaves none, on a new nest
//! like the tipbox's own. The nests are then placed like any other, and a
//! deck with no room for them blocks like any deck with too few nests.
use super::{labware, Table};
use crate::import::bundle::head::need::{placed, Needs};
use crate::import::bundle::place::{fits, is_nest};
use crate::model::configuration::worktable::{Worktable, WorktableKind};
use crate::model::head::Quadrants;
use crate::model::install::Side;
use crate::model::method::{LabwareStack, MM4Method, WorktableResourceMap};
use crate::model::zip::InstrumentData;
use std::collections::BTreeSet;

/// Per method of the bundle: its labware formats and, for each tipbox a
/// `head` Load Tips loads from, the three instances added for the other
/// passes.
pub(in crate::import::bundle::head) fn nests(
    bundle: &mut Side,
    methods: &mut [MM4Method],
    head: &str,
    table: &Table,
) -> Vec<Quadrants> {
    let mut out = Vec::new();
    for method in methods {
        let mut quads = Quadrants {
            wells: wells(&bundle.data, method),
            ..Quadrants::default()
        };
        let load = format!("Load Tips({head})");
        let loads = method.steps().iter();
        let loads = loads.filter(|s| s.command_name().as_deref() == Some(&load));
        let named: BTreeSet<String> = loads.filter_map(|s| labware(s, &quads, table)).collect();
        for instance in named {
            let seats = (2..=4).filter_map(|pass| seat(bundle, method, &instance, pass));
            let more: Vec<String> = seats.collect();
            if more.len() == 3 {
                quads.tips.insert(instance, more);
            }
        }
        out.push(quads);
    }
    out
}

/// Rows and columns of every labware instance the method places.
fn wells(
    data: &InstrumentData,
    method: &MM4Method,
) -> std::collections::BTreeMap<String, (u32, u32)> {
    let stacks = method.resource_maps.iter().flat_map(|m| &m.stacks);
    let elems = stacks.flat_map(|s| &s.elements);
    elems
        .filter_map(|e| {
            let def = data.plate(&e.labware_id).or(data.tipbox(&e.labware_id))?;
            Some((e.name.clone(), (def.rows, def.cols)))
        })
        .collect()
}

/// Put one more instance of the tipbox `instance` on a nest of its own;
/// its name. `None` when the method does not place `instance`.
fn seat(bundle: &mut Side, method: &mut MM4Method, instance: &str, pass: usize) -> Option<String> {
    let holds = |s: &LabwareStack| s.elements.iter().any(|e| e.name == instance);
    let maps = method.resource_maps.iter_mut();
    let map = maps.into_iter().find(|m| m.stacks.iter().any(holds))?;
    let stack = map.stacks.iter().find(|s| holds(s))?;
    let nest = stack.location_name.clone();
    let mut elem = stack.elements.iter().find(|e| e.name == instance)?.clone();
    let taken = |name: &str| {
        map.stacks
            .iter()
            .flat_map(|s| &s.elements)
            .any(|e| e.name == name)
    };
    let mut name = format!("{instance}_q{pass}");
    while taken(&name) {
        name.push('_');
    }
    elem.name = name.clone();
    let kind = WorktableKind::from_name(&map.worktable_name)?;
    let tables = bundle.data.worktables.iter_mut();
    let deck = &mut tables.into_iter().find(|(k, _)| *k == kind)?.1;
    let to = free(deck, map, &nest);
    match map.stacks.iter_mut().find(|s| s.location_name == to) {
        Some(stack) => stack.elements.push(elem),
        None => map.stacks.push(LabwareStack {
            location_name: to,
            elements: vec![elem],
        }),
    }
    Some(name)
}

/// A nest of `deck` shaped like `nest` that `map` leaves empty; a new one
/// like `nest` when the deck has none.
fn free(deck: &mut Worktable, map: &WorktableResourceMap, nest: &str) -> String {
    let like = deck.location(nest).cloned();
    let empty = |name: &str| {
        let on = map.stacks.iter().filter(|s| s.location_name == name);
        on.into_iter().all(|s| s.elements.is_empty())
    };
    let shaped = deck
        .locations
        .iter()
        .filter(|l| is_nest(l) && like.as_ref().is_none_or(|n| fits(n, l)) && empty(&l.name));
    if let Some(found) = shaped.into_iter().next() {
        return found.name.clone();
    }
    let names = (2..).map(|n| format!("{nest} q{n}"));
    let name = names.into_iter().find(|n| deck.location(n).is_none());
    let mut new = like.unwrap_or_default();
    new.name = name.unwrap_or_default();
    deck.locations.push(new.clone());
    new.name
}

/// The tips of every pass carry what the first pass's carry: each added
/// tipbox nest needs what the nest it was copied from needs.
pub(in crate::import::bundle::head) fn spread(
    needs: &mut Needs,
    methods: &[MM4Method],
    quads: &[Quadrants],
) {
    for (method, quads) in methods.iter().zip(quads) {
        let placed = placed(method);
        let spots = |instance: &String| placed.get(instance).cloned().unwrap_or_default();
        for (first, more) in &quads.tips {
            let known = spots(first)
                .into_iter()
                .filter_map(|s| needs.get(&s).copied());
            let most = { known }.try_fold(0.0_f64, |a, b| Some(a.max(b?)));
            for spot in more.iter().flat_map(spots) {
                let have = needs.entry(spot).or_insert(Some(0.0));
                *have = have.zip(most).map(|(a, b)| a.max(b));
            }
        }
    }
}
