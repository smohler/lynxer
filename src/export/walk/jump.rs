//! Go To Label and Go To Step (smohler/lynxer-archive#70). A Go To whose target the walk knows
//! returns `Flow::Jump`, which climbs out of Ifs and loops to the block
//! holding its target at that block's own level: there a jump back runs the
//! steps from the target again (a Go To on a decided If unrolls like a
//! loop), a jump forward skips to it. Fleet methods use Go To Label 20
//! times and Go To Step 8 times (catalog uses); `TargetStep` is 0-based.
use super::flow::opens;
use super::turn::TURNS;
use super::value::{fill, get, read};
use super::{base, close, params, Walk};
use crate::model::method::Step;
use crate::model::pass::Flow;
use std::collections::BTreeMap;
use std::ops::Range;

/// Whether step `to` is one `block` walks over `range` at its own level,
/// not a step inside an If, loop or ForEach in it.
pub(super) fn level(steps: &[Step], range: Range<usize>, to: usize) -> bool {
    let mut i = range.start;
    while i < range.end && i <= to {
        if i == to {
            return true;
        }
        i = match opens(&steps[i]) {
            Some((name, end)) => close(steps, i, range.end, &name, end) + 1,
            None => i + 1,
        };
    }
    false
}

/// The step a Label named `name` sits at.
fn label(steps: &[Step], name: &str) -> Result<usize, String> {
    let named = |s: &Step| base(s) == "Label" && get(&params(s), "Data").trim() == name.trim();
    steps.iter().position(named).ok_or(format!(
        "names the label '{name}', which no Label in the method has"
    ))
}

impl Walk<'_> {
    /// The Go To at `pc`: a jump to its target, or, when the walk cannot
    /// tell where it goes, a gap and doubt over the rest of the run.
    pub(super) fn goto(&mut self, m: usize, pc: usize) -> Flow {
        let steps = self.methods[m].steps();
        match self.target(steps, &steps[pc]) {
            Ok(to) => {
                if self.doubt > 0 {
                    let why = format!(
                        "jumps to step {to} only if a branch the walk could not decide holds"
                    );
                    self.unresolved(m, pc, &why);
                }
                Flow::Jump { from: pc, to }
            }
            Err(why) => {
                self.unresolved(m, pc, &format!("jumps where the walk cannot follow: {why}"));
                self.fog = true;
                Flow::Next
            }
        }
    }

    /// Where the Go To `step` goes: a Label by name, or a 0-based step.
    fn target(&self, steps: &[Step], step: &Step) -> Result<usize, String> {
        let p = params(step);
        let by = |key: &str| match get(&p, &format!("{key}Variable")).trim() {
            "" => fill(&self.vars, get(&p, key)),
            name => read(&self.vars, name),
        };
        if base(step) == "Go To Label" {
            return label(steps, &by("TargetLabel")?);
        }
        let at = by("TargetStep")?;
        match at.trim().parse::<usize>() {
            Ok(to) if to < steps.len() => Ok(to),
            _ => Err(format!("names step '{at}', which the method does not have")),
        }
    }

    /// Where `block` goes on after a Jump from `from` to `to` at its level:
    /// `to`, or `None` once it has jumped back to `to` more than TURNS times.
    pub(super) fn land(
        &mut self,
        m: usize,
        from: usize,
        to: usize,
        back: &mut BTreeMap<usize, usize>,
    ) -> Option<usize> {
        if to > from {
            return Some(to);
        }
        let turns = back.entry(to).or_default();
        *turns += 1;
        if *turns <= TURNS {
            return Some(to);
        }
        let why = format!("jumps back to step {to} more than {TURNS} times");
        self.unresolved(m, from, &why);
        self.forget(m, to, from);
        None
    }

    /// A Jump from a branch the walk could not decide: a jump back may run
    /// the steps from its target again, so what they assigned is lost; a jump
    /// forward may skip any step after it, so the rest is in doubt (true).
    pub(super) fn doubted(&mut self, m: usize, from: usize, to: usize) -> bool {
        if to > from {
            return true;
        }
        self.forget(m, to, from);
        false
    }

    /// Lose what was assigned since the walk last reached step `to`.
    fn forget(&mut self, m: usize, to: usize, from: usize) {
        let why = format!(
            "is set where a Go To may run again ({} to step {to})",
            self.at(m, from)
        );
        let mark = self.marks.get(&(m, to)).copied().unwrap_or(0);
        self.lose(mark, &why);
    }

    /// A Jump no block could take: its target is inside an If, loop or
    /// ForEach the Go To is not in, which the walk does not enter that way.
    pub(super) fn stranded(&mut self, m: usize, from: usize, to: usize) {
        let why =
            format!("jumps into step {to}, inside a block the walk does not enter from outside");
        self.unresolved(m, from, &why);
        self.fog = true;
    }
}
