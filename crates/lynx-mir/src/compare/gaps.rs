//! Steps the lowering could not follow on the destination only.
use crate::model::difference::{Change, Difference};
use crate::model::program::{Gap, Program};
use std::collections::BTreeMap;

/// A gap's step as the vendor names it: `Run Script`.
fn step(gap: &Gap) -> &str {
    &gap.what
}

/// Gaps the destination has more of, per step they stop at, than the source.
pub(super) fn new(source: &Program, destination: &Program) -> Vec<Difference> {
    let mut had: BTreeMap<&str, usize> = BTreeMap::new();
    source
        .gaps
        .iter()
        .for_each(|g| *had.entry(step(g)).or_default() += 1);
    let mut out = Vec::new();
    for gap in &destination.gaps {
        let left = had.entry(step(gap)).or_default();
        if *left > 0 {
            *left -= 1;
            continue;
        }
        out.push(Difference {
            kind: Change::NewGap,
            source: None,
            destination: Some(gap.at.clone()),
            message: match gap.what.as_str() {
                "" => format!("not followed here, unlike the export: {}", gap.why),
                what => format!("not followed here, unlike the export: {what}: {}", gap.why),
            },
        });
    }
    out
}
