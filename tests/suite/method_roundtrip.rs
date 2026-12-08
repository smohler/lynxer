//! Round-trip coverage for the method writer: parse -> export -> re-parse
//! must preserve the full method structure.

use lynxer::model::method::MM4Method;
use lynxer::model::zip::ZipLoader;
use std::path::PathBuf;

fn data_path(rel: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(rel)
}

fn assert_roundtrip(method: &MM4Method, label: &str) {
    assert!(method.step_count() > 0, "{label}: no steps parsed");
    let xml = method.to_xml_string();
    let reparsed = MM4Method::from_str(&xml)
        .unwrap_or_else(|e| panic!("{label}: exported XML failed to re-parse: {e}"));
    assert_eq!(method, &reparsed, "{label}: round-trip changed the method");
}

#[test]
fn test_toolbox_methods_roundtrip() {
    for file in [
        "tests/data/methods/wh3vv2b7ovqg.met",
        "tests/data/methods/y3vsgdewhgr3.met",
    ] {
        let method = MM4Method::from_file(data_path(file)).expect("parse method");
        assert_roundtrip(&method, file);
    }
}

#[test]
fn test_toolbox_method_captures_resource_maps_and_properties() {
    let method =
        MM4Method::from_file(data_path("tests/data/methods/wh3vv2b7ovqg.met")).expect("parse");

    // Method-level simple properties (previously dropped by the parser).
    assert!(method.get_property("Description").is_some());
    assert_eq!(method.get_property("SMTPPort"), Some("587"));

    // The WorktableResourceMaps snapshot: one Left-worktable map with the
    // (hashed) PCR plate at lynx_730i_alpha_1.
    assert_eq!(method.resource_maps.len(), 1);
    let map = &method.resource_maps[0];
    assert_eq!(map.worktable_name, "Left");
    assert_eq!(map.device_name, "Lynx");
    assert_eq!(map.stacks.len(), 14);
    let stack = map
        .stacks
        .iter()
        .find(|s| s.location_name == "lynx_730i_alpha_1")
        .expect("stack at lynx_730i_alpha_1");
    assert_eq!(stack.elements.len(), 1);
    assert_eq!(stack.elements[0].labware_name, "zirnpl8osrld");
    assert_eq!(
        stack.elements[0].labware_id,
        "7b46fb06-1a9c-402a-900a-dca79291dc3b"
    );

    // Resource-map complexes must not leak into the steps collection.
    for step in method.steps() {
        assert!(
            step.command_name().is_some(),
            "step without CommandName leaked into steps: {:?}",
            step
        );
    }
}

/// Every real method shipped inside the LM100/LO1000 archives must round-trip.
#[test]
fn test_zip_methods_roundtrip() {
    for zip in ["instruments/LM100.zip", "instruments/LO1000.zip"] {
        let path = data_path("tests/data").join(zip);
        let mut loader = ZipLoader::new(&path).expect("open zip");
        let entries = loader.find_method_entries();
        assert!(!entries.is_empty(), "{zip}: no methods found");
        for entry in entries {
            let method = loader
                .load_method(&entry)
                .unwrap_or_else(|e| panic!("{entry}: parse failed: {e}"));
            assert_roundtrip(&method, &entry);
        }
    }
}
