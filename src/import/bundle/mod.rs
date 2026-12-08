//! `lynxer import`: install an export bundle's method tree into a
//! workspace (tests/features/import/carryover.feature). Planning is pure;
//! [`apply`] writes the edits the user chose into the workspace folder.

mod apply;
mod assigned;
mod block;
mod check;
mod defs;
mod disk;
mod errors;
mod head;
mod labware;
mod manifest;
mod methods;
pub mod notice;
mod orphans;
mod place;
mod receipt;
mod rename;
mod swap;
mod variables;

pub use apply::apply;
pub use check::check;
pub use errors::InstallError;
pub use receipt::write as record;

/// Keep what the plan read out of the destination's methods for the next import.
pub fn remember(
    dest: &Path,
    install: &Install,
) -> Result<Option<std::path::PathBuf>, InstallError> {
    assigned::write(dest, &install.scans)
}

use crate::export::files::read;
use crate::model::bundle::Uses;
use crate::model::install::{Decision, Install, Rewrites, Side};
use crate::model::method::MM4Method;
use crate::model::receipt::Installed;
use crate::model::zip::ZipLoader;
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

/// Plan importing `bundle` into the workspace folder `dest`.
pub fn plan(bundle: &Path, dest: &Path) -> Result<Install, InstallError> {
    if !dest.is_dir() {
        return Err(InstallError::NotAFolder(dest.display().to_string()));
    }
    let (mut ours, theirs) = (side(bundle, true)?, side(dest, false)?);
    let uses = crate::export::uses::uses(ours.methods.values());
    let pinned = crate::export::manifest::read(&ours.files)?;
    let (edited, notes) = manifest::check(&ours, pinned.as_ref(), &uses);
    let (uses, swapped) = swap::swapped(&mut ours, &theirs, uses, pinned.as_ref())?;
    let tips = swapped.as_ref().map(|(_, report)| report.tips.clone());
    let mut install = Install {
        source: ours.data.name().to_string(),
        destination: theirs.data.name().to_string(),
        method: pinned.map(|m| m.method).unwrap_or_default(),
        blocking: block::blocking(&ours, &theirs, &uses),
        edited,
        notes,
        ..Install::default()
    };
    let asked = swapped.map(|(swap, report)| swap::translated(&mut install, &swap, report));
    if install.blocking.is_empty() {
        install.decisions.extend(asked);
        let receipt = receipt::read(dest)?;
        let prior = receipt::prior(&receipt, &install);
        decide(&ours, &theirs, dest, &uses, &prior, &mut install)?;
        let chosen = head::told(&tips.unwrap_or_default(), &install.nests);
        install.notes.extend(chosen);
        let shared = receipt::shared(&receipt, &install);
        let (gone, stays) = orphans::orphans(&theirs, &prior, &install.landed, &shared);
        install.decisions.extend(gone);
        install.notes.extend(stays);
        receipt::replay(&mut install, &prior);
    }
    Ok(install)
}

/// Every placement, note and decision of an import nothing blocks.
fn decide(
    ours: &Side,
    theirs: &Side,
    dest: &Path,
    uses: &Uses,
    prior: &Installed,
    install: &mut Install,
) -> Result<(), InstallError> {
    let mut rw = placements(ours, theirs, &uses.worktables, prior, install);
    let (labware, notes) = labware::labware(ours, theirs, prior, &mut rw);
    install.notes.extend(notes);
    install.decisions.extend(labware);
    install
        .decisions
        .extend(defs::profiles(ours, theirs, prior));
    let (theirs_assign, scans) = assigned::assigned(dest, theirs);
    install.scans = scans;
    let assigns = [&uses.assigned, &theirs_assign];
    let variables = variables::variables(ours, theirs, assigns, prior, &mut rw);
    install.decisions.extend(variables);
    let (methods, landed) = methods::methods(ours, theirs, &rw, &prior.files)?;
    install.decisions.extend(methods);
    install.landed = landed;
    Ok(())
}

/// Place every nest the methods use where the receipt placed it before,
/// else by name and footprint, recording each move; a note per moved nest.
fn placements(
    ours: &Side,
    theirs: &Side,
    worktables: &BTreeSet<String>,
    prior: &Installed,
    install: &mut Install,
) -> Rewrites {
    let mut rw = Rewrites::default();
    for placed in place::place(ours, theirs, worktables, &prior.nests) {
        if placed.from != placed.to {
            let source = ours.data.name();
            let moved = format!("Placed {source}: {} -> {}", placed.from, placed.to);
            install.notes.push(moved);
        }
        let key = place::key(&placed.worktable, &placed.from);
        install.nests.insert(key, placed.to.clone());
        rw.locations.insert(placed.from, placed.to);
    }
    rw
}

/// Whether the import changes nothing: every decision is a reuse with no edits.
pub fn is_null(install: &Install) -> bool {
    install
        .decisions
        .iter()
        .all(|d| matches!(d, Decision::Confirm { edits, .. } if edits.is_empty()))
}

fn is_met(path: &str) -> bool {
    path.starts_with("Methods/") && path.to_lowercase().ends_with(".met")
}

/// A workspace read for an import: the bundle with its methods parsed
/// (`parse`), or the destination with its methods left on disk.
fn side(path: &Path, parse: bool) -> Result<Side, InstallError> {
    let files = match parse {
        true => read(path)?,
        false => crate::export::files::read_lazily(path)?,
    };
    let data = ZipLoader::from_files(&files)?.load_instrument()?;
    let mut methods = BTreeMap::new();
    let mets = files.workspace.iter().filter(|e| parse && is_met(&e.path));
    for entry in mets {
        let method = MM4Method::from_str(crate::export::files::text(entry)?)?;
        methods.insert(entry.path.clone(), method);
    }
    Ok(Side {
        files,
        data,
        methods,
    })
}
