//! `Configuration/<Device>.config` for each integration device a workspace
//! declares, from the fleet schemas in `parts` (`Device:<file stem>`). MM4
//! refuses a workspace whose device has no config file
//! (tests/data/mm4/MK101-liconic-workspace.log).
use crate::mock::parts::COMPONENTS;
use crate::model::catalog::Part;
use crate::model::mock::Dimensions;

/// (path under the workspace root, bytes) per declared integration device.
pub fn files(dims: &Dimensions, root: &str) -> Vec<(String, Vec<u8>)> {
    dims.devices
        .iter()
        .filter_map(|device| {
            let part = COMPONENTS.iter().find(|p| {
                p.role
                    .strip_prefix("Device:")
                    .is_some_and(|stem| stem.eq_ignore_ascii_case(device))
            })?;
            let stem = &part.role["Device:".len()..];
            let path = format!("{root}/Configuration/{stem}.config");
            Some((path, body(part, dims.runnable).into_bytes()))
        })
        .collect()
}

/// The fleet's layout: one `<Component>` of simple elements, CRLF. A
/// runnable workspace keeps test mode off the hardware.
fn body(part: &Part, runnable: bool) -> String {
    let mut lines = vec![
        r#"<?xml version="1.0" encoding="utf-8"?>"#.to_string(),
        r#"<DynamicDevices.Components xmlns:xsi="http://www.w3.org/2001/XMLSchema-instance""#
            .to_string(),
        r#"xmlns:xsd="http://www.w3.org/2001/XMLSchema">"#.to_string(),
        "<Component>".to_string(),
    ];
    for (key, value) in part.keys {
        let value = match *key {
            "ExecuteInTestMode" if runnable => "false",
            _ => value,
        };
        lines.push(format!("<{key}>{value}</{key}>"));
    }
    lines.extend(["</Component>", "</DynamicDevices.Components>", ""].map(String::from));
    lines.join("\r\n")
}
