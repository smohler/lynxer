//! Loading and ejecting tips, and what a head's tips hold.
use super::geometry::reach;
use super::Pass;
use crate::model::finding::Kind;
use crate::model::op::Offset;
use crate::model::state::Tips;

/// Slack for volumes written as decimals.
pub(super) const EPS: f64 = 1e-6;

impl Pass<'_> {
    /// Tips onto the channels over the tipbox; a finding for a channel that
    /// already carries one.
    pub(super) fn load(&mut self, head: &str, tipbox: Option<&str>, offset: Offset) {
        let new = self.over(head, tipbox, offset);
        let boxed = tipbox
            .and_then(|b| self.labware(b))
            .and_then(|l| l.tip.clone());
        let kind = self.state.kind.get(head).cloned().flatten().or(boxed);
        let capacity = kind.and_then(|k| self.capacity(&k));
        let n = new.len();
        let (tipped, holds) = match self.tips(head) {
            Tips::On { tipped, holds, .. } => {
                if tipped.iter().zip(&new).any(|(a, b)| *a && *b) {
                    let message = format!("Load Tips on {head}, whose channels already hold tips");
                    self.find(Kind::TipsLoaded, message);
                }
                let both = tipped.iter().zip(&new).map(|(a, b)| *a || *b).collect();
                (both, holds)
            }
            _ => (new, Some(vec![0.0; n])),
        };
        let on = Tips::On {
            tipped,
            holds,
            capacity,
        };
        self.state.tips.insert(head.to_string(), on);
    }

    /// The channels a load at `offset` puts a tip on: those over the
    /// tipbox, or every channel when the geometry is unknown.
    fn over(&self, head: &str, tipbox: Option<&str>, offset: Offset) -> Vec<bool> {
        let all = vec![true; self.channels(head)];
        let (Some(h), Some(b)) = (self.head(head), tipbox.and_then(|b| self.labware(b))) else {
            return all;
        };
        let wells = reach(h, b, offset);
        wells.map_or(all, |w| w.iter().map(Option::is_some).collect())
    }

    pub(super) fn eject(&mut self, head: &str) {
        if self.tips(head) == Tips::Off {
            let message = format!("Eject Tips on {head}, which holds no tips");
            self.find(Kind::NoTipsToEject, message);
        }
        self.state.tips.insert(head.to_string(), Tips::Off);
    }

    /// A head nothing has loaded yet holds no tips, unless the pass is in fog.
    pub(super) fn tips(&self, head: &str) -> Tips {
        let unseen = if self.state.fog {
            Tips::Unknown
        } else {
            Tips::Off
        };
        let held = self.state.tips.get(head).cloned();
        held.unwrap_or(unseen)
    }

    /// Which channels surely carry a tip; `None` when the pass cannot say.
    pub(super) fn tipped(&self, head: &str) -> Option<Vec<bool>> {
        match self.tips(head) {
            Tips::On { tipped, .. } => Some(tipped),
            Tips::Off => Some(vec![false; self.channels(head)]),
            Tips::Unknown => None,
        }
    }

    /// True when the head surely holds tips; a finding when it surely holds none.
    pub(super) fn armed(&mut self, head: &str, what: &str) -> bool {
        match self.tipped(head) {
            Some(t) if t.iter().any(|t| *t) => true,
            Some(_) => {
                let message = format!("{what} on {head}, which holds no tips");
                self.find(Kind::NoTips, message);
                false
            }
            None => false,
        }
    }

    /// Channels of `head`; one when the deck does not describe it.
    pub(super) fn channels(&self, head: &str) -> usize {
        let grid = self.head(head).map(|h| (h.rows * h.cols) as usize);
        grid.filter(|n| *n > 0).unwrap_or(1)
    }

    fn capacity(&self, kind: &str) -> Option<f64> {
        let found = self.deck.tips.iter().find(|t| t.name == kind);
        found.map(|t| t.capacity).filter(|c| *c > 0.0)
    }

    /// `volume` as one amount per channel of `head`.
    pub(super) fn spread(&self, head: &str, volume: &[f64]) -> Option<Vec<f64>> {
        let n = self.channels(head);
        match volume.len() {
            1 => Some(vec![volume[0]; n]),
            len if len == n => Some(volume.to_vec()),
            _ => None,
        }
    }
}
