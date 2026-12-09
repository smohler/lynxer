//! The pipetting heads a workspace has, read from its
//! `Configuration/Lynx.config` (#21): each PipetteTool by its `Name`, the
//! name a command's parenthetical carries (`Aspirate(24SV_Six)`), with its
//! `TipRows` x `TipColumns` grid; a VVP tool (`MMVvpPipettor`) writes no
//! grid and moves a volume per channel; its `MaxVolume` bounds what a
//! channel holds (smohler/lynxer-archive#67). Where the workspace has no
//! Lynx.config or does not name a head, the usual Lynx heads stand in.
use crate::export::files::text;
use crate::model::bundle::Files;
use crate::model::configuration::hardware::{Component, Hardware};
use crate::model::traits::MM4File;
use lynx_mir::Head;

/// The usual Lynx heads, by the name their commands carry.
const USUAL: [(&str, u32, u32, bool); 4] = [
    ("VVP96", 8, 12, true),
    ("96SV", 8, 12, false),
    ("384SV", 16, 24, false),
    ("24SV", 4, 6, false),
];

/// The heads of the workspace in `files`, then the usual heads it does not
/// name.
pub(crate) fn heads(files: &Files) -> Vec<Head> {
    let mut out: Vec<Head> = tools(files).iter().filter_map(head).collect();
    for (name, rows, cols, independent) in USUAL {
        if !out.iter().any(|h| h.name == name) {
            out.push(Head {
                name: name.to_string(),
                rows,
                cols,
                independent,
                max_volume: None,
            });
        }
    }
    out
}

/// The PipetteTool records of the workspace's Lynx.config, if it has one.
fn tools(files: &Files) -> Vec<Component> {
    let lynx = files
        .workspace
        .iter()
        .find(|e| e.path == "Configuration/Lynx.config");
    let hardware = lynx.and_then(|e| <Hardware as MM4File>::from_str(text(e).ok()?).ok());
    hardware.map(|h| h.pipette_tools).unwrap_or_default()
}

/// One PipetteTool as a head; a VVP tool is 8 x 12.
fn head(tool: &Component) -> Option<Head> {
    let name = tool.get("Name")?.trim().to_string();
    let independent = tool
        .get("Type")
        .is_some_and(|t| t.contains("MMVvpPipettor"));
    let count = |key: &str, usual: u32| {
        let held = tool.get(key).and_then(|v| v.trim().parse().ok());
        held.filter(|n| *n > 0).unwrap_or(usual)
    };
    Some(Head {
        name,
        rows: count("TipRows", 8),
        cols: count("TipColumns", 12),
        independent,
        max_volume: volume(tool),
    })
}

/// The tool's `MaxVolume`: the most one channel holds, in uL.
fn volume(tool: &Component) -> Option<f64> {
    let held = tool.get("MaxVolume")?.trim().parse().ok();
    held.filter(|v: &f64| *v > 0.0)
}

#[cfg(test)]
mod tests {
    use crate::model::bundle::{Entry, Files};

    const LYNX: &str = r#"<?xml version="1.0" encoding="utf-8"?>
<DynamicDevices.Components>
  <_ConfigDir>C:\Lynx</_ConfigDir>
  <PipetteTool>
    <Name>24SV_Six</Name>
    <Type>MMBasicPipettor.MMClassicPipettor</Type>
    <TipRows>4</TipRows>
    <TipColumns>6</TipColumns>
    <MaxVolume>4230</MaxVolume>
  </PipetteTool>
  <PipetteTool>
    <Name>VVP96_Right</Name>
    <Type>MMVvpPipettor.MMVVP</Type>
  </PipetteTool>
  <LightTower>
    <Name>LightTower</Name>
  </LightTower>
</DynamicDevices.Components>"#;

    #[test]
    fn heads_come_from_the_tools_lynx_config_names() {
        let files = Files {
            workspace: vec![Entry {
                path: "Configuration/Lynx.config".to_string(),
                bytes: LYNX.as_bytes().to_vec(),
            }],
            ..Files::default()
        };
        let heads = super::heads(&files);
        let seen: Vec<(&str, u32, u32, bool)> = heads
            .iter()
            .map(|h| (h.name.as_str(), h.rows, h.cols, h.independent))
            .collect();
        assert_eq!(
            seen,
            [
                ("24SV_Six", 4, 6, false),
                ("VVP96_Right", 8, 12, true),
                ("VVP96", 8, 12, true),
                ("96SV", 8, 12, false),
                ("384SV", 16, 24, false),
                ("24SV", 4, 6, false),
            ]
        );
    }

    #[test]
    fn without_a_lynx_config_the_usual_heads_stand_in() {
        let names: Vec<String> = super::heads(&Files::default())
            .into_iter()
            .map(|h| h.name)
            .collect();
        assert_eq!(names, ["VVP96", "96SV", "384SV", "24SV"]);
    }

    #[test]
    fn a_tool_carries_its_max_volume() {
        let files = Files {
            workspace: vec![Entry {
                path: "Configuration/Lynx.config".to_string(),
                bytes: LYNX.as_bytes().to_vec(),
            }],
            ..Files::default()
        };
        let max: Vec<Option<f64>> = super::heads(&files).iter().map(|h| h.max_volume).collect();
        assert_eq!(max[..3], [Some(4230.0), None, None]);
    }
}
