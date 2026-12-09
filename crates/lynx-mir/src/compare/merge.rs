//! A transfer run as passes (an Aspirate and its Dispense written again
//! and again between the same wells, as a head exchange splits a volume
//! the destination tool cannot hold) compares as the one transfer it does:
//! each well gets what the passes give together.
use crate::model::difference::Event;
use std::collections::BTreeMap;

/// `events` with each run of like Aspirate-Dispense pairs as one pair.
pub(super) fn merged(events: Vec<Event<'_>>) -> Vec<Event<'_>> {
    let mut out: Vec<Event> = Vec::with_capacity(events.len());
    let mut i = 0;
    while i < events.len() {
        let pair = (events.get(i), events.get(i + 1));
        let again = out.len() >= 2
            && matches!(pair, (Some(a), Some(d)) if like(&out[out.len() - 2], a) && like(&out[out.len() - 1], d));
        if again && transfer(&events[i], &events[i + 1]) {
            let n = out.len();
            add(&mut out[n - 2], &events[i]);
            add(&mut out[n - 1], &events[i + 1]);
            i += 2;
        } else {
            out.push(events[i].clone());
            i += 1;
        }
    }
    out
}

fn transfer(a: &Event, d: &Event) -> bool {
    a.what == "Aspirate" && d.what == "Dispense"
}

/// The same op on the same labware over the same wells.
fn like(a: &Event, b: &Event) -> bool {
    let wells = |e: &Event| {
        e.wells
            .as_ref()
            .map(|w| w.keys().copied().collect::<Vec<_>>())
    };
    a.what == b.what && a.labware == b.labware && wells(a).is_some() && wells(a) == wells(b)
}

/// `more` given on top of `into`; the most a channel moves at once stays
/// the larger pass.
fn add(into: &mut Event, more: &Event) {
    if let (Some(w), Some(m)) = (into.wells.as_mut(), more.wells.as_ref()) {
        sum(w, m);
    }
    into.most = into.most.zip(more.most).map(|(a, b)| a.max(b));
}

fn sum(into: &mut BTreeMap<usize, Option<f64>>, more: &BTreeMap<usize, Option<f64>>) {
    for (well, v) in into.iter_mut() {
        *v = v.zip(more.get(well).copied().flatten()).map(|(a, b)| a + b);
    }
}
