//! `Configuration/Lynx.config` and the Warp3 files it names, built from the
//! instrument's rig and the fleet schemas in `parts`. Schemas carry the
//! single-arm fleet's names (`Left`, `XL`, `BarCodeZAxis`, `Head Motor`);
//! each arm renames them to its own.
use crate::mock::{parts, XSD, XSI};
use crate::model::catalog::Part;
use crate::model::configuration::hardware::{Component, Hardware};
use crate::model::configuration::warp3::Warp3Config;
use crate::model::mock::{Dimensions, Head, Layout};
use crate::model::rig::{Arm, Rod};
use std::collections::BTreeMap;

fn arm(name: &str, side: &str, suffix: &str, tools: (Vec<Head>, Vec<Rod>), index: u8) -> Arm {
    let (tools, rods) = tools;
    Arm {
        name: name.to_string(),
        x: format!("X{side}"),
        y: format!("Y{side}"),
        z: format!("Z{side}"),
        barcode: format!("BarCodeZAxis{suffix}"),
        motor: match suffix {
            "" => "Head Motor".to_string(),
            s => format!("Head Motor_{s}"),
        },
        tools,
        rods,
        index,
    }
}

/// One arm, or LM1800's split: SV tools on the Left, the VVP96 on the Right.
pub fn arms(dims: &Dimensions) -> Vec<Arm> {
    let (tools, rods) = (dims.rig.tools.clone(), dims.rig.rods.clone());
    match dims.layout {
        Layout::Left => vec![arm("Left", "L", "", (tools, rods), 0)],
        Layout::Dual => {
            let (sv, vvp): (Vec<Head>, Vec<Head>) = tools.into_iter().partition(|t| t.is_sv());
            vec![
                arm("Left", "L", "Left", (sv, rods), 0),
                arm("Right", "R", "Right", (vvp, Vec::new()), 1),
            ]
        }
    }
}

pub fn renames(arm: &Arm) -> BTreeMap<&'static str, String> {
    BTreeMap::from([
        ("Left", arm.name.clone()),
        ("XL", arm.x.clone()),
        ("YL", arm.y.clone()),
        ("ZL", arm.z.clone()),
        ("BarCodeZAxis", arm.barcode.clone()),
        ("Head Motor", arm.motor.clone()),
        // Schemas seen only on LM1800 (MagRods) carry its dual-arm names.
        ("BarCodeZAxisLeft", arm.barcode.clone()),
        ("Head Motor_Left", arm.motor.clone()),
    ])
}

/// Rename whole values, else tokens between `,` `.` and spaces.
pub fn rename(value: &str, map: &BTreeMap<&'static str, String>) -> String {
    if let Some(v) = map.get(value) {
        return v.clone();
    }
    let mut out = String::new();
    let mut token = String::new();
    for ch in value.chars().chain(std::iter::once('\0')) {
        if matches!(ch, ',' | '.' | ' ' | '\0') {
            out.push_str(map.get(token.as_str()).map_or(token.as_str(), |v| v));
            token.clear();
            if ch != '\0' {
                out.push(ch);
            }
        } else {
            token.push(ch);
        }
    }
    out
}

/// Bump the last octet of an `a.b.c.d[,port]` address by `n`.
fn shift_ip(value: &str, n: u8) -> String {
    let (ip, port) = value
        .split_once(',')
        .map_or((value, None), |(a, b)| (a, Some(b)));
    let Some((head, last)) = ip.rsplit_once('.') else {
        return value.to_string();
    };
    let Ok(octet) = last.parse::<u8>() else {
        return value.to_string();
    };
    let shifted = format!("{head}.{}", octet.saturating_add(n));
    port.map_or(shifted.clone(), |p| format!("{shifted},{p}"))
}

fn record(part: Option<&Part>, arm: &Arm, ip_step: u8) -> Component {
    let map = renames(arm);
    part.map(|p| p.keys)
        .unwrap_or_default()
        .iter()
        .map(|(k, v)| {
            let mut value = rename(v, &map);
            if *k == "Connection" {
                value = shift_ip(&value, arm.index * ip_step);
            }
            (k.to_string(), value)
        })
        .collect()
}

fn axes(arm: &Arm, barcode_mid: bool) -> Vec<Component> {
    let barcode = if barcode_mid {
        "Axis:BarCode Z Mid"
    } else {
        "Axis:BarCode Z"
    };
    let mut roles = vec!["Axis:X Axis", "Axis:Y Axis", "Axis:Z Axis", barcode];
    if arm.has_motor() {
        roles.insert(3, "Axis:MultiTool");
    }
    roles
        .into_iter()
        .map(|role| record(parts::component(role), arm, 10))
        .collect()
}

fn gripper(arm: &Arm, dual: bool) -> Component {
    let mut c = record(parts::component("Gripper"), arm, 1);
    if dual {
        c.insert("Name".into(), format!("Gripper{}", arm.name));
    }
    c
}

fn arm_record(arm: &Arm, head: Head) -> Component {
    let mut c = record(parts::component("GantryRobotArm"), arm, 0);
    let reference = if arm.tools.contains(&head) {
        head
    } else {
        arm.tools[0]
    };
    c.insert("ReferenceTool".into(), reference.as_str().to_string());
    c
}

pub fn hardware(dims: &Dimensions) -> Hardware {
    let arms = arms(dims);
    let first = &arms[0];
    let mut hw = Hardware {
        xmlns_xsi: Some(XSI.to_string()),
        xmlns_xsd: Some(XSD.to_string()),
        config_dir: parts::CONFIG_DIR.to_string(),
        light_tower: record(parts::component("LightTower"), first, 0),
        custom_components: Some(String::new()),
        ..Hardware::default()
    };
    for arm in &arms {
        hw.gantry_robot_arms.push(arm_record(arm, dims.head));
        hw.axes.extend(axes(arm, dims.rig.barcode_mid));
        for tool in &arm.tools {
            let role = format!("PipetteTool:{}", tool.as_str());
            hw.pipette_tools
                .push(record(parts::component(&role), arm, 0));
        }
        for rod in &arm.rods {
            let role = format!("PipetteTool:{}", rod.as_str());
            hw.pipette_tools
                .push(record(parts::component(&role), arm, 0));
        }
        hw.grippers.push(gripper(arm, arms.len() > 1));
        hw.pipette_tools
            .iter_mut()
            .for_each(super::method::stems::name);
    }
    let part = |role: &str| record(parts::component(role), first, 0);
    hw.barcode_reader = dims.rig.barcode_reader.then(|| part("BarcodeReader"));
    hw.io_board = dims.rig.io_board.then(|| part("IOBoard"));
    use_io(&mut hw);
    // WorkspaceIoLabels names the head motor's CoreLock and PlungerLock outputs;
    // MM4 drops those labels unless the motor has IO on.
    for arm in arms.iter().filter(|a| a.has_motor()) {
        for axis in &mut hw.axes {
            if axis.get("Name") == Some(&arm.motor) {
                axis.insert("UseIO".into(), "true".into());
            }
        }
    }
    hw
}

/// MM4 refuses a workspace whose components name `Lynx.<axis>.<n>` IO on an
/// axis with `UseIO` off, so every axis another component wires to gets it on.
fn use_io(hw: &mut Hardware) {
    let users = hw
        .grippers
        .iter()
        .chain(&hw.pipette_tools)
        .chain(std::iter::once(&hw.light_tower))
        .chain(hw.io_board.iter())
        .chain(hw.barcode_reader.iter());
    let wired: Vec<String> = users
        .flat_map(|c| c.values())
        .flat_map(|v| v.split(','))
        .filter_map(|io| io.trim().strip_prefix("Lynx."))
        .filter_map(|io| io.rsplit_once('.').map(|(axis, _)| axis.to_string()))
        .collect();
    for axis in &mut hw.axes {
        if axis.get("Name").is_some_and(|n| wired.contains(n)) {
            axis.insert("UseIO".into(), "true".into());
        }
    }
}

fn warp3_file(role: &str) -> Warp3Config {
    let keys = parts::warp3(role).map(|p| p.keys).unwrap_or_default();
    Warp3Config(
        keys.iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect(),
    )
}

/// Every Warp3 file `hardware` names, plus the spare head files the fleet keeps.
pub fn warp3(dims: &Dimensions) -> Vec<(String, Warp3Config)> {
    let mut files: BTreeMap<String, Warp3Config> = BTreeMap::new();
    for arm in arms(dims) {
        for (axis, role) in [(&arm.x, "X Axis"), (&arm.y, "Y Axis"), (&arm.z, "Z Axis")] {
            files.insert(format!("{axis} Axis.xml"), warp3_file(role));
        }
    }
    let barcode = if dims.rig.barcode_mid {
        "BarCode Z Mid"
    } else {
        "BarCode Z"
    };
    files.insert(format!("{barcode}.xml"), warp3_file(barcode));
    let tools = &dims.rig.tools;
    if arms(dims).iter().any(Arm::has_motor) {
        files.insert("MultiTool.xml".into(), warp3_file("MultiTool"));
    }
    if tools.iter().any(|t| t.channels() == 96) {
        files.insert("96 Head.xml".into(), warp3_file("96 Head"));
    }
    if tools.contains(&Head::Sv384) {
        files.insert("384 Head.xml".into(), warp3_file("384 Head"));
    }
    files.into_iter().collect()
}
