//! One pass over a program's ops, in run order, tracking each head's tips,
//! the least each well holds and each lid. A finding is only raised by an
//! op that surely runs, against state the pass surely knows; anything less
//! certain makes the state it touches unknown instead.
pub(crate) mod geometry;
mod liquid;
pub(crate) mod stroke;
#[cfg(test)]
mod strokes;
#[cfg(test)]
mod tests;
mod tips;
mod wells;

use crate::model::deck::{Deck, Head, Labware};
use crate::model::finding::{Finding, Kind};
use crate::model::op::Op;
use crate::model::program::{At, Node, Program};
use crate::model::state::{State, Tips};

pub(crate) struct Pass<'a> {
    deck: &'a Deck,
    state: State,
    at: At,
    out: Vec<Finding>,
}

/// Every finding in `program`, in run order.
pub fn check(program: &Program) -> Vec<Finding> {
    let state = State {
        fog: true,
        ..State::default()
    };
    let mut pass = Pass {
        deck: &program.deck,
        state,
        at: At::default(),
        out: Vec::new(),
    };
    for node in &program.ops {
        pass.at = node.at.clone();
        match node.sure {
            true => pass.sure(node),
            false => pass.maybe(node),
        }
    }
    pass.out
}

impl Pass<'_> {
    fn sure(&mut self, node: &Node) {
        match &node.op {
            Op::SetTips { head, tip } => {
                self.state.kind.insert(head.clone(), tip.clone());
            }
            Op::LoadTips {
                head,
                tipbox,
                offset,
            } => self.load(head, tipbox.as_deref(), *offset),
            Op::EjectTips { head } => self.eject(head),
            Op::ForgetTips { head } => {
                self.state.tips.insert(head.clone(), Tips::Off);
            }
            Op::Aspirate(l) => self.aspirate(l),
            Op::Dispense(l) => self.dispense(l),
            Op::Mix(l) => self.mix(l),
            Op::LidOff { labware } => self.lid(labware.as_deref(), Some(false)),
            Op::LidOn { labware } => self.lid(labware.as_deref(), Some(true)),
            Op::Opaque { .. } => self.forget(),
        }
    }

    /// An op that may not run: what it touches becomes unknown, and a well
    /// keeps the least it holds either way.
    fn maybe(&mut self, node: &Node) {
        match &node.op {
            Op::SetTips { head, .. } => {
                self.state.kind.insert(head.clone(), None);
            }
            Op::LoadTips { head, .. } | Op::EjectTips { head } | Op::ForgetTips { head } => {
                self.lose(head)
            }
            Op::Aspirate(l) => {
                self.lose(&l.head);
                self.drawn(l);
            }
            Op::Dispense(l) | Op::Mix(l) => self.lose(&l.head),
            Op::LidOff { labware } | Op::LidOn { labware } => self.lid(labware.as_deref(), None),
            Op::Opaque { .. } => self.forget(),
        }
    }

    fn lose(&mut self, head: &str) {
        self.state.tips.insert(head.to_string(), Tips::Unknown);
    }

    fn forget(&mut self) {
        let heads: Vec<String> = self.state.tips.keys().cloned().collect();
        heads.iter().for_each(|h| self.lose(h));
        self.state.kind.clear();
        self.state.wells.clear();
        self.state.lids.clear();
        self.state.fog = true;
    }

    fn lid(&mut self, labware: Option<&str>, on: Option<bool>) {
        match (labware, on) {
            (Some(name), Some(on)) => self.state.lids.insert(name.to_string(), on),
            (Some(name), None) => self.state.lids.remove(name),
            (None, _) => {
                self.state.lids.clear();
                None
            }
        };
    }

    fn head(&self, name: &str) -> Option<&Head> {
        self.deck.heads.iter().find(|h| h.name == name)
    }

    fn labware(&self, name: &str) -> Option<&Labware> {
        self.deck.labware.iter().find(|l| l.name == name)
    }

    /// A finding, once per kind and step however often the run passes it.
    fn find(&mut self, kind: Kind, message: String) {
        let at = self.at.clone();
        if !self.out.iter().any(|f| f.kind == kind && f.at == at) {
            self.out.push(Finding { kind, at, message });
        }
    }
}
