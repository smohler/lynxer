//! `lynxer export`: one method tree of a workspace as a bundle, a zip laid
//! out like the workspace holding only what the tree uses
//! (tests/features/import/export.feature). The workspace is only read.

mod errors;
pub(crate) mod files;
pub(crate) mod manifest;
pub(crate) mod prune;
mod slice;
mod tree;
pub mod uses;
pub(crate) mod walk;

pub use errors::ExportError;

use crate::model::bundle::Uses;
use crate::model::manifest::Manifest;
use crate::model::pass::Record;
use crate::model::zip::{InstrumentData, ZipLoader};
use std::path::Path;

/// The bundle's zip bytes and its manifest: the tree it holds and what the
/// tree uses.
pub fn export(instrument: &Path, method: &str) -> Result<(Vec<u8>, Manifest), ExportError> {
    let files = files::read(instrument)?;
    let (tree, methods) = tree::tree(&files, method)?;
    let mut uses = uses::uses(&methods);
    let data = ZipLoader::from_files(&files)?.load_instrument()?;
    labware_tips(&data, &mut uses);
    axis_speeds(&files, &mut uses);
    let missing = undefined(&data, &uses);
    if !missing.is_empty() {
        return Err(ExportError::Blocking(missing));
    }
    let mut entries = slice::slice(&files, &tree, &uses)?;
    let (passes, program) = walk::lower(&files, &tree, &methods, &data);
    entries.push(crate::model::bundle::Entry {
        path: format!("{}/{}", files.root, crate::model::manifest::MIR),
        bytes: lynx_mir::to_json(&program).into_bytes(),
    });
    let manifest = manifest::manifest(&files, tree, uses, passes, &entries);
    entries.push(manifest::entry(&files.root, &manifest)?);
    let bytes = files::zip(entries, &[format!("{}/Methods/", files.root)])?;
    Ok((bytes, manifest))
}

/// What the tree under `method` pipettes, pass by pass, as the manifest
/// records it; read even where the export itself would block.
pub fn passes(instrument: &Path, method: &str) -> Result<Record, ExportError> {
    let files = files::read(instrument)?;
    let (tree, methods) = tree::tree(&files, method)?;
    let data = ZipLoader::from_files(&files)?.load_instrument()?;
    Ok(walk::passes(&files, &tree, &methods, &data))
}

/// The tree under `method` as a MIR program on the workspace's own deck.
pub fn mir(instrument: &Path, method: &str) -> Result<lynx_mir::Program, ExportError> {
    let files = files::read(instrument)?;
    let (tree, methods) = tree::tree(&files, method)?;
    let data = ZipLoader::new(instrument)?.load_instrument()?;
    Ok(walk::lower(&files, &tree, &methods, &data).1)
}

/// A finding per labware GUID the tree uses that the workspace does not define.
fn undefined(data: &InstrumentData, uses: &Uses) -> Vec<String> {
    uses.labware_ids
        .iter()
        .filter(|id| data.plate(id).is_none() && data.tipbox(id).is_none())
        .map(|id| {
            format!(
                "Labware '{id}' is used by the method but not defined on '{}'",
                data.name()
            )
        })
        .collect()
}
/// Axis speeds named by the motion profiles the tree uses (`<X>Fast</X>`):
/// MM4 refuses a motion profile whose axis speeds are missing.
fn axis_speeds(files: &crate::model::bundle::Files, uses: &mut Uses) {
    use crate::model::traits::MM4File;
    use crate::model::user::motion::MotionProfileCollection;
    let entry = files
        .workspace
        .iter()
        .find(|e| e.path == "User.MotionProfile.config");
    let parsed = entry.and_then(|e| MotionProfileCollection::from_str(files::text(e).ok()?).ok());
    let named: Vec<String> = parsed
        .into_iter()
        .flat_map(|c| c.profiles)
        .filter(|p| uses.profiles.contains(&p.name))
        .flat_map(|p| [p.x, p.y, p.z, p.z_extend, p.z_retract])
        .filter(|s| !s.is_empty())
        .collect();
    uses.profiles.extend(named);
}

/// Tip types named by the plates and tipboxes the tree uses.
fn labware_tips(data: &InstrumentData, uses: &mut Uses) {
    let plates = data.plates.plates.iter().flatten();
    let boxes = [&data.tipboxes, &data.system_tipboxes]
        .into_iter()
        .flat_map(|c| c.tipboxes.iter().flatten());
    let tips: Vec<String> = plates
        .chain(boxes)
        .filter(|p| uses.labware_ids.contains(&p.id) || uses.labware_names.contains(&p.name))
        .filter_map(|p| p.tip_type.clone())
        .filter(|t| !t.is_empty() && t != "None")
        .collect();
    uses.tiptypes.extend(tips);
}
