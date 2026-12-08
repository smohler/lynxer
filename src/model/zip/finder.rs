//! File discovery utilities for zip archives.
//!
//! Real archives nest entries under `"<Instrument>/..."` (e.g.
//! `LM100/Configuration/Lynx.Left.Worktable.config`), so all matching here is
//! suffix-based, never prefix-based.

use super::Archive;
use crate::model::configuration::worktable::WorktableKind;

/// Helper functions for finding specific types of files in zip archives
pub struct ZipFileFinder;

impl ZipFileFinder {
    /// Find the main workspace config file (Workspace.config)
    pub fn find_workspace_file(archive: &mut Archive) -> Option<String> {
        Self::list_entries(archive)
            .into_iter()
            .find(|name| name.ends_with("Workspace.config"))
    }

    /// Find all worktable config files, classified by kind.
    ///
    /// Matches `*.Worktable.config` (e.g. `Lynx.Left.Worktable.config`); the
    /// sibling `*.Worktable.ToolFilter.config` files do not match this suffix.
    pub fn find_worktable_files(archive: &mut Archive) -> Vec<(WorktableKind, String)> {
        Self::list_entries(archive)
            .into_iter()
            .filter(|name| name.ends_with(".Worktable.config"))
            .filter_map(|name| WorktableKind::from_entry_name(&name).map(|kind| (kind, name)))
            .collect()
    }

    /// Find the hardware config file (Lynx.config).
    pub fn find_hardware_file(archive: &mut Archive) -> Option<String> {
        Self::list_entries(archive)
            .into_iter()
            .find(|name| name.ends_with("/Lynx.config") || name == "Lynx.config")
    }

    /// Find the instrument's user labware definitions (User.Labware.config).
    pub fn find_labware_file(archive: &mut Archive) -> Option<String> {
        Self::list_entries(archive)
            .into_iter()
            .find(|name| name.ends_with("User.Labware.config"))
    }

    /// Find the instrument's user tip type definitions (User.TipType.config).
    pub fn find_tiptype_file(archive: &mut Archive) -> Option<String> {
        Self::list_entries(archive)
            .into_iter()
            .find(|name| name.ends_with("User.TipType.config"))
    }

    /// Find the instrument's user tipbox definitions (User.TipboxType.config).
    pub fn find_tipbox_file(archive: &mut Archive) -> Option<String> {
        Self::list_entries(archive)
            .into_iter()
            .find(|name| name.ends_with("User.TipboxType.config"))
    }

    /// Find the active system tipbox definition files
    /// (`ProgramData/Labware/DD*.TipboxType.config`), skipping old/backup copies.
    pub fn find_system_tipbox_files(archive: &mut Archive) -> Vec<String> {
        Self::find_system_labware_files(archive, ".TipboxType.config")
    }

    /// Find the active system tip type definition files
    /// (`ProgramData/Labware/DD*.TipType.config`), skipping old/backup copies.
    pub fn find_system_tiptype_files(archive: &mut Archive) -> Vec<String> {
        Self::find_system_labware_files(archive, ".TipType.config")
    }

    fn find_system_labware_files(archive: &mut Archive, suffix: &str) -> Vec<String> {
        Self::list_entries(archive)
            .into_iter()
            .filter(|name| {
                let Some(rest) = name.strip_prefix("ProgramData/Labware/") else {
                    return false;
                };
                active_system_file(rest, suffix)
            })
            .collect()
    }

    /// Find all method files under the instrument's `Methods/` folder.
    pub fn find_method_files(archive: &mut Archive) -> Vec<String> {
        Self::list_entries(archive)
            .into_iter()
            .filter(|name| name.contains("/Methods/") && name.to_lowercase().ends_with(".met"))
            .collect()
    }
}

impl ZipFileFinder {
    fn list_entries(archive: &mut Archive) -> Vec<String> {
        let mut entries = Vec::new();
        for i in 0..archive.len() {
            if let Ok(file) = archive.by_index(i) {
                entries.push(file.name().to_string());
            }
        }
        entries
    }
}

/// Whether `name`, a path under `ProgramData/Labware/`, is an active system
/// definition file ending in `suffix`: not in a subfolder, not an old copy.
pub fn active_system_file(name: &str, suffix: &str) -> bool {
    name.ends_with(suffix) && !name.contains('/') && !name.contains("old")
}
