//! How a method wrote the four quadrant passes of one tip cycle, and so
//! which of its steps go when the passes fold into one: the second, third
//! and fourth cycle written out one after another, or the loop that
//! stepped one cycle (or a Run Sub to it) through the quadrants (`ladder`).
use super::ladder::stepped;
use super::passes::level;
use super::record::label;
use crate::import::bundle::head::build::params;
use crate::import::bundle::head::tool::name;
use crate::model::head::Fold;
use crate::model::method::Step;
use crate::model::pass::{Cycle, Pass, Site};
use std::collections::{BTreeMap, BTreeSet};

/// Method path -> its steps.
pub(super) type Index<'a> = BTreeMap<&'a str, &'a [Step]>;

/// Parameters of a head step the manifest's record answers for.
const VOUCHED: [&str; 4] = ["plate", "rowOffset", "columnOffset", ".volume"];

/// The ways of writing quadrant passes lynxer folds.
pub(super) const FORMS: &str = "four tip cycles one after another, one cycle in a loop over a counter, or such a loop around a Run Sub";

pub(super) fn value(step: &Step, key: &str) -> String {
    let held = params(step).into_iter().find(|(k, _)| k == key);
    held.map(|(_, v)| v.value.clone()).unwrap_or_default()
}

/// Record in `fold` what folding the four passes of `cycle` takes out of
/// the methods; why they cannot be folded.
pub(super) fn shape(
    cycle: &Cycle,
    from: &str,
    index: &Index,
    fold: &mut Fold,
) -> Result<(), String> {
    let (passes, first) = (&cycle.passes, &cycle.passes[0]);
    let at = first.steps.first().map(|s| label(&s.method, s.step));
    let at = at.unwrap_or_default();
    let ends = |p: &Pass| Some((p.load.clone()?, p.eject.clone()?));
    let ends: Option<Vec<(Site, Site)>> = passes.iter().map(ends).collect();
    let ends = ends.ok_or(format!(
        "{at}: the tips of a quadrant pass are ejected by a step export could not find"
    ))?;
    let method = &ends[0].0.method;
    let alike = |p: &Pass| p.via == first.via && p.loops == first.loops;
    let one = |(l, e): &(Site, Site)| l.method == *method && e.method == *method;
    let plain = passes.iter().all(alike) && ends.iter().all(one);
    let loads: BTreeSet<&Site> = ends.iter().map(|(load, _)| load).collect();
    match (loads.len(), index.get(method.as_str())) {
        (4, Some(steps)) if plain => sequence(&ends, steps, from, fold)?,
        (1, Some(_)) if plain => stepped(first, &ends[0], index, fold)?,
        _ => {
            let how = "are written in a way lynxer does not fold";
            return Err(format!("{at}: the four quadrant passes {how} ({FORMS})"));
        }
    }
    keep(cycle, method, fold);
    Ok(())
}

/// The first pass's liquid steps stay; the tipboxes of the others are
/// freed in the method that loads them and in every caller on the way.
fn keep(cycle: &Cycle, method: &String, fold: &mut Fold) {
    let first = &cycle.passes[0];
    let liquid = first.steps.iter().map(|s| Site {
        method: s.method.clone(),
        step: s.step,
    });
    fold.kept.extend(liquid);
    for pass in cycle.passes.iter().skip(1).filter(|p| p.tips != first.tips) {
        let callers = pass.via.iter().map(|v| &v.method);
        for held in callers.chain([method]) {
            fold.freed.insert((held.clone(), pass.tips.clone()));
        }
    }
}

/// What a head step says beside where it lands and how much it moves.
fn said(step: &Step) -> Vec<(String, String)> {
    let own = |key: &str| VOUCHED.iter().any(|v| key.contains(v));
    let held = params(step).into_iter().filter(|(key, _)| !own(key));
    held.map(|(key, value)| (key, value.value.clone()))
        .collect()
}

/// The parameters in which the head steps of the pass `b` say something
/// else than those of the pass `a` kept in its place.
fn differs(steps: &[Step], a: (usize, usize), b: (usize, usize), head: &str) -> BTreeSet<String> {
    let pairs = steps[a.0..=a.1].iter().zip(&steps[b.0..=b.1]);
    let heads = pairs.filter(|(kept, _)| name(kept).ends_with(head));
    let keys = heads.flat_map(|(kept, gone)| {
        let (kept, gone) = (said(kept), said(gone));
        let other = gone.into_iter().filter(move |held| !kept.contains(held));
        other.map(|(key, _)| key)
    });
    keys.collect()
}

/// The note for passes folded although their head steps say different
/// things in the parameters `other`.
fn told(method: &str, (first, last): (usize, usize), other: BTreeSet<String>) -> Option<String> {
    let keys: Vec<String> = other.into_iter().collect();
    (!keys.is_empty()).then(|| {
        format!(
            "{}: the four quadrant passes differ in {}; the 384SV cycle keeps what the first pass, at steps {first} to {last}, says",
            label(method, first),
            keys.join(", ")
        )
    })
}

/// Four cycles one after another: the last three go, when each does what
/// the first does.
fn sequence(
    ends: &[(Site, Site)],
    steps: &[Step],
    from: &str,
    fold: &mut Fold,
) -> Result<(), String> {
    let method = &ends[0].0.method;
    let spans: Vec<(usize, usize)> = ends.iter().map(|(l, e)| (l.step, e.step)).collect();
    level(steps, method.trim_start_matches("Methods/"), &spans)?;
    let head = format!("({from})");
    // A head step is the record's to vouch for; any other step of a pass
    // that goes must be the step the first pass runs in its place.
    let work = |(a, b): (usize, usize)| -> Vec<(String, Option<&Step>)> {
        let span = steps[a..=b].iter();
        span.map(|s| (name(s), (!name(s).ends_with(&head)).then_some(s)))
            .collect()
    };
    let (first, last) = spans[0];
    let mut other = BTreeSet::new();
    for &(a, b) in &spans[1..] {
        if work((a, b)) != work(spans[0]) {
            return Err(format!(
                "{}: the quadrant pass at steps {a} to {b} does other work than the first, at steps {first} to {last}; lynxer cannot fold them into one 384SV cycle",
                label(method, a)
            ));
        }
        other.extend(differs(steps, spans[0], (a, b), &head));
        fold.gone.entry(method.clone()).or_default().extend(a..=b);
    }
    fold.notes.extend(told(method, spans[0], other));
    Ok(())
}
