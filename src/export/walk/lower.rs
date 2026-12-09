//! Lowering: the walk's run of a Lynx method tree as a MIR program. The
//! walk emits an op at every tip, liquid, lid and script step it passes;
//! this builds the deck those ops name from the workspace.
use super::{params, Walk};
use crate::model::bundle::{Files, Tree};
use crate::model::method::MM4Method;
use crate::model::pass::Record;
use crate::model::zip::InstrumentData;
use lynx_mir::{Deck, Head, Labware, LabwareKind, Node, Op, TipKind};
use std::collections::BTreeSet;

/// The head a command addresses: `96SV` of `Aspirate(96SV)`.
pub(super) fn head(command: &str) -> String {
    let inner = command.split_once('(').map(|(_, rest)| rest);
    inner.unwrap_or_default().trim_end_matches(')').to_string()
}

impl Walk<'_> {
    pub(super) fn emit(&mut self, m: usize, pc: usize, op: Op) {
        let at = lynx_mir::At {
            method: self.paths[m].clone(),
            step: pc,
        };
        let sure = !self.doubtful();
        let (calls, loops) = (self.calls.clone(), self.loops.clone());
        self.ops.push(Node {
            op,
            at,
            sure,
            calls,
            loops,
        });
    }

    /// Set Tip Type, Get Lid, Put Lid and Run Script as MIR ops.
    pub(super) fn marked(&mut self, m: usize, pc: usize, name: &str) {
        let step = &self.methods[m].steps()[pc];
        let (p, command) = (params(step), step.command_name().unwrap_or_default());
        let named = |key: &str| super::value::get(&p, key).to_string();
        let tip = named("tipTypeName");
        let op = match name {
            "Set Tip Type" if tip == "None" => Op::ForgetTips {
                head: head(&command),
            },
            "Set Tip Type" => Op::SetTips {
                head: head(&command),
                tip: Some(tip).filter(|t| !t.is_empty()),
            },
            "Get Lid" => Op::LidOff {
                labware: self.placed(m, &named("_source")),
            },
            "Put Lid" => Op::LidOn {
                labware: self.placed(m, &named("_destination")),
            },
            _ => Op::Opaque { what: command },
        };
        self.emit(m, pc, op);
    }

    /// The labware instance a gripper step names, directly or by the nest
    /// the method's resource maps put it on, as its MIR key.
    fn placed(&self, m: usize, name: &str) -> Option<String> {
        let stacks = self.methods[m].resource_maps.iter().flat_map(|r| &r.stacks);
        let stacks: Vec<_> = stacks.collect();
        let direct = stacks
            .iter()
            .find(|s| s.elements.iter().any(|e| e.name == name));
        let on = stacks.iter().find(|s| s.location_name == name);
        let top = on.and_then(|s| s.elements.last());
        match (direct, top) {
            (Some(_), _) => Some(self.key(m, name)),
            (None, Some(e)) => Some(self.key(m, &e.name)),
            _ => None,
        }
    }

    /// A labware instance as MIR names it: `name@nest`. Each method's
    /// resource map places its own instances (a Run Sub does not inherit the
    /// caller's worktable), so one name in two methods is one plate only
    /// when both put it on the same nest.
    pub(super) fn key(&self, m: usize, name: &str) -> String {
        let stacks = self.methods[m].resource_maps.iter().flat_map(|r| &r.stacks);
        let mut found = stacks.filter(|s| s.elements.iter().any(|e| e.name == name));
        found
            .next()
            .map_or(name.to_string(), |s| key(name, &s.location_name))
    }
}

fn key(name: &str, nest: &str) -> String {
    format!("{name}@{nest}")
}

/// The labware the tree's resource maps place, tip kinds, and `heads`.
pub(super) fn deck(methods: &[MM4Method], data: &InstrumentData, heads: Vec<Head>) -> Deck {
    let mut seen = BTreeSet::new();
    let maps = methods.iter().flat_map(|m| &m.resource_maps);
    let stacks = maps.flat_map(|r| &r.stacks);
    let placed = stacks.flat_map(|s| {
        s.elements
            .iter()
            .map(|e| (key(&e.name, &s.location_name), e))
    });
    let mut labware = Vec::new();
    for (key, e) in placed.filter(|(k, _)| seen.insert(k.clone())) {
        labware.extend(instance(&key, &e.labware_id, data));
    }
    let tips = [&data.tiptypes, &data.system_tiptypes].into_iter();
    let tips = tips.flat_map(|c| c.tips.as_deref().unwrap_or_default());
    let tips = tips.map(|t| TipKind {
        name: t.name.clone(),
        capacity: t.volume,
    });
    Deck {
        labware,
        tips: tips.collect(),
        heads,
    }
}

fn instance(name: &str, id: &str, data: &InstrumentData) -> Option<Labware> {
    let (def, kind) = match (data.plate(id), data.tipbox(id)) {
        (Some(p), _) => (p, LabwareKind::Plate),
        (None, Some(t)) => (t, LabwareKind::Tipbox),
        _ => return None,
    };
    Some(Labware {
        name: name.to_string(),
        kind,
        rows: def.rows,
        cols: def.cols,
        well_volume: well_volume(def).filter(|_| kind == LabwareKind::Plate),
        tip: def.tip_type.clone().filter(|t| !t.is_empty()),
    })
}

/// What one well of `def` can hold at most, in uL: the top area times the
/// depth bounds a tapered well from above (mm3 is uL).
pub(crate) fn well_volume(def: &crate::model::user::plate::Plate) -> Option<f64> {
    let area = match def.well_is_circular {
        true => std::f64::consts::PI * (def.well_width / 2.0).powi(2),
        false => def.well_width * def.well_length,
    };
    Some(area * def.well_depth).filter(|v| *v > 0.0)
}

/// The tree as a MIR program on `data`'s deck, beside what it pipettes.
pub fn lower(
    files: &Files,
    tree: &Tree,
    methods: &[MM4Method],
    data: &InstrumentData,
) -> (Record, lynx_mir::Program) {
    let table = crate::export::files::variables(files);
    let (ops, gaps) = super::run(files, &tree.methods, methods, table);
    let program = lynx_mir::Program {
        version: lynx_mir::VERSION,
        vendor: "lynx".to_string(),
        workspace: data.name().to_string(),
        method: tree.methods.first().cloned().unwrap_or_default(),
        deck: deck(methods, data, super::heads::heads(files)),
        ops,
        gaps,
    };
    (super::record(&program), program)
}
