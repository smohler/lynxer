//! A method written for one head rewritten for another
//! (tests/features/import/heads.feature). VVP96 and 96SV stand in for each
//! other when the work is a simple stamp: every channel moves the same
//! volume, volumes and plates are fixed values, and each method loads and
//! ejects its own tips. 384SV work goes down to either of them as four
//! quadrant passes, and four quadrant passes of theirs fold up into one
//! 384SV cycle (`quadrant`). Anything else blocks and names the step.
pub(super) mod build;
mod dispatch;
mod instance;
mod need;
mod quadrant;
mod simple;
mod split;
mod step;
mod tips;
mod tool;
mod value;

pub use tips::told;

use super::block::tools;
use super::defs::records;
use super::errors::InstallError;
use crate::export::files::text;
use crate::export::prune::prune;
use crate::mock::catalog::command;
use crate::model::bundle::{Files, Uses};
use crate::model::head::{Names, Quadrants, Report, Swap};
use crate::model::install::Side;
use crate::model::manifest::Manifest;
use crate::model::method::MM4Method;
use std::collections::BTreeSet;

/// Heads lynxer rewrites a method between.
const PAIRS: [(&str, &str); 6] = [
    ("VVP96", "96SV"),
    ("96SV", "VVP96"),
    ("384SV", "96SV"),
    ("384SV", "VVP96"),
    ("96SV", "384SV"),
    ("VVP96", "384SV"),
];

/// (head, what its liquid steps name, user file, record tag).
const PROFILES: [(&str, &str, &str, &str); 3] = [
    (
        "VVP96",
        "pressure",
        "User.VVPPressure.config",
        "MMPipettePressure",
    ),
    (
        "96SV",
        "scheme",
        "User.PipetteScheme.config",
        "MMPipetteScheme",
    ),
    (
        "384SV",
        "scheme",
        "User.PipetteScheme.config",
        "MMPipetteScheme",
    ),
];

/// The swaps an import may make, the first in line first: a head the
/// methods use that the destination lacks, to each counterpart of it the
/// destination carries. Work the first cannot take may fit the next
/// (quadrant passes a 96SV cannot follow fold into a 384SV stamp).
pub fn swaps(bundle: &Side, dest: &Side, uses: &Uses) -> Vec<Swap> {
    let (ours, theirs) = (tools(&bundle.files), tools(&dest.files));
    let fit = PAIRS.iter().filter(|(from, to)| {
        uses.heads.contains(*from)
            && ours.contains(*from)
            && !theirs.contains(*from)
            && theirs.contains(*to)
    });
    let swap = |(from, to): &(&str, &str)| Swap {
        from: from.to_string(),
        to: to.to_string(),
    };
    fit.map(swap).collect()
}

/// Rewrite every method of `bundle` for the destination's head, in place.
pub fn translate(
    bundle: &mut Side,
    dest: &Side,
    uses: &Uses,
    swap: &Swap,
    manifest: Option<&Manifest>,
) -> Result<Report, InstallError> {
    let names = names(bundle, dest, uses);
    let mut report = Report::default();
    let (at, paths, mut methods) = parsed(bundle);
    let tree = (paths.as_slice(), methods.as_mut_slice());
    let gone = quadrant::fold(&mut bundle.files, manifest, tree, swap, &mut report);
    if !report.blocking.is_empty() {
        // Passes that do not fold are not rewritten step by step either.
        return Ok(report);
    }
    // A head step reading its tipbox or offsets from variables the method
    // sets is written per pass going to VVP96, whose steps take no such
    // variable. Going to 96SV the step builder drops a plate variable it
    // cannot place, so that way still blocks (and may fold to 384SV).
    let record = quadrant::record(&bundle.files, manifest, swap).ok();
    if let Some(record) = record.filter(|_| swap.to == "VVP96") {
        let tree = (paths.as_slice(), methods.as_mut_slice());
        dispatch::dispatch(record, tree, swap, &names.variables, &mut report);
    }
    let label = |m: usize| paths[m].trim_start_matches("Methods/");
    let quads = chosen(bundle, dest, swap, &names, &mut methods, &mut report);
    let max = tips::tool(dest, &swap.to).and_then(|t| t.max);
    for (n, (at, method)) in at.into_iter().zip(&mut methods).enumerate() {
        let more = (quads.get(n), gone[n].as_slice(), max);
        let changed = step::method(method, label(n), swap, &names, more, &mut report);
        let moved = instance::method(method, &mut report.tips);
        if changed > 0 || moved {
            let bytes = format!("\u{feff}{}", method.to_xml_string()).into_bytes();
            bundle.files.workspace[at].bytes = bytes;
            bundle.methods.insert(paths[n].clone(), method.clone());
        }
        if changed > 0 {
            report.steps += changed;
            report.methods += 1;
        }
    }
    drop_unused(&mut bundle.files, &methods, swap)?;
    instance::drop(bundle, &methods, &report.tips)?;
    Ok(report)
}

/// Choose the destination's tipboxes for what the methods carry. Going
/// down from 384SV each tipbox nest becomes four first, so every pass has
/// a choice of its own; what each method's passes need to know. A volume
/// the destination tool cannot hold is split into passes (`split.rs`): a
/// tip need only hold one.
fn chosen(
    bundle: &mut Side,
    dest: &Side,
    swap: &Swap,
    names: &Names,
    methods: &mut [MM4Method],
    report: &mut Report,
) -> Vec<Quadrants> {
    let table = &names.variables;
    let quads = match quadrant::down(swap) {
        true => quadrant::nests(bundle, methods, &swap.from, table),
        false => Vec::new(),
    };
    if let Some(tool) = tips::tool(dest, &swap.to) {
        let mut needs = need::needs(methods, &swap.from, table);
        // A volume past the tool runs in passes of at most its MaxVolume.
        let cap = |n: f64| tool.max.map_or(n, |m| n.min(m));
        needs.values_mut().for_each(|n| *n = n.map(cap));
        quadrant::spread(&mut needs, methods, &quads);
        tips::picks(bundle, dest, &tool, needs, report);
    }
    quads
}

/// Every method of the bundle: its place among the bundle's files, its
/// path and its steps.
type Parsed = (Vec<usize>, Vec<String>, Vec<MM4Method>);

fn parsed(bundle: &Side) -> Parsed {
    let (mut at, mut paths, mut methods) = (Vec::new(), Vec::new(), Vec::new());
    for (n, entry) in bundle.files.workspace.iter().enumerate() {
        if let Some(method) = bundle.methods.get(&entry.path) {
            at.push(n);
            paths.push(entry.path.clone());
            methods.push(method.clone());
        }
    }
    (at, paths, methods)
}

fn names(bundle: &Side, dest: &Side, uses: &Uses) -> Names {
    let of = |file: &str, tag: &str| {
        let all = records(&dest.files, file, tag, false);
        all.into_iter().map(|(name, _)| name).collect()
    };
    let table = super::variables::table(&bundle.files);
    Names {
        schemes: of("User.PipetteScheme.config", "MMPipetteScheme"),
        pressures: of("User.VVPPressure.config", "MMPipettePressure"),
        motions: of("User.MotionProfile.config", "MMMotionProfile"),
        variables: table
            .into_iter()
            .filter(|(name, _)| !uses.assigned.contains(name))
            .collect(),
    }
}

/// The old head's profiles no step names any more leave the bundle, so the
/// import does not add them to the destination.
fn drop_unused(files: &mut Files, methods: &[MM4Method], swap: &Swap) -> Result<(), InstallError> {
    let Some((_, kind, file, tag)) = PROFILES.iter().find(|p| p.0 == swap.from) else {
        return Ok(());
    };
    let named = named(methods, kind);
    for entry in files.workspace.iter_mut().filter(|e| e.path == *file) {
        let xml = prune(text(entry)?, tag, |name, _| named.contains(name))
            .map_err(|e| InstallError::Xml(file.to_string(), e))?;
        entry.bytes = xml.into_bytes();
    }
    Ok(())
}

/// Every value a step parameter of reference `kind` holds.
fn named(methods: &[MM4Method], kind: &str) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    for step in methods.iter().flat_map(|m| m.steps()) {
        let Some(cmd) = step.command_name().and_then(|n| command(&n)) else {
            continue;
        };
        let schema = cmd.expanded_params();
        for (name, value) in build::params(step) {
            let is_kind = |(n, p): &(String, &crate::model::catalog::Param)| {
                *n == name && p.reference == Some(kind)
            };
            if schema.iter().any(is_kind) {
                out.insert(value.value.clone());
            }
        }
    }
    out
}
