//! Core zip loading functionality.

use crate::model::bundle::Files;
use crate::model::configuration::worktable::{Worktable, WorktableKind};
use crate::model::method::MM4Method;
use crate::model::traits::MM4File;
use crate::model::user::plate::Plates;
use crate::model::user::tips::{TipCollection, TipboxCollection};
use crate::model::workspace::MM4Workspace;
use crate::model::zip::errors::ZipError;
use crate::model::zip::finder::ZipFileFinder;
use crate::model::zip::Archive;

use std::io::{Cursor, Read};
use std::path::Path;
use zip::ZipArchive;

/// Everything the import pipeline needs to know about one instrument.
#[derive(Debug, Clone)]
pub struct InstrumentData {
    pub workspace: MM4Workspace,
    pub worktables: Vec<(WorktableKind, Worktable)>,
    pub plates: Plates,
    pub tiptypes: TipCollection,
    pub tipboxes: TipboxCollection,
    /// Read-only system definitions from `ProgramData/Labware/DD*.TipType.config`.
    pub system_tiptypes: TipCollection,
    /// Read-only system definitions from `ProgramData/Labware/DD*.TipboxType.config`.
    pub system_tipboxes: TipboxCollection,
}

impl InstrumentData {
    pub fn name(&self) -> &str {
        &self.workspace.name
    }

    pub fn worktable(&self, kind: WorktableKind) -> Option<&Worktable> {
        self.worktables
            .iter()
            .find(|(k, _)| *k == kind)
            .map(|(_, wt)| wt)
    }

    /// Look up a labware (plate) definition by GUID.
    pub fn plate(&self, id: &str) -> Option<&crate::model::user::plate::Plate> {
        self.plates
            .plates
            .as_deref()
            .unwrap_or_default()
            .iter()
            .find(|plate| plate.id == id)
    }

    /// Look up a tipbox definition by GUID, in user then system definitions.
    pub fn tipbox(&self, id: &str) -> Option<&crate::model::user::tips::Tipbox> {
        [&self.tipboxes, &self.system_tipboxes]
            .into_iter()
            .flat_map(|c| c.tipboxes.as_deref().unwrap_or_default())
            .find(|tipbox| tipbox.id == id)
    }

    /// Look up a tip type definition by name, in user then system definitions.
    pub fn tiptype(&self, name: &str) -> Option<&crate::model::user::tips::Tip> {
        [&self.tiptypes, &self.system_tiptypes]
            .into_iter()
            .flat_map(|c| c.tips.as_deref().unwrap_or_default())
            .find(|tiptype| tiptype.name == name)
    }
}

/// A wrapper around ZipArchive that provides MM4File loading capabilities
pub struct ZipLoader {
    archive: Archive,
}

impl ZipLoader {
    /// Open an instrument: an export zip, or a live workspace folder (packed
    /// in memory with its sibling `ProgramData/`).
    pub fn new<P: AsRef<Path>>(path: P) -> Result<Self, ZipError> {
        let path = path.as_ref();
        let bytes = match path.is_dir() {
            true => super::folder::pack(path)?,
            false => std::fs::read(path)?,
        };
        let archive = ZipArchive::new(Cursor::new(bytes))?;
        Ok(Self { archive })
    }

    /// Open a workspace already read whole, without reading it again. Only
    /// what [`Self::load_instrument`] parses is packed: methods are left out.
    pub fn from_files(files: &Files) -> Result<Self, ZipError> {
        let prefix = match files.root.is_empty() {
            true => String::new(),
            false => format!("{}/", files.root),
        };
        let is_met = |path: &str| path.to_lowercase().ends_with(".met");
        let workspace = files.workspace.iter().filter(|e| !is_met(&e.path));
        let workspace = workspace.map(|e| (format!("{prefix}{}", e.path), &e.bytes));
        let system = files.system.iter();
        let system = system.map(|e| (format!("ProgramData/{}", e.path), &e.bytes));
        let all: Vec<_> = workspace.chain(system).collect();
        let named = all.iter().map(|(n, b)| (n.as_str(), b.as_slice()));
        let bytes = super::folder::pack_entries(named)?;
        let archive = ZipArchive::new(Cursor::new(bytes))?;
        Ok(Self { archive })
    }

    /// Read a zip entry to a string, stripping any UTF-8 BOM.
    fn read_entry_string(&mut self, entry_name: &str) -> Result<String, ZipError> {
        let mut file = self
            .archive
            .by_name(entry_name)
            .map_err(|_| ZipError::FileNotFound(entry_name.to_string()))?;

        let mut contents = String::new();
        file.read_to_string(&mut contents)?;
        Ok(contents.trim_start_matches('\u{feff}').to_string())
    }

    /// Load an MM4File from a specific entry in the zip archive
    pub fn load_entry<T>(&mut self, entry_name: &str) -> Result<T, ZipError>
    where
        T: MM4File,
    {
        let contents = self.read_entry_string(entry_name)?;
        T::from_str(&contents).map_err(ZipError::from)
    }

    /// Load workspace from zip file, automatically finding the workspace config
    pub fn load_workspace(&mut self) -> Result<MM4Workspace, ZipError> {
        let workspace_file = ZipFileFinder::find_workspace_file(&mut self.archive)
            .ok_or_else(|| ZipError::FileNotFound("workspace config".to_string()))?;

        self.load_entry(&workspace_file)
    }

    /// Load hardware config (Lynx.config) from the zip file.
    pub fn load_hardware(
        &mut self,
    ) -> Result<crate::model::configuration::hardware::Hardware, ZipError> {
        let hardware_file = ZipFileFinder::find_hardware_file(&mut self.archive)
            .ok_or_else(|| ZipError::FileNotFound("Lynx.config".to_string()))?;

        self.load_entry(&hardware_file)
    }

    /// Load every worktable config in the archive, classified by kind.
    pub fn load_worktables(&mut self) -> Result<Vec<(WorktableKind, Worktable)>, ZipError> {
        let files = ZipFileFinder::find_worktable_files(&mut self.archive);
        let mut worktables = Vec::with_capacity(files.len());
        for (kind, name) in files {
            worktables.push((kind, self.load_entry(&name)?));
        }
        Ok(worktables)
    }

    /// Load the instrument's user labware definitions (User.Labware.config).
    pub fn load_labware(&mut self) -> Result<Plates, ZipError> {
        let file = ZipFileFinder::find_labware_file(&mut self.archive)
            .ok_or_else(|| ZipError::FileNotFound("User.Labware.config".to_string()))?;
        self.load_entry(&file)
    }

    /// Load the instrument's user tip type definitions (User.TipType.config).
    pub fn load_tiptypes(&mut self) -> Result<TipCollection, ZipError> {
        let file = ZipFileFinder::find_tiptype_file(&mut self.archive)
            .ok_or_else(|| ZipError::FileNotFound("User.TipType.config".to_string()))?;
        self.load_entry(&file)
    }

    /// Load the instrument's user tipbox definitions (User.TipboxType.config).
    pub fn load_tipboxes(&mut self) -> Result<TipboxCollection, ZipError> {
        let file = ZipFileFinder::find_tipbox_file(&mut self.archive)
            .ok_or_else(|| ZipError::FileNotFound("User.TipboxType.config".to_string()))?;
        self.load_entry(&file)
    }

    /// Load the merged system tip type definitions from ProgramData.
    pub fn load_system_tiptypes(&mut self) -> Result<TipCollection, ZipError> {
        let files = ZipFileFinder::find_system_tiptype_files(&mut self.archive);
        let mut merged = TipCollection::default();
        for file in files {
            let collection: TipCollection = self.load_entry(&file)?;
            if let Some(tips) = collection.tips {
                merged.tips.get_or_insert_with(Vec::new).extend(tips);
            }
        }
        Ok(merged)
    }

    /// Load the merged system tipbox definitions from ProgramData.
    pub fn load_system_tipboxes(&mut self) -> Result<TipboxCollection, ZipError> {
        let files = ZipFileFinder::find_system_tipbox_files(&mut self.archive);
        let mut merged = TipboxCollection::default();
        for file in files {
            let collection: TipboxCollection = self.load_entry(&file)?;
            if let Some(tipboxes) = collection.tipboxes {
                merged
                    .tipboxes
                    .get_or_insert_with(Vec::new)
                    .extend(tipboxes);
            }
        }
        Ok(merged)
    }

    /// List method entries under the instrument's `Methods/` folder.
    pub fn find_method_entries(&mut self) -> Vec<String> {
        ZipFileFinder::find_method_files(&mut self.archive)
    }

    /// Parse a method file from a specific entry in the zip archive.
    pub fn load_method(&mut self, entry_name: &str) -> Result<MM4Method, ZipError> {
        let contents = self.read_entry_string(entry_name)?;
        MM4Method::from_str(&contents).map_err(ZipError::from)
    }

    /// Load everything the import pipeline needs about this instrument.
    pub fn load_instrument(&mut self) -> Result<InstrumentData, ZipError> {
        Ok(InstrumentData {
            workspace: self.load_workspace()?,
            worktables: self.load_worktables()?,
            plates: self.load_labware()?,
            tiptypes: self.load_tiptypes()?,
            tipboxes: self.load_tipboxes()?,
            system_tiptypes: self.load_system_tiptypes()?,
            system_tipboxes: self.load_system_tipboxes()?,
        })
    }
}
