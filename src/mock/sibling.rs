//! Sibling rules: instrument `k > 1` agrees with the first on everything
//! that blocks an import and differs only where a `--with` flag says.
use crate::mock::dims::{fit, With};
use crate::mock::errors::MockError;
use crate::model::mock::{Dimensions, Head, Naming};

pub fn pair(
    first: Option<&Dimensions>,
    with: &With,
    dims: &mut Dimensions,
) -> Result<(), MockError> {
    let tools = sibling_tools(with)?;
    let Some(first) = first else {
        if with.flag("missing-device") && dims.devices.is_empty() {
            dims.devices.push("LiCONiC".to_string());
        }
        return Ok(());
    };
    dims.head = first.head;
    dims.rig = first.rig.clone();
    dims.layout = first.layout;
    // Siblings are plain instruments: integration devices stay on the first.
    dims.devices.clear();
    if with.flag("renamed-locations") {
        dims.naming = Naming::ALL
            .into_iter()
            .find(|n| *n != first.naming)
            .unwrap_or(first.naming);
        dims.locations = dims.locations.max(first.locations);
    }
    // `sibling-tools=96SV`: the sibling carries other pipette tools, so a
    // method of the first meets a head it was not written for.
    if let Some(tools) = tools {
        dims.head = tools[0];
        dims.rig.tools = tools;
        fit(dims);
    }
    Ok(())
}

fn sibling_tools(with: &With) -> Result<Option<Vec<Head>>, MockError> {
    let Some(list) = with.value("sibling-tools") else {
        return Ok(None);
    };
    let tools: Option<Vec<Head>> = list.split('+').map(Head::parse).collect();
    match tools {
        Some(tools) if !tools.is_empty() => Ok(Some(tools)),
        _ => Err(MockError::BadWith(format!("sibling-tools={list}"))),
    }
}
