//! After an import: the installed tree lowered to MIR against the workspace
//! it landed in, kept under `.lynxer/mir/`, what the check finds in it, and
//! where it does other work than the MIR the bundle carries from its source.
//! Findings and differences are reported, never blocking.
use super::errors::InstallError;
use crate::model::install::Install;
use crate::model::manifest::MIR;
use std::io::Read;
use std::path::{Path, PathBuf};

/// What the check makes of an installed tree.
pub type Checked = (PathBuf, Vec<lynx_mir::Finding>, Vec<lynx_mir::Difference>);

/// Where the MIR of the installed method lives, the check's findings, and
/// its differences from the source MIR in `bundle` (none when the bundle
/// carries none); `None` when the install names no method.
pub fn check(
    bundle: &Path,
    dest: &Path,
    install: &Install,
) -> Result<Option<Checked>, InstallError> {
    let landed = install.landed.get(&install.method);
    let Some(at) = landed
        .map(|l| l.at.clone())
        .or(Some(install.method.clone()))
    else {
        return Ok(None);
    };
    if at.is_empty() {
        return Ok(None);
    }
    let method = at.strip_prefix("Methods/").unwrap_or(&at);
    let program = crate::export::mir(dest, method)?;
    let stem = Path::new(method).with_extension("mir");
    let path = dest.join(".lynxer/mir").join(stem);
    std::fs::create_dir_all(path.parent().expect("under .lynxer/mir"))?;
    std::fs::write(&path, lynx_mir::to_json(&program))?;
    let differences = carried(bundle).map(|source| lynx_mir::compare(&source, &program));
    Ok(Some((
        path,
        lynx_mir::check(&program),
        differences.unwrap_or_default(),
    )))
}

/// The source MIR a bundle carries, when it carries one this lynxer reads.
fn carried(bundle: &Path) -> Option<lynx_mir::Program> {
    let file = std::fs::File::open(bundle).ok()?;
    let mut archive = zip::ZipArchive::new(file).ok()?;
    let suffix = format!("/{MIR}");
    let names = { archive.file_names() }.map(str::to_string);
    let name = { names }.find(|n| n == MIR || n.ends_with(&suffix))?;
    let mut text = String::new();
    archive
        .by_name(&name)
        .ok()?
        .read_to_string(&mut text)
        .ok()?;
    let program = lynx_mir::from_json(&text).ok()?;
    (program.version == lynx_mir::VERSION).then_some(program)
}
