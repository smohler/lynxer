//! The `WorktableResourceMaps` sub-parser. Nesting is fixed-depth:
//! Complex depth 1 = resource map, 2 = labware stack, 3 = stack element.

use super::reader::MethodReader;
use super::state::{Attrs, Tag};
use crate::model::method::resource::{LabwareStack, LabwareStackElem, WorktableResourceMap};
use std::mem::take;

impl MethodReader {
    /// Start events inside the WorktableResourceMaps collection.
    pub(super) fn handle_rm_start(&mut self, tag: Tag, attrs: Attrs) {
        match tag {
            Tag::Collection => self.rm_collection_depth += 1,
            Tag::Complex => {
                self.rm_complex_depth += 1;
                match self.rm_complex_depth {
                    1 => self.current_rm = WorktableResourceMap::default(),
                    2 => self.current_rm_stack = LabwareStack::default(),
                    3 => self.current_rm_elem = LabwareStackElem::default(),
                    _ => {}
                }
            }
            Tag::Simple => self.rm_simple(attrs),
            _ => {}
        }
    }

    fn rm_simple(&mut self, attrs: Attrs) {
        let name = attrs.name.unwrap_or_default();
        let value = attrs.value.unwrap_or_default();
        let (map, elem) = (&mut self.current_rm, &mut self.current_rm_elem);
        match (self.rm_complex_depth, name.as_str()) {
            (1, "WorktableName") => map.worktable_name = value,
            (1, "DeviceName") => map.device_name = value,
            (1, "IsRuntime") => map.is_runtime = value.eq_ignore_ascii_case("true"),
            (1, "UseLinks") => map.use_links = Some(value.eq_ignore_ascii_case("true")),
            (2, "LocationName") => self.current_rm_stack.location_name = value,
            (3, "Name") => elem.name = value,
            (3, "BarcodeId") => elem.barcode_id = value,
            (3, "LabwareName") => elem.labware_name = value,
            (3, "LabwareId") => elem.labware_id = value,
            (3, "Category") => elem.category = value,
            _ => {} // Capacity etc. — recomputed on write
        }
    }

    /// End events inside the WorktableResourceMaps collection.
    pub(super) fn handle_rm_end(&mut self, tag: Tag) {
        match tag {
            Tag::Collection => self.rm_collection_depth -= 1,
            Tag::Complex => {
                match self.rm_complex_depth {
                    1 => {
                        let map = take(&mut self.current_rm);
                        self.current_method.resource_maps.push(map);
                    }
                    2 => self
                        .current_rm
                        .stacks
                        .push(take(&mut self.current_rm_stack)),
                    3 => {
                        let elem = take(&mut self.current_rm_elem);
                        self.current_rm_stack.elements.push(elem);
                    }
                    _ => {}
                }
                self.rm_complex_depth = self.rm_complex_depth.saturating_sub(1);
            }
            _ => {}
        }
    }
}
