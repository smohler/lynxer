//! What a fold is to do, read off the manifest's record of passes: every
//! tip cycle of the bundle's head must be four alike quadrant passes
//! (`record`), written in a way lynxer can take apart (`shape`), and every
//! liquid step of the bundle must have run in one of them.
use super::record::{label, whole};
use super::shape::{shape, Index};
use super::LIQUID;
use crate::export::manifest::held;
use crate::import::bundle::head::simple::even;
use crate::model::bundle::Files;
use crate::model::head::{Fold, Swap};
use crate::model::manifest::Manifest;
use crate::model::method::MM4Method;
use crate::model::pass::{Cycle, Record, Site};
use std::collections::BTreeSet;

/// Every Aspirate, Dispense and Mix of `head` in the bundle.
pub(super) fn liquid(paths: &[String], methods: &[MM4Method], head: &str) -> Vec<Site> {
    let mut out = Vec::new();
    for (path, method) in paths.iter().zip(methods) {
        for (step, held) in method.steps().iter().enumerate() {
            let name = held.command_name().unwrap_or_default();
            let base = name.strip_suffix(&format!("({head})"));
            if base.is_some_and(|base| LIQUID.contains(&base)) {
                let method = path.clone();
                out.push(Site { method, step });
            }
        }
    }
    out
}

/// The record of passes, when the bundle carries one that still describes
/// its methods.
pub(in crate::import::bundle::head) fn record<'a>(
    files: &Files,
    manifest: Option<&'a Manifest>,
    swap: &Swap,
) -> Result<&'a Record, String> {
    let needs = format!(
        "folding {} quadrant passes into one {} stamp needs that record: export it again",
        swap.from, swap.to
    );
    let Some(manifest) = manifest.filter(|m| m.format >= 2) else {
        return Err(format!(
            "The bundle was exported before the manifest recorded the passes of each tip cycle; {needs}"
        ));
    };
    let now = held(files);
    // The walk read the methods and the table of workspace variables.
    let method =
        |path: &&String| path.starts_with("Methods/") || *path == "WorkspaceVariables.config";
    let same = |path: &String| now.get(path) == manifest.files.get(path);
    let all = now.keys().chain(manifest.files.keys());
    match { all }.filter(method).all(same) {
        true => Ok(&manifest.passes),
        false => Err(format!(
            "The bundle's methods or workspace variables changed after export, so its record of tip-cycle passes no longer describes them; {needs}"
        )),
    }
}

/// What the record's cycles ask of the methods, and what stops the fold.
pub(super) fn plan(
    record: &Record,
    paths: &[String],
    methods: &[MM4Method],
    swap: &Swap,
) -> (Fold, Vec<String>) {
    let steps = methods.iter().map(|m| m.steps());
    let index: Index = paths.iter().map(String::as_str).zip(steps).collect();
    let (mut fold, mut found) = (Fold::default(), Vec::new());
    let head = format!("({})", swap.from);
    let ours = |c: &&Cycle| {
        let steps = c.passes.iter().flat_map(|p| &p.steps);
        { steps }.any(|s| s.command.ends_with(&head))
    };
    let mut seen = BTreeSet::new();
    for cycle in record.cycles.iter().filter(ours) {
        let steps = cycle.passes.iter().flat_map(|p| &p.steps);
        seen.extend(steps.map(|s| (s.method.clone(), s.step)));
        let folded = uneven(cycle, &index, &swap.to)
            .and_then(|()| whole(cycle, &record.unresolved, &swap.to))
            .and_then(|()| shape(cycle, &swap.from, &index, &mut fold));
        found.extend(folded.err());
    }
    found.extend(strays(&fold, &seen, &liquid(paths, methods, &swap.from)));
    (fold, found)
}

/// A step the record shows moving another volume on some of its channels
/// fits no 384SV, whatever its other passes do. The step itself says
/// which channel; that is all the method is read for.
fn uneven(cycle: &Cycle, index: &Index, to: &str) -> Result<(), String> {
    let mut steps = cycle.passes.iter().flat_map(|p| &p.steps);
    let Some(held) = steps.find(|s| s.volumes.len() > 1) else {
        return Ok(());
    };
    let at = label(&held.method, held.step);
    let written = index.get(held.method.as_str());
    if let Some(step) = written.and_then(|steps| steps.get(held.step)) {
        even(step, &format!("{at}:"), to)?;
    }
    Err(format!(
        "{at}: {} moves another volume on some of its channels; {to} moves every channel alike",
        held.command
    ))
}

/// Liquid steps the fold cannot account for: one export never saw run,
/// and one that stays as a first pass and goes as a later one.
fn strays(fold: &Fold, seen: &BTreeSet<(String, usize)>, liquid: &[Site]) -> Vec<String> {
    let unseen = |s: &&Site| !seen.contains(&(s.method.clone(), s.step));
    let unseen = liquid.iter().filter(unseen).map(|site| {
        format!(
            "{}: the step did not run when export walked the tree, so lynxer cannot tell which wells it reaches",
            label(&site.method, site.step)
        )
    });
    let gone = |site: &&Site| {
        fold.gone
            .get(&site.method)
            .is_some_and(|g| g.contains(&site.step))
    };
    let twice = fold.kept.iter().filter(gone).map(|site| {
        format!(
            "{}: the step runs as the first quadrant pass of one tip cycle and as a later pass of another; lynxer cannot fold that",
            label(&site.method, site.step)
        )
    });
    unseen.chain(twice).collect()
}
