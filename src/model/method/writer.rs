//! XML writer for Lynx methods: serializes an `MM4Method` back into the same
//! `Complex`/`Properties`/`Simple` shape the manual reader parses.

use super::resource::WorktableResourceMap;
use super::{MM4Method, Step};
use quick_xml::escape::escape;
use std::fmt::Write as _;
use std::path::Path;

const RM_COMPLEX_TYPE: &str =
    "MethodManager.Core.Domain.MMWorktableResourceMap, MethodManager.Core";
const RM_STACKS_TYPE: &str = "System.Collections.Generic.List`1[[MethodManager.Core.Domain.MMLabwareStack, MethodManager.Core]], mscorlib";

impl MM4Method {
    /// Serialize the method to the .met XML format.
    pub fn to_xml_string(&self) -> String {
        let mut out = String::new();
        let _ = write!(
            out,
            "<Complex name=\"{}\" type=\"{}\">\n  <Properties>\n",
            escape(&self.name),
            escape(&self.method_type)
        );

        // Real files put the "Name" property before the collections and every
        // other method-level property after them; mirror that layout.
        let (head, tail): (Vec<_>, Vec<_>) = self
            .properties
            .simple_properties
            .iter()
            .partition(|prop| prop.name == "Name");
        for prop in head {
            let _ = writeln!(out, "    {}", simple(&prop.name, &prop.value));
        }

        for collection in &self.properties.collections {
            write_steps_collection(&mut out, &collection.name, &collection.items.steps);
        }
        if !self.resource_maps.is_empty() {
            write_resource_maps(&mut out, &self.resource_maps);
        }

        for prop in tail {
            let _ = writeln!(out, "    {}", simple(&prop.name, &prop.value));
        }

        out.push_str("  </Properties>\n</Complex>");
        out
    }

    /// Write the method to a .met file.
    pub fn to_file<P: AsRef<Path>>(&self, path: P) -> std::io::Result<()> {
        std::fs::write(path, self.to_xml_string())
    }
}

fn bool_str(value: bool) -> &'static str {
    if value {
        "True"
    } else {
        "False"
    }
}

fn simple(name: &str, value: &str) -> String {
    format!(
        "<Simple name=\"{}\" value=\"{}\" />",
        escape(name),
        escape(value)
    )
}

fn write_steps_collection(out: &mut String, name: &str, steps: &[Step]) {
    let _ = write!(
        out,
        "    <Collection name=\"{}\">\n      <Properties>\n        {}\n      </Properties>\n      <Items>\n",
        escape(name),
        simple("Capacity", &steps.len().to_string())
    );
    for step in steps {
        out.push_str("        <Complex>\n          <Properties>\n");
        for prop in &step.properties.simple_properties {
            let _ = writeln!(out, "            {}", simple(&prop.name, &prop.value));
        }
        if let Some(dict) = &step.properties.parameters {
            out.push_str("            <Dictionary name=\"Parameters\">\n              <Items>\n");
            for item in &dict.items.items {
                out.push_str("                <Item>\n");
                for param in &item.simple {
                    if param.is_null {
                        out.push_str("                  <Null />\n");
                        continue;
                    }
                    match &param.param_type {
                        Some(ty) => {
                            let _ = writeln!(
                                out,
                                "                  <Simple type=\"{}\" value=\"{}\" />",
                                escape(ty),
                                escape(&param.value)
                            );
                        }
                        None => {
                            let _ = writeln!(
                                out,
                                "                  <Simple value=\"{}\" />",
                                escape(&param.value)
                            );
                        }
                    }
                }
                out.push_str("                </Item>\n");
            }
            out.push_str("              </Items>\n            </Dictionary>\n");
        }
        out.push_str("          </Properties>\n        </Complex>\n");
    }
    out.push_str("      </Items>\n    </Collection>\n");
}

fn write_resource_maps(out: &mut String, maps: &[WorktableResourceMap]) {
    let _ = write!(
        out,
        "    <Collection name=\"WorktableResourceMaps\">\n      <Properties>\n        {}\n      </Properties>\n      <Items>\n",
        simple("Capacity", &maps.len().to_string())
    );
    for map in maps {
        let _ = write!(
            out,
            "        <Complex type=\"{}\">\n          <Properties>\n            <Collection name=\"ResourceStacks\" type=\"{}\">\n              <Properties>\n                {}\n              </Properties>\n              <Items>\n",
            escape(RM_COMPLEX_TYPE),
            escape(RM_STACKS_TYPE),
            simple("Capacity", &map.stacks.len().to_string())
        );
        for stack in &map.stacks {
            out.push_str("                <Complex>\n                  <Properties>\n");
            let _ = write!(
                out,
                "                    <Collection name=\"LabwareStackElems\">\n                      <Properties>\n                        {}\n                      </Properties>\n",
                simple("Capacity", &stack.elements.len().to_string())
            );
            if stack.elements.is_empty() {
                out.push_str("                      <Items />\n");
            } else {
                out.push_str("                      <Items>\n");
                for elem in &stack.elements {
                    out.push_str("                        <Complex>\n                          <Properties>\n");
                    for (name, value) in [
                        ("Name", &elem.name),
                        ("BarcodeId", &elem.barcode_id),
                        ("LabwareName", &elem.labware_name),
                        ("LabwareId", &elem.labware_id),
                        ("Category", &elem.category),
                    ] {
                        let _ =
                            writeln!(out, "                            {}", simple(name, value));
                    }
                    out.push_str("                          </Properties>\n                        </Complex>\n");
                }
                out.push_str("                      </Items>\n");
            }
            out.push_str("                    </Collection>\n");
            let _ = writeln!(
                out,
                "                    {}",
                simple("LocationName", &stack.location_name)
            );
            out.push_str("                  </Properties>\n                </Complex>\n");
        }
        out.push_str("              </Items>\n            </Collection>\n");
        let _ = writeln!(
            out,
            "            {}",
            simple("WorktableName", &map.worktable_name)
        );
        let _ = writeln!(
            out,
            "            {}",
            simple("DeviceName", &map.device_name)
        );
        let _ = writeln!(
            out,
            "            {}",
            simple("IsRuntime", bool_str(map.is_runtime))
        );
        if let Some(use_links) = map.use_links {
            let _ = writeln!(
                out,
                "            {}",
                simple("UseLinks", bool_str(use_links))
            );
        }
        out.push_str("          </Properties>\n        </Complex>\n");
    }
    out.push_str("      </Items>\n    </Collection>\n");
}
