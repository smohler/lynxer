//! Aspirate, Dispense and Mix: what the tips take up and give, the wells
//! they reach, and the lid in the way.
use super::stroke::most;
use super::tips::EPS;
use super::Pass;
use crate::model::finding::Kind;
use crate::model::op::Liquid;
use crate::model::state::Tips;

impl Pass<'_> {
    pub(super) fn aspirate(&mut self, l: &Liquid) {
        let armed = self.armed(&l.head, "Aspirate");
        self.reached(l, "Aspirate");
        let volume = self.amounts(l);
        if armed {
            self.take(&l.head, volume.as_deref(), "Aspirate");
        }
        let held = match self.tips(&l.head) {
            Tips::On { holds, .. } if armed => holds,
            _ => None,
        };
        self.stroke(&l.head, held.or(volume).as_deref(), "Aspirate");
        self.drawn(l);
    }

    pub(super) fn dispense(&mut self, l: &Liquid) {
        let armed = self.armed(&l.head, "Dispense");
        self.reached(l, "Dispense");
        let volume = self.amounts(l);
        let given = match armed {
            true => self.give(&l.head, volume),
            false => volume,
        };
        self.filled(l, given.as_deref());
    }

    pub(super) fn mix(&mut self, l: &Liquid) {
        let armed = self.armed(&l.head, "Mix");
        let volume = self.amounts(l);
        let held = match self.tips(&l.head) {
            Tips::On { holds, .. } if armed => holds,
            _ => None,
        };
        let up: Option<Vec<f64>> = (volume.clone())
            .zip(held)
            .map(|(v, h)| v.iter().zip(&h).map(|(v, h)| v + h).collect());
        if armed {
            self.overfilled(&l.head, up.as_deref(), "Mix");
        }
        self.stroke(&l.head, up.or(volume).as_deref(), "Mix");
        self.reached(l, "Mix");
    }

    /// What each channel moves; nothing on a channel without a tip.
    pub(super) fn amounts(&self, l: &Liquid) -> Option<Vec<f64>> {
        let volume = self.spread(&l.head, l.volume.as_deref()?)?;
        let Some(tipped) = self.tipped(&l.head) else {
            return Some(volume);
        };
        let moved = volume
            .iter()
            .zip(&tipped)
            .map(|(v, t)| if *t { *v } else { 0.0 });
        Some(moved.collect())
    }

    fn take(&mut self, head: &str, volume: Option<&[f64]>, what: &str) {
        let Some(Tips::On { holds, .. }) = self.state.tips.get_mut(head) else {
            return;
        };
        match (holds.as_mut(), volume) {
            (Some(h), Some(v)) => h.iter_mut().zip(v).for_each(|(h, v)| *h += v),
            _ => *holds = None,
        }
        let after = holds.clone();
        self.overfilled(head, after.as_deref(), what);
    }

    fn overfilled(&mut self, head: &str, holds: Option<&[f64]>, what: &str) {
        let Tips::On {
            capacity: Some(cap),
            ..
        } = self.tips(head)
        else {
            return;
        };
        let up = holds.map(most).unwrap_or(0.0);
        if up > cap + EPS {
            let message = format!("{what} on {head} takes {up} uL into {cap} uL tips");
            self.find(Kind::TipOverfill, message);
        }
    }

    /// Take `volume` out of the tips (all they hold when `None`); what left
    /// them. Asking for more than they hold pushes air: only what they hold
    /// reaches the wells.
    fn give(&mut self, head: &str, volume: Option<Vec<f64>>) -> Option<Vec<f64>> {
        let Some(Tips::On { holds, .. }) = self.state.tips.get_mut(head) else {
            return volume;
        };
        let Some(h) = holds.as_mut() else {
            return volume;
        };
        let asked = volume.unwrap_or_else(|| h.clone());
        let given: Vec<f64> = asked.iter().zip(h.iter()).map(|(v, h)| v.min(*h)).collect();
        h.iter_mut().zip(&given).for_each(|(h, v)| *h -= v);
        Some(given)
    }
}
