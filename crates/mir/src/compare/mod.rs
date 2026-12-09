//! The same method tree as two programs, lowered on the workspace it was
//! exported from and on the one it was imported into: where the second
//! does other work. Tip loads and liquid ops are compared in run order by
//! labware instance name and volume per well, so a nest move or a head
//! over the same wells is no difference; what either side does not know is
//! never one. A transfer split into passes compares as one, and so do
//! passes over parts of the same labware (a quadrant stamp folded into one).
mod align;
mod event;
mod fold;
mod gaps;
mod merge;
#[cfg(test)]
mod tests;

use crate::model::difference::Difference;
use crate::model::program::Program;

/// Every difference of `destination` from `source`: ops in run order, then
/// gaps only the destination has.
pub fn compare(source: &Program, destination: &Program) -> Vec<Difference> {
    let was = fold::folded(merge::merged(event::events(source)));
    let now = fold::folded(merge::merged(event::events(destination)));
    let mut align = align::Align {
        source: &was,
        destination: &now,
        out: Vec::new(),
    };
    align.run();
    let mut out = align.out;
    out.extend(gaps::new(source, destination));
    out
}
