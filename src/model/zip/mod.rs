//! Zip archive support for loading workspaces and instruments.
//!
//! This module provides functionality to load MM4 configuration files directly from
//! zip archives without extracting them to disk first.

mod errors;
mod finder;
mod folder;
mod loader;

/// Every instrument is read into memory, from a zip or a packed folder.
type Archive = zip::ZipArchive<std::io::Cursor<Vec<u8>>>;

pub use errors::ZipError;
pub use finder::active_system_file;
pub use folder::{entries, entries_deferring, pack, pack_entries, Walked};
pub use loader::{InstrumentData, ZipLoader};

/// Load full instrument data (workspace, worktables, labware, tips) from a zip file path
pub fn load_instrument_from_zip<P: AsRef<std::path::Path>>(
    path: P,
) -> Result<InstrumentData, ZipError> {
    let mut loader = ZipLoader::new(path)?;
    loader.load_instrument()
}

/// Load workspace from zip file path
pub fn load_workspace_from_zip<P: AsRef<std::path::Path>>(
    path: P,
) -> Result<crate::model::workspace::MM4Workspace, ZipError> {
    let mut loader = ZipLoader::new(path)?;
    loader.load_workspace()
}

/// Load hardware config from zip file path  
pub fn load_hardware_from_zip<P: AsRef<std::path::Path>>(
    path: P,
) -> Result<crate::model::configuration::hardware::Hardware, ZipError> {
    let mut loader = ZipLoader::new(path)?;
    loader.load_hardware()
}
