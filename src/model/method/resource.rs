//! A method's snapshot of which labware sits at which named worktable
//! location on the source instrument (`WorktableResourceMaps` in the .met XML).

use arbitrary::Arbitrary;
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

/// One `MMWorktableResourceMap`: the labware layout of one worktable variant.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Arbitrary, Default)]
pub struct WorktableResourceMap {
    pub worktable_name: String,
    pub device_name: String,
    pub is_runtime: bool,
    /// `UseLinks` property; only newer (dual-worktable) exports write it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub use_links: Option<bool>,
    pub stacks: Vec<LabwareStack>,
}

/// One `MMLabwareStack`: the labware stacked at a single named location.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Arbitrary, Default)]
pub struct LabwareStack {
    pub location_name: String,
    pub elements: Vec<LabwareStackElem>,
}

/// One element of a labware stack, referencing a labware definition by GUID.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Arbitrary, Default)]
pub struct LabwareStackElem {
    #[serde(rename = "Name")]
    pub name: String,
    #[serde(rename = "BarcodeId")]
    pub barcode_id: String,
    #[serde(rename = "LabwareName")]
    pub labware_name: String,
    #[serde(rename = "LabwareId")]
    pub labware_id: String,
    #[serde(rename = "Category")]
    pub category: String,
}

impl WorktableResourceMap {
    /// Every labware definition GUID this map references.
    pub fn labware_ids(&self) -> BTreeSet<&str> {
        self.stacks
            .iter()
            .flat_map(|stack| stack.elements.iter())
            .filter(|elem| !elem.labware_id.is_empty())
            .map(|elem| elem.labware_id.as_str())
            .collect()
    }
}
