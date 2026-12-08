//! Four quadrant passes of a 96-channel head folded into one 384SV cycle
//! (tests/features/import/heads.feature, "Quadrants"). The bundle's
//! manifest records every pass of every tip cycle as export walked it;
//! where it shows four alike passes naming each quadrant once, one pass
//! stays, without offsets, and the steps that only stepped the quadrants
//! go. This runs on the methods as the bundle wrote them, before tips are
//! chosen and before any step is rewritten for 384SV.
use super::passes::{land, retip};
use super::plan::{liquid, plan, record};
use super::record::label;
use super::shape::value;
use crate::export::files::text;
use crate::export::prune::prune;
use crate::import::bundle::head::build::params;
use crate::import::bundle::notice::jumps;
use crate::model::bundle::{Entry, Files};
use crate::model::head::{Fold, Report, Swap};
use crate::model::manifest::Manifest;
use crate::model::method::{MM4Method, Step};
use crate::model::pass::Site;
use std::collections::BTreeSet;

/// Fold every quadrant cycle of `methods` (at `paths` in the bundle); the
/// steps taken out of each method, by the index they had. Findings land in
/// `report.blocking`, and then nothing is taken out.
pub(in crate::import::bundle::head) fn fold(
    files: &mut Files,
    manifest: Option<&Manifest>,
    (paths, methods): (&[String], &mut [MM4Method]),
    swap: &Swap,
    report: &mut Report,
) -> Vec<Vec<usize>> {
    let none = vec![Vec::new(); methods.len()];
    if !super::up(swap) || liquid(paths, methods, &swap.from).is_empty() {
        return none;
    }
    let fold = match settled(files, manifest, paths, methods, swap) {
        Ok(fold) => fold,
        Err(found) => {
            let new = found.into_iter().filter(|f| !report.blocking.contains(f));
            let new: BTreeSet<String> = new.collect();
            report.blocking.extend(new);
            return none;
        }
    };
    report.notes.extend(fold.notes.iter().cloned());
    forget(files, &fold.stepped);
    let removed = paths.iter().zip(methods.iter_mut()).map(|(path, method)| {
        free(method, path, &fold);
        let gone = fold.gone.get(path).cloned().unwrap_or_default();
        cut(method.steps_mut(), &gone);
        gone.into_iter().collect()
    });
    removed.collect()
}

/// What the fold takes out, once the steps that stay are rewritten; else
/// every finding that stops it.
fn settled(
    files: &Files,
    manifest: Option<&Manifest>,
    paths: &[String],
    methods: &mut [MM4Method],
    swap: &Swap,
) -> Result<Fold, Vec<String>> {
    let record = record(files, manifest, swap).map_err(|why| vec![why])?;
    let (fold, mut found) = plan(record, paths, methods, swap);
    if found.is_empty() {
        found = apply(&fold, paths, methods);
    }
    match found.is_empty() {
        true => Ok(fold),
        false => Err(found),
    }
}

/// The table variables only the quadrant loop read or set leave the
/// bundle, so the import does not add them to the destination.
fn forget(files: &mut Files, stepped: &BTreeSet<String>) {
    let table = |e: &&mut Entry| e.path == "WorkspaceVariables.config";
    for entry in files.workspace.iter_mut().filter(table) {
        let stays = |name: &str, _: &str| !stepped.contains(name);
        let kept = text(entry).map(|xml| prune(xml, "Variable", stays));
        if let Ok(Ok(xml)) = kept {
            entry.bytes = xml.into_bytes();
        }
    }
}

/// Take the offsets off the liquid steps that stay and have the tip steps
/// a loop stepped name the first pass's tipbox; a step that stays and
/// still reads a variable only the quadrant loop set is a finding.
fn apply(fold: &Fold, paths: &[String], methods: &mut [MM4Method]) -> Vec<String> {
    let mut found = Vec::new();
    for (path, method) in paths.iter().zip(methods.iter_mut()) {
        let gone = fold.gone.get(path);
        let stays = |n: &usize| !gone.is_some_and(|gone| gone.contains(n));
        let steps = method.steps_mut().iter_mut().enumerate();
        for (step, held) in steps.filter(|(n, _)| stays(n)) {
            let method = path.clone();
            let site = Site { method, step };
            if fold.kept.contains(&site) {
                land(held, None);
            }
            let read = value(held, "plateVariable");
            let tips = fold.tips.get(&site);
            if let Some(tips) = tips.filter(|_| fold.stepped.contains(&read)) {
                retip(held, tips, |_| false);
            }
            if let Some(var) = fold.stepped.iter().find(|var| reads(held, var)) {
                found.push(format!(
                    "{}: {} reads '{var}', which only the loop that stepped the quadrants set; lynxer cannot take that loop away",
                    label(path, step),
                    held.command_name().unwrap_or_default()
                ));
            }
        }
    }
    found
}

/// Whether a parameter of `step` names the variable or holds its token.
fn reads(step: &Step, var: &str) -> bool {
    let token = [format!("#{var}#"), format!("#{var},")];
    let held = params(step).into_iter();
    { held }.any(|(_, v)| v.value == var || token.iter().any(|t| v.value.contains(t)))
}

/// Take a tipbox only the folded-away passes loaded from off its nest,
/// unless a step of the method that stays still names it. The nest stays
/// in the method's map, empty, as MethodManager lists every nest.
fn free(method: &mut MM4Method, path: &str, fold: &Fold) {
    let gone = fold.gone.get(path);
    let stays = |(n, _): &(usize, &Step)| !gone.is_some_and(|gone| gone.contains(n));
    let steps = method.steps().iter().enumerate().filter(stays);
    let named: BTreeSet<String> = steps
        .flat_map(|(_, s)| params(s).into_iter().map(|(_, v)| v.value.clone()))
        .collect();
    let freed = |name: &String| {
        fold.freed.contains(&(path.to_string(), name.clone())) && !named.contains(name)
    };
    let maps = method.resource_maps.iter_mut();
    for stack in maps.flat_map(|m| &mut m.stacks) {
        stack.elements.retain(|e| !freed(&e.name));
    }
}

/// Take the steps `gone` out. A Go To Step that named one names the step
/// that followed it.
fn cut(steps: &mut Vec<Step>, gone: &BTreeSet<usize>) {
    let (mut out, mut lands) = (Vec::new(), Vec::new());
    for (n, step) in steps.iter().enumerate() {
        lands.push(out.len());
        if !gone.contains(&n) {
            out.push(step.clone());
        }
    }
    let end = out.len();
    jumps(&mut out, |_, target| *lands.get(target).unwrap_or(&end));
    *steps = out;
}
