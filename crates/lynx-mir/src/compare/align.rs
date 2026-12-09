//! Two runs of events side by side. Events are paired in order where they
//! do the same thing on the same labware; where the runs part, the shorter
//! detour within a window is taken as ops one side lacks.
use super::event::well;
use crate::model::difference::{Change, Difference, Event};
use std::collections::BTreeMap;

/// How far ahead a run is searched for the other's next event.
const WINDOW: usize = 32;

/// The same volume, to well under a nanolitre.
const EPS: f64 = 1e-6;

pub(super) struct Align<'a, 'b> {
    pub source: &'b [Event<'a>],
    pub destination: &'b [Event<'a>],
    pub out: Vec<Difference>,
}

/// The same op on the same labware; labware off either deck matches any.
fn alike(a: &Event, b: &Event) -> bool {
    let unknown = a.labware.is_none() || b.labware.is_none();
    a.what == b.what && (unknown || a.labware == b.labware)
}

fn on(e: &Event) -> String {
    let labware = e.labware.as_deref().unwrap_or("unknown labware");
    format!("{} on {labware}", e.what)
}

impl Align<'_, '_> {
    pub(super) fn run(&mut self) {
        let (mut i, mut j) = (0, 0);
        let (src, dst) = (self.source, self.destination);
        while i < src.len() || j < dst.len() {
            let (si, sj) = match (src.get(i), dst.get(j)) {
                (Some(a), Some(b)) if alike(a, b) => {
                    self.paired(a, b);
                    (1, 1)
                }
                (Some(_), Some(_)) => self.parted(i, j),
                (Some(_), None) => (1, 0),
                (None, _) => (0, 1),
            };
            let paired = matches!((src.get(i), dst.get(j)), (Some(a), Some(b)) if alike(a, b));
            if !paired {
                src[i..i + si].iter().for_each(|a| self.missing(a));
                dst[j..j + sj].iter().for_each(|b| self.added(b));
            }
            (i, j) = (i + si, j + sj);
        }
    }

    /// Where the runs part at `i` and `j`: how far each moves on.
    fn parted(&self, i: usize, j: usize) -> (usize, usize) {
        let (a, b) = (&self.source[i], &self.destination[j]);
        let ahead = |run: &[Event], e: &Event| run.iter().take(WINDOW).position(|x| alike(x, e));
        let added = ahead(&self.destination[j..], a);
        let missing = ahead(&self.source[i..], b);
        match (added, missing) {
            (Some(k), m) if m.is_none_or(|m| k <= m) => (0, k),
            (_, Some(k)) => (k, 0),
            _ => (1, 1),
        }
    }

    fn missing(&mut self, a: &Event) {
        let message = format!("the export's {} does not run here", on(a));
        self.push(Change::OpMissing, Some(a), None, message);
    }

    fn added(&mut self, b: &Event) {
        let message = format!("{} was not in the export", on(b));
        self.push(Change::OpAdded, None, Some(b), message);
    }

    /// Two events doing the same thing: the wells they reach and what each gets.
    fn paired(&mut self, a: &Event, b: &Event) {
        self.ranged(a, b);
        let (Some(was), Some(now)) = (&a.wells, &b.wells) else {
            return;
        };
        if !was.keys().eq(now.keys()) {
            let unit = if a.what == "Load Tips" {
                "tips"
            } else {
                "wells"
            };
            let (n, m) = (now.len(), was.len());
            let message = format!("{} reaches {n} {unit}, the export {m}", on(b));
            return self.push(Change::WellsDiffer, Some(a), Some(b), message);
        }
        if let Some((w, x, y)) = differing(was, now) {
            let at = well(w, b.cols);
            let message = format!("{} moves {y} uL at {at}, the export {x} uL", on(b));
            self.push(Change::VolumeDiffers, Some(a), Some(b), message);
        }
    }

    /// A paired op the destination head cannot hold though the source head
    /// could; what either side does not know is no difference.
    fn ranged(&mut self, a: &Event, b: &Event) {
        let fits = |e: &Event| Some(e.most? <= e.range? + EPS);
        if fits(a) == Some(true) && fits(b) == Some(false) {
            let (up, range) = (b.most.unwrap_or_default(), b.range.unwrap_or_default());
            let message = format!(
                "{} takes {up} uL a channel; this head holds {range} uL",
                on(b)
            );
            self.push(Change::Stroke, Some(a), Some(b), message);
        }
    }

    /// One difference per kind and pair of steps, however often a loop runs them.
    fn push(&mut self, kind: Change, a: Option<&Event>, b: Option<&Event>, message: String) {
        let (source, destination) = (a.map(|e| e.at.clone()), b.map(|e| e.at.clone()));
        let seen =
            |d: &Difference| d.kind == kind && d.source == source && d.destination == destination;
        if !self.out.iter().any(seen) {
            self.out.push(Difference {
                kind,
                source,
                destination,
                message,
            });
        }
    }
}

/// The first well both sides know a volume for that they do not agree on.
fn differing(
    was: &BTreeMap<usize, Option<f64>>,
    now: &BTreeMap<usize, Option<f64>>,
) -> Option<(usize, f64, f64)> {
    let both = was
        .iter()
        .filter_map(|(w, x)| Some((*w, (*x)?, now.get(w).copied()??)));
    { both }.find(|(_, x, y)| (x - y).abs() > EPS)
}
