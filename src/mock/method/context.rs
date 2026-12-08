//! What a method may name on its instrument, and the resource map that
//! binds labware instances to worktable locations.
use crate::model::configuration::worktable::WorktableKind;
use crate::model::method::{LabwareStack, LabwareStackElem, WorktableResourceMap};
use crate::model::mock::{Head, Instrument, Layout};
use rand::seq::SliceRandom;
use rand::Rng;
use std::collections::BTreeMap;

pub struct Context {
    pub head: Head,
    pub worktable: &'static str,
    /// SBS location names on the bound worktable.
    pub locations: Vec<String>,
    pub waste: Option<String>,
    /// (name, id, category) of every labware definition the instrument has.
    pub labware: Vec<(String, String, String)>,
    pub tips: Vec<String>,
    pub schemes: Vec<String>,
    pub pressures: Vec<String>,
    pub motions: Vec<String>,
    pub axis_speeds: Vec<String>,
    pub gripper_speeds: Vec<String>,
    pub variables: Vec<String>,
    /// Device name -> id.
    pub devices: BTreeMap<String, String>,
    /// Labware name -> well count (rows x cols).
    pub wells: BTreeMap<String, u32>,
    /// `--with runnable`: no scripts, storage moves or outside variables.
    pub runnable: bool,
    /// Largest volume every tip type and the head's tool can take, in ul.
    pub max_volume: u32,
}

/// 80% of the smallest tip type or the tool's `MaxVolume`, whichever is less.
fn max_volume(inst: &Instrument) -> u32 {
    let role = format!("PipetteTool:{}", inst.dims.head.as_str());
    let tool = crate::mock::parts::component(&role)
        .and_then(|p| p.keys.iter().find(|(k, _)| *k == "MaxVolume"))
        .and_then(|(_, v)| v.parse::<f64>().ok())
        .unwrap_or(f64::MAX);
    // System tipboxes for this head can hold the smallest tips (a fleet's
    // shared set has DDX-96-35F), so they count too.
    let channels = format!("-{}-", inst.dims.head.channels());
    let system = inst
        .system
        .iter()
        .filter(|s| !s.decoy)
        .flat_map(|s| s.tips.tips.iter().flatten())
        .filter(|t| t.name.contains(&channels));
    let tip = inst
        .tips
        .tips
        .iter()
        .flatten()
        .chain(system)
        .map(|t| t.volume)
        .fold(f64::MAX, f64::min);
    ((tool.min(tip) * 0.8) as u32).max(2)
}

impl Context {
    pub fn new(inst: &Instrument) -> Context {
        let kind = match inst.dims.layout {
            Layout::Left => WorktableKind::Left,
            // Each arm has its own worktable; a method works on its head's arm,
            // as `rig::arms` lays them.
            Layout::Dual if inst.dims.head.is_sv() => WorktableKind::Left,
            Layout::Dual => WorktableKind::Right,
        };
        let worktable = inst
            .worktables
            .iter()
            .find(|(k, _, _)| *k == kind)
            .map(|(_, wt, _)| wt);
        let slots: Vec<_> = worktable
            .map(|wt| wt.locations.iter().filter(|l| l.length > 0.0).collect())
            .unwrap_or_default();
        let mut labware: Vec<(String, String, String)> = inst
            .plates
            .plates
            .iter()
            .flatten()
            // User tipboxes are shaped for the method head; a tour group for
            // another tool keeps only boxes with a tip per channel of its own.
            .chain(
                inst.tipboxes
                    .tipboxes
                    .iter()
                    .flatten()
                    .filter(|b| b.rows * b.cols == inst.dims.head.channels()),
            )
            .chain(
                inst.system
                    .iter()
                    .filter(|s| !s.decoy)
                    .flat_map(|s| s.tipboxes.tipboxes.iter().flatten())
                    // A fleet's shared set holds every head's tipboxes.
                    .filter(|b| b.rows * b.cols == inst.dims.head.channels()),
            )
            // The tool holder belongs to tool changes, never to random steps.
            .filter(|p| p.name != crate::mock::labware::HOLDER_NAME)
            .map(|p| (p.name.clone(), p.id.clone(), p.category.clone()))
            .collect();
        labware.dedup();
        let parks: Vec<String> = crate::mock::worktable::park_names(&inst.dims)
            .into_iter()
            .flat_map(|n| [n.clone(), format!("Left:{n}")])
            .collect();
        Context {
            wells: inst
                .plates
                .plates
                .iter()
                .flatten()
                .map(|p| (p.name.clone(), (p.rows * p.cols)))
                .collect(),
            runnable: inst.dims.runnable,
            max_volume: max_volume(inst),
            head: inst.dims.head,
            worktable: kind.as_str(),
            locations: slots
                .iter()
                .filter(|l| !l.is_waste && !parks.contains(&l.name))
                .map(|l| l.name.clone())
                .collect(),
            waste: slots.iter().find(|l| l.is_waste).map(|l| l.name.clone()),
            labware,
            tips: inst
                .tips
                .tips
                .iter()
                .flatten()
                .map(|t| t.name.clone())
                .collect(),
            schemes: inst
                .schemes
                .schemes
                .iter()
                .map(|s| s.name.clone())
                .collect(),
            pressures: inst
                .pressures
                .pressures
                .iter()
                .map(|s| s.name.clone())
                .collect(),
            motions: inst
                .motions
                .profiles
                .iter()
                .map(|s| s.name.clone())
                .collect(),
            axis_speeds: inst
                .axis_speeds
                .speeds
                .iter()
                .map(|s| s.name.clone())
                .collect(),
            gripper_speeds: inst
                .gripper_speeds
                .speeds
                .iter()
                .map(|s| s.name.clone())
                .collect(),
            variables: inst
                .variables
                .variables
                .variable
                .iter()
                .map(|v| v.name.clone())
                .collect(),
            devices: inst
                .workspace
                .devices
                .device
                .iter()
                .map(|d| (d.name.clone(), d.id.clone()))
                .collect(),
        }
    }
}

/// The method's `WorktableResourceMaps` entry plus the instance names it
/// introduces, by category.
pub struct Binding {
    pub map: WorktableResourceMap,
    pub instances: Vec<(String, String)>,
    /// Instance name -> well count of its labware.
    pub wells: BTreeMap<String, u32>,
}

const ROLES: &[&str] = &[
    "SOURCE",
    "DEST",
    "TIPS",
    "RESERVOIR",
    "MIX",
    "SAMPLE",
    "BUFFER",
];

/// 12..33 stacks at distinct locations; about 40% hold one labware instance,
/// at least one plate and one tipbox among them. About half the instance
/// names follow `<LabwareName>_NN`, the rest are role names.
pub fn bind(rng: &mut impl Rng, ctx: &Context) -> Binding {
    let mut slots = ctx.locations.clone();
    slots.shuffle(rng);
    let count = rng.gen_range(12..=33).min(slots.len());
    let plates: Vec<_> = ctx
        .labware
        .iter()
        .filter(|(_, _, c)| c == "Plate")
        .collect();
    let tipboxes: Vec<_> = ctx
        .labware
        .iter()
        .filter(|(_, _, c)| c == "Tipbox")
        .collect();
    // Plates a runnable step can reach at offset 0,0 with every channel.
    let fitting: Vec<_> = plates
        .iter()
        .copied()
        .filter(|(name, _, _)| {
            let w = ctx.wells.get(name).copied().unwrap_or(1);
            w == 1 || w >= ctx.head.channels()
        })
        .collect();
    let mut counters: BTreeMap<String, usize> = BTreeMap::new();
    let mut instances = Vec::new();
    let mut wells = BTreeMap::new();
    let mut stacks = Vec::new();
    for (i, location) in slots.into_iter().take(count).enumerate() {
        let pick = match i {
            0 => plates.choose(rng).copied(),
            1 => tipboxes.choose(rng).copied(),
            // Room for multi-plate transfers: a few plates the head fits.
            2..=4 if ctx.runnable => fitting.choose(rng).copied(),
            _ if rng.gen_bool(0.4) => ctx.labware.choose(rng),
            _ => None,
        };
        let elements = match pick {
            Some((labware_name, labware_id, category)) => {
                let n = counters.entry(labware_name.clone()).or_insert(0);
                *n += 1;
                let name = if rng.gen_bool(0.5) {
                    format!("{labware_name}_{n:02}")
                } else {
                    format!(
                        "{}_{}",
                        ROLES.choose(rng).expect("roles"),
                        instances.len() + 1
                    )
                };
                instances.push((name.clone(), category.clone()));
                wells.insert(
                    name.clone(),
                    ctx.wells.get(labware_name).copied().unwrap_or(1),
                );
                vec![LabwareStackElem {
                    name,
                    barcode_id: String::new(),
                    labware_name: labware_name.clone(),
                    labware_id: labware_id.clone(),
                    category: category.clone(),
                }]
            }
            None => Vec::new(),
        };
        stacks.push(LabwareStack {
            location_name: location,
            elements,
        });
    }
    let map = WorktableResourceMap {
        worktable_name: ctx.worktable.to_string(),
        device_name: "Lynx".to_string(),
        is_runtime: false,
        use_links: None,
        stacks,
    };
    Binding {
        map,
        instances,
        wells,
    }
}
