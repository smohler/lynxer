//! The pipettor's range: MM4 refuses a step that would leave a channel
//! holding more than its tool moves, however much the tip holds (smohler/lynxer-archive#67).
use super::tips::EPS;
use super::Pass;
use crate::model::deck::Head;
use crate::model::finding::Kind;

/// How far past its configured `MaxVolume` MM4 lets a pipettor go: a 24SV
/// of 4230 uL refused 6250 uL as beyond "the range of the pipettor: 4272.3
/// ul" (`tests/data/mm4/Concentrator-Edge-run.log`).
const MARGIN: f64 = 1.01;

/// The most one channel of `head` holds, in uL, to 0.1 uL as MM4 says it;
/// `None` when the deck does not say.
pub(crate) fn range(head: &Head) -> Option<f64> {
    let max = head.max_volume.filter(|m| *m > 0.0)?;
    Some((max * MARGIN * 10.0).round() / 10.0)
}

/// The most any one channel holds of `amounts`.
pub(crate) fn most(amounts: &[f64]) -> f64 {
    amounts.iter().copied().fold(0.0, f64::max)
}

impl Pass<'_> {
    /// A finding when a channel of `head` would hold `holds` past its range.
    pub(super) fn stroke(&mut self, head: &str, holds: Option<&[f64]>, what: &str) {
        let Some(range) = self.head(head).and_then(range) else {
            return;
        };
        let up = holds.map_or(0.0, most);
        if up > range + EPS {
            let message =
                format!("{what} on {head} takes {up} uL a channel; its pipettor holds {range} uL");
            self.find(Kind::Stroke, message);
        }
    }
}
