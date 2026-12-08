//! The resource map of a stamp onto a 384-well plate: source, destination
//! and a tipbox per tip cycle on nests of their own, the rest left empty.
use crate::mock::method::context::{Binding, Context};
use crate::model::method::{LabwareStack, LabwareStackElem, WorktableResourceMap};
use crate::model::stamp::{Deck, Ends};
use rand::seq::SliceRandom;
use rand::Rng;
use std::collections::BTreeMap;

type Labware = (String, String, String);

pub(super) fn lay(rng: &mut impl Rng, ctx: &Context, ends: Ends) -> (Binding, Deck) {
    let mut slots = ctx.locations.clone();
    slots.shuffle(rng);
    let count = rng.gen_range(12..=33).min(slots.len());
    let placed = roles(rng, ctx, ends);
    let names = names(&placed, rng.gen_bool(0.5));
    let mut binding = empty(ctx);
    for (i, location_name) in slots.into_iter().take(count).enumerate() {
        let mut elements = Vec::new();
        if let Some((_, labware)) = placed.get(i) {
            let wells = ctx.wells.get(&labware.0).copied().unwrap_or(1);
            binding
                .instances
                .push((names[i].clone(), labware.2.clone()));
            binding.wells.insert(names[i].clone(), wells);
            elements.push(element(&names[i], labware));
        }
        binding.map.stacks.push(LabwareStack {
            location_name,
            elements,
        });
    }
    let deck = Deck {
        source: names[0].clone(),
        dest: names[1].clone(),
        boxes: names[2..].to_vec(),
        wide_source: ends == Ends::Plates384,
    };
    (binding, deck)
}

/// A map of the method's worktable with nothing on it yet.
fn empty(ctx: &Context) -> Binding {
    Binding {
        map: WorktableResourceMap {
            worktable_name: ctx.worktable.to_string(),
            device_name: "Lynx".to_string(),
            is_runtime: false,
            use_links: None,
            stacks: Vec::new(),
        },
        instances: Vec::new(),
        wells: BTreeMap::new(),
    }
}

/// Source, destination, then a tipbox per tip cycle: a 96-channel head
/// loads fresh tips for each of its four quadrants.
fn roles<'a>(rng: &mut impl Rng, ctx: &'a Context, ends: Ends) -> Vec<(&'static str, &'a Labware)> {
    let dest = pick(rng, ctx, "Plate", 384);
    let source = match ends {
        Ends::Plates384 => pick(rng, ctx, "Plate", 384),
        Ends::Reservoir384 => pick(rng, ctx, "Plate", 1),
    };
    let tipbox = pick(rng, ctx, "Tipbox", 0);
    let boxes = if ctx.head.channels() == 96 { 4 } else { 1 };
    let mut placed = vec![("SOURCE", source), ("DEST", dest)];
    placed.extend(std::iter::repeat_n(("TIPS", tipbox), boxes));
    placed
}

/// Instance names: `<LabwareName>_NN` throughout, or the role and position.
fn names(placed: &[(&str, &Labware)], by_labware: bool) -> Vec<String> {
    let mut counters: BTreeMap<&str, usize> = BTreeMap::new();
    let mut out = Vec::new();
    for (i, (role, labware)) in placed.iter().enumerate() {
        let n = counters.entry(labware.0.as_str()).or_insert(0);
        *n += 1;
        out.push(match by_labware {
            true => format!("{}_{n:02}", labware.0),
            false => format!("{role}_{}", i + 1),
        });
    }
    out
}

/// A definition of `category`; a plate also by its well count. The
/// workspace defines one of each (`mock::stamp::ensure`, the head's tips).
fn pick<'a>(rng: &mut impl Rng, ctx: &'a Context, category: &str, wells: u32) -> &'a Labware {
    let fits: Vec<&Labware> = ctx
        .labware
        .iter()
        .filter(|l| l.2 == category)
        .filter(|l| category != "Plate" || ctx.wells.get(&l.0) == Some(&wells))
        .collect();
    fits.choose(rng)
        .copied()
        .unwrap_or_else(|| panic!("no {category} with {wells} wells for the stamp"))
}

fn element(name: &str, labware: &Labware) -> LabwareStackElem {
    LabwareStackElem {
        name: name.to_string(),
        barcode_id: String::new(),
        labware_name: labware.0.clone(),
        labware_id: labware.1.clone(),
        category: labware.2.clone(),
    }
}
