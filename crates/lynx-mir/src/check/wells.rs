//! The wells a liquid step reaches: the least each holds and the lid over
//! them. A channel that lands off the labware moves nothing: the fleet
//! steps partly tipped and fully tipped heads past a plate's edge, and MM4
//! runs those methods.
use super::geometry::reach;
use super::tips::EPS;
use super::Pass;
use crate::model::finding::Kind;
use crate::model::op::Liquid;

impl Pass<'_> {
    /// Each channel's well, when the head, labware and offset are known.
    fn wells(&self, l: &Liquid) -> Option<Vec<Option<usize>>> {
        let labware = self.labware(l.labware.as_deref()?)?;
        reach(self.head(&l.head)?, labware, l.offset)
    }

    /// A finding when the step works under a lid.
    pub(super) fn reached(&mut self, l: &Liquid, what: &str) {
        let name = l.labware.clone().unwrap_or_default();
        if self.state.lids.get(&name) == Some(&true) {
            let message = format!("{what} on {name}, whose lid is on");
            self.find(Kind::Lidded, message);
        }
    }

    /// The least each reached well holds after an aspirate.
    pub(super) fn drawn(&mut self, l: &Liquid) {
        let (Some(wells), Some(v)) = (self.wells(l), self.amounts(l)) else {
            return;
        };
        let Some(held) = self
            .state
            .wells
            .get_mut(l.labware.as_deref().unwrap_or_default())
        else {
            return;
        };
        for (well, v) in wells.iter().zip(&v) {
            if let Some(w) = well {
                held[*w] = (held[*w] - v).max(0.0);
            }
        }
    }

    /// Add what the tips gave to the wells they reach; flag a well over its volume.
    pub(super) fn filled(&mut self, l: &Liquid, given: Option<&[f64]>) {
        let (Some(wells), Some(given)) = (self.wells(l), given) else {
            return;
        };
        let name = l.labware.clone().unwrap_or_default();
        let labware = self.labware(&name).cloned().unwrap_or_default();
        let size = (labware.rows * labware.cols) as usize;
        let held = self
            .state
            .wells
            .entry(name.clone())
            .or_insert(vec![0.0; size]);
        for (well, v) in wells.iter().zip(given) {
            if let Some(w) = well {
                held[*w] += v;
            }
        }
        let fullest = wells.iter().flatten().map(|w| held[*w]).fold(0.0, f64::max);
        match labware.well_volume {
            Some(cap) if fullest > cap + EPS => {
                let message =
                    format!("Dispense fills a well of {name} to {fullest} uL; it holds {cap} uL");
                self.find(Kind::WellOverflow, message);
            }
            _ => {}
        }
    }
}
