//! Head exchange during an import (tests/features/import/heads.feature):
//! which counterpart head the bundle is rewritten for, and the question
//! that confirms it.
use super::errors::InstallError;
use super::{head, notice};
use crate::model::bundle::Uses;
use crate::model::head::{Report, Swap};
use crate::model::install::{Decision, Install, Side};
use crate::model::manifest::Manifest;

/// The bundle rewritten for the destination's head, when the destination
/// lacks the head the methods were written for and carries a counterpart
/// (heads.feature); what the rewritten methods use. Of several
/// counterparts the first the work fits is taken; when it fits none,
/// every finding says which head it is about.
pub(super) fn swapped(
    ours: &mut Side,
    theirs: &Side,
    uses: Uses,
    manifest: Option<&Manifest>,
) -> Result<(Uses, Option<(Swap, Report)>), InstallError> {
    let swaps = head::swaps(ours, theirs, &uses);
    if let [swap] = swaps.as_slice() {
        return only(ours, theirs, &uses, swap, manifest);
    }
    let mut tried = Vec::new();
    for swap in swaps {
        // The next counterpart is tried on the bundle as it came.
        let mut side = ours.clone();
        let report = head::translate(&mut side, theirs, &uses, &swap, manifest)?;
        let fits = report.blocking.is_empty();
        tried.push((side, swap, report));
        if fits {
            break;
        }
    }
    let several = tried.len() > 1;
    let fit = tried.iter().position(|(_, _, r)| r.blocking.is_empty());
    let about = |(_, swap, report): &(Side, Swap, Report)| about(swap, report, several);
    let every: Vec<String> = tried.iter().flat_map(about).collect();
    let Some((side, swap, mut report)) = tried.into_iter().nth(fit.unwrap_or(0)) else {
        return Ok((uses, None));
    };
    if fit.is_none() {
        report.blocking = every;
    }
    *ours = side;
    let uses = crate::export::uses::uses(ours.methods.values());
    Ok((uses, Some((swap, report))))
}

/// The bundle rewritten in place for the destination's one counterpart:
/// with nothing to fall back on there is no copy to keep.
fn only(
    ours: &mut Side,
    theirs: &Side,
    uses: &Uses,
    swap: &Swap,
    manifest: Option<&Manifest>,
) -> Result<(Uses, Option<(Swap, Report)>), InstallError> {
    let report = head::translate(ours, theirs, uses, swap, manifest)?;
    let uses = crate::export::uses::uses(ours.methods.values());
    Ok((uses, Some((swap.clone(), report))))
}

/// What stops a swap, each finding saying which head it is about when
/// `several` were tried.
fn about(swap: &Swap, report: &Report, several: bool) -> Vec<String> {
    let found = report.blocking.iter();
    let found = found.map(|finding| match several {
        true => format!("To {}: {finding}", swap.to),
        false => finding.clone(),
    });
    found.collect()
}

/// Record what a translation found; the question that confirms it.
pub(super) fn translated(install: &mut Install, swap: &Swap, report: Report) -> Decision {
    let (from, to) = (&swap.from, &swap.to);
    // A step that could not follow still names the old head: the finding
    // that says why replaces the plain "no such tool".
    let old_head = format!("The methods use the {from} head");
    install.blocking.retain(|b| !b.starts_with(&old_head));
    install.blocking.extend(report.blocking);
    install.notes.extend(report.notes);
    if report.methods > 0 {
        install.notes.push(format!(
            "Each translated method opens with a '{}' comment and a Show Message: revalidate it on {to}, then remove both",
            notice::MARK
        ));
    }
    let prompt = format!(
        "Translate {from} to {to}: {} steps in {} methods",
        report.steps, report.methods
    );
    Decision::Confirm {
        prompt,
        edits: Vec::new(),
    }
}
