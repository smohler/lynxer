//! Load and unload methods for every Head Motor tool (SV heads, MagRods): the sub-methods
//! `Lynx.config` names as each tool's LoadToolMethod and UnloadToolMethod,
//! and MM4 runs on `Load Tool(<head>)`. The steps follow the fleet's tool
//! change (LM400, LM500): lock the core and plunger, drive over the tool
//! holder parked at the head's location, couple, set and initialize the tool.
use super::context::{Binding, Context};
use super::steps::Filler;
use crate::mock::catalog::command;
use crate::mock::{labware, rig, worktable};
use crate::model::method::{LabwareStack, LabwareStackElem, MM4Method, Step, WorktableResourceMap};
use crate::model::mock::{Head, Instrument, Layout};
use crate::model::rig::Arm;
use rand::Rng;

/// Instance name of the tool holder in every tool-change method.
pub const HOLDER: &str = "Tool Holder_01";

/// One step: catalog command, parameter overrides, and the axis whose
/// per-axis block replaces the catalog's `ZL.` block.
struct Op(String, Vec<(&'static str, String)>, Option<String>);

fn axis(name: &str, axis: &str, position: &str) -> Op {
    let key = "ZL.positionOrOffset";
    Op(
        name.into(),
        vec![(key, position.to_string())],
        Some(axis.to_string()),
    )
}

fn output(name: &str, on: bool) -> Op {
    let state = if on { "True" } else { "False" };
    Op(
        "Set Output".into(),
        vec![("outputName", name.into()), ("stateActive", state.into())],
        None,
    )
}

fn plain(name: impl Into<String>, overrides: Vec<(&'static str, String)>) -> Op {
    Op(name.into(), overrides, None)
}

fn wait() -> Op {
    plain(
        "Wait",
        vec![
            ("Duration", "2".into()),
            ("DurationVariable", String::new()),
        ],
    )
}

/// Straight over the parked holder, `height` above it.
fn holder_at(height: &str) -> Vec<(&'static str, String)> {
    vec![
        ("plate", HOLDER.into()),
        ("xOffset", "0".into()),
        ("yOffset", "0".into()),
        ("height", height.into()),
    ]
}

fn guard(arm: &Arm, value: &str) -> Op {
    plain(
        "If",
        vec![
            ("VariableName", format!("Lynx.{}.CurrentTool", arm.name)),
            ("VariableValue", value.into()),
            ("Operator", "Matches".into()),
        ],
    )
}

/// Steps only an SV head has catalog commands for (no MagRod method exists
/// in the fleet, so rods couple without them).
fn sv_steps(sv: Option<Head>, height: &str, selected: Option<&str>, init: bool) -> Vec<Op> {
    let Some(head) = sv else {
        return Vec::new();
    };
    let h = head.as_str();
    let mut out = vec![plain(format!("Move To Plate({h})"), holder_at(height))];
    if let Some(tool) = selected {
        out.push(plain(
            format!("Set Tool Type({h})"),
            vec![("selectedTool", tool.into())],
        ));
    }
    if init {
        out.push(plain(
            format!("Initialize Tool({h})"),
            vec![("selectedTool", h.into())],
        ));
    }
    out
}

fn load_ops(arm: &Arm, tool: &str, sv: Option<Head>) -> Vec<Op> {
    let mut ops = vec![
        // A fresh arm reports no tool as "None" (LM400, LM500 Load methods).
        guard(arm, "None"),
        axis("Move Axis", &arm.barcode, "1"),
        output("CoreLock", true),
        output("PlungerLock", true),
    ];
    ops.extend(sv_steps(sv, "10", None, false));
    ops.extend([
        axis("Move Axis Relative", &arm.z, "-18"),
        output("CoreLock", false),
        wait(),
        axis("Move Axis Relative", &arm.z, "10"),
        axis("Move Axis", &arm.motor, "-61"),
        output("PlungerLock", false),
    ]);
    ops.extend(sv_steps(sv, "10", Some(tool), true).into_iter().skip(1));
    ops.extend([
        axis("Move Axis", &arm.z, "-10"),
        plain("End If", Vec::new()),
    ]);
    ops
}

fn unload_ops(arm: &Arm, tool: &str, sv: Option<Head>) -> Vec<Op> {
    let mut ops = vec![guard(arm, tool), axis("Move Axis", &arm.barcode, "1")];
    ops.extend(sv_steps(sv, "20", None, false));
    ops.extend([
        axis("Move Axis", &arm.motor, "-60"),
        output("PlungerLock", true),
        wait(),
        axis("Move Axis Relative", &arm.z, "-13"),
        output("CoreLock", true),
        wait(),
        axis("Move Axis", &arm.z, "-10"),
    ]);
    ops.extend(sv_steps(sv, "20", Some("None"), false).into_iter().skip(1));
    ops.push(plain("End If", Vec::new()));
    ops
}

/// Rename the catalog's `ZL.` parameter block to `axis`.
fn retarget(mut step: Step, axis: &str) -> Step {
    if let Some(dict) = &mut step.properties.parameters {
        for item in &mut dict.items.items {
            if let Some(name) = item.simple.first_mut() {
                if let Some(rest) = name.value.strip_prefix("ZL.") {
                    name.value = format!("{axis}.{rest}");
                }
            }
        }
    }
    step
}

fn steps<R: Rng>(filler: &mut Filler<'_, R>, ops: Vec<Op>) -> Vec<Step> {
    ops.into_iter()
        .map(|Op(name, overrides, target)| {
            let cmd = command(&name).unwrap_or_else(|| panic!("catalog lacks {name}"));
            let step = filler.step(cmd, &overrides);
            match target {
                Some(axis) => retarget(step, &axis),
                None => step,
            }
        })
        .collect()
}

fn holder_map(ctx: &Context, inst: &Instrument, park: String) -> Binding {
    let holder = labware::holder(&inst.plates);
    let map = WorktableResourceMap {
        worktable_name: ctx.worktable.to_string(),
        device_name: "Lynx".to_string(),
        is_runtime: false,
        use_links: None,
        stacks: vec![LabwareStack {
            location_name: park,
            elements: vec![LabwareStackElem {
                name: HOLDER.to_string(),
                barcode_id: String::new(),
                labware_name: holder.0,
                labware_id: holder.1,
                category: "Plate".to_string(),
            }],
        }],
    };
    Binding {
        map,
        instances: vec![(HOLDER.to_string(), "Plate".to_string())],
        wells: Default::default(),
    }
}

/// The method stem `Lynx.config` names for `tool` under `key`, so the file
/// MM4 looks for and the file written are the same by construction.
fn named(inst: &Instrument, tool: &str, key: &str) -> String {
    inst.hardware
        .pipette_tools
        .iter()
        .find(|t| t.get("Name").map(String::as_str) == Some(tool))
        .and_then(|t| t.get(key).cloned())
        .unwrap_or_else(|| panic!("Lynx.config names no {key} for {tool}"))
}

/// (tool name, park location, SV head) for every tool on the Head Motor.
fn motor_tools(inst: &Instrument, arm: &Arm) -> Vec<(String, String, Option<Head>)> {
    let dims = &inst.dims;
    let sv = arm.tools.iter().filter(|t| t.is_sv());
    let sv = sv.map(|h| (h.as_str().to_string(), worktable::park(dims, *h), Some(*h)));
    let rods = arm.rods.iter();
    let rods = rods.map(|r| (r.as_str().to_string(), worktable::rod_park(dims, *r), None));
    sv.chain(rods).collect()
}

/// (stem, method) for every Head Motor tool's load and unload.
pub fn methods(rng: &mut impl Rng, inst: &Instrument) -> Vec<(String, MM4Method)> {
    let arm = rig::arms(&inst.dims).remove(0);
    // A dual rig parks its Head Motor tools on the Left arm's worktable, not
    // on the method head's (VVP96 rides Right).
    let mut left = inst.clone();
    if inst.dims.layout == Layout::Dual {
        if let Some(sv) = arm.tools.iter().find(|t| t.is_sv()) {
            left.dims.head = *sv;
        }
    }
    let ctx = Context::new(&left);
    let mut out = Vec::new();
    for (tool, park, sv) in motor_tools(inst, &arm) {
        let binding = holder_map(&ctx, inst, park);
        let mut filler = Filler::new(rng, &ctx, &binding, false);
        let pairs = [
            ("LoadToolMethod", load_ops(&arm, &tool, sv)),
            ("UnloadToolMethod", unload_ops(&arm, &tool, sv)),
        ];
        for (key, ops) in pairs {
            let body = steps(&mut filler, ops);
            let method = super::build::assemble(body, &binding.map, false);
            out.push((named(inst, &tool, key), method));
        }
    }
    out
}
