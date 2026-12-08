//! Control flow: a method, a run of its steps, Ifs, and what the walk does
//! where it cannot decide which way the run goes. Loops are `turn`'s.
use super::jump::level;
use super::value::{holds, Vars};
use super::{base, params, Walk};
use crate::model::method::Step;
use crate::model::pass::Flow;
use std::collections::BTreeMap;
use std::ops::Range;

fn off(step: &Step) -> bool {
    let simple = step.properties.simple_properties.iter();
    simple
        .into_iter()
        .any(|p| p.name == "Enabled" && p.value == "False")
}

/// The step that closes a block a `name` step opens, if it opens one.
fn closing(name: &str) -> Option<&'static str> {
    match name {
        "Begin Loop" => Some("Loop Until"),
        "Begin ForEach" => Some("ForEach Loop"),
        "If" => Some("End If"),
        _ => None,
    }
}

/// The name of the block `step` opens and the step that closes it.
pub(super) fn opens(step: &Step) -> Option<(String, &'static str)> {
    let name = base(step);
    let end = closing(&name).filter(|_| !off(step))?;
    Some((name, end))
}

/// The step closing the block opened at `at`, or `limit` when none does.
pub(crate) fn close(steps: &[Step], at: usize, limit: usize, open: &str, end: &str) -> usize {
    let mut depth = 0;
    for (i, step) in steps.iter().enumerate().take(limit).skip(at) {
        let name = base(step);
        match off(step) {
            true => {}
            false if name == open => depth += 1,
            false if name == end && depth == 1 => return i,
            false if name == end => depth -= 1,
            false => {}
        }
    }
    limit
}

/// The arms of the If at `at` closed at `end`: the step holding each arm's
/// condition (none for Else) and the steps of the arm.
fn arms(steps: &[Step], at: usize, end: usize) -> Vec<(Option<usize>, Range<usize>)> {
    let (mut out, mut head, mut depth) = (Vec::new(), Some(at), 0);
    let mut from = at + 1;
    for (i, step) in steps.iter().enumerate().take(end).skip(at + 1) {
        let name = base(step);
        let next = match (off(step), name.as_str(), depth) {
            (false, "If", _) => {
                depth += 1;
                continue;
            }
            (false, "End If", _) => {
                depth -= 1;
                continue;
            }
            (false, "Else If", 0) => Some(i),
            (false, "Else", 0) => None,
            _ => continue,
        };
        out.push((head, from..i));
        (head, from) = (next, i + 1);
    }
    out.push((head, from..end));
    out
}

impl Walk<'_> {
    /// Run method `m` to its end; only an abort reaches the caller.
    pub(super) fn method(&mut self, m: usize) -> Flow {
        let doubt = self.doubt;
        self.active.push(m);
        let flow = self.block(m, 0..self.methods[m].steps().len());
        self.active.pop();
        self.doubt = doubt;
        match flow {
            Flow::Abort => Flow::Abort,
            Flow::Jump { from, to } => {
                self.stranded(m, from, to);
                Flow::Next
            }
            _ => Flow::Next,
        }
    }

    /// Walk `range` of method `m` at one level; a Jump to a step of this
    /// level goes on there, any other way out than Next returns.
    pub(super) fn block(&mut self, m: usize, range: Range<usize>) -> Flow {
        let steps = self.methods[m].steps();
        let (mut pc, mut back) = (range.start, BTreeMap::new());
        while pc < range.end {
            if !self.spend(m, pc) {
                return Flow::Abort;
            }
            self.marks.insert((m, pc), self.log.len());
            let (flow, next) = self.one(m, pc, range.end);
            pc = match flow {
                Flow::Next => next,
                Flow::Jump { from, to } if level(steps, range.clone(), to) => {
                    self.land(m, from, to, &mut back).unwrap_or(next)
                }
                other => return other,
            };
        }
        Flow::Next
    }

    /// The step at `pc`, or the block it opens: how it ended, and the step
    /// after it.
    fn one(&mut self, m: usize, pc: usize, limit: usize) -> (Flow, usize) {
        let step = &self.methods[m].steps()[pc];
        let name = base(step);
        match name.as_str() {
            _ if off(step) => (Flow::Next, pc + 1),
            "Begin Loop" | "Begin ForEach" | "If" => self.nested(m, pc, limit, &name),
            "Go To Label" | "Go To Step" => (self.goto(m, pc), pc + 1),
            "Exit method" => (Flow::Exit, pc),
            "Break" => (Flow::Break, pc),
            "Abort Method" => (Flow::Abort, pc),
            _ => (self.step(m, pc), pc + 1),
        }
    }

    /// The block opened at `pc`, walked; where the run goes on after it.
    fn nested(&mut self, m: usize, pc: usize, limit: usize, name: &str) -> (Flow, usize) {
        let steps = self.methods[m].steps();
        let closing = closing(name).unwrap_or("End If");
        let end = close(steps, pc, limit, name, closing);
        let flow = match name {
            "Begin Loop" => self.looped(m, pc, end, limit),
            "Begin ForEach" => self.each(m, pc, end),
            _ => self.branch(m, pc, end),
        };
        (flow, end + 1)
    }

    /// MM4 walks the arms in order: an If or Else If arm runs whenever its
    /// own condition holds on the state the arms before it left, even after
    /// another arm ran; an Else runs only when no arm before it did (smohler/lynxer-archive#73,
    /// MM4 ran A1, A2 and A4 of `If n=1, Else If n=1, Else If n=2, Else If
    /// n<5, Else` with n = 1). An arm whose condition the walk cannot decide
    /// is walked in doubt and what it assigns is lost, so a later condition
    /// reading that is undecided too; the Else is in doubt when no arm surely
    /// ran but one may have.
    fn branch(&mut self, m: usize, at: usize, end: usize) -> Flow {
        let steps = self.methods[m].steps();
        let why = format!(
            "is set in a branch the walk could not decide ({})",
            self.at(m, at)
        );
        // The state where no arm ran, kept from the first arm in doubt: no
        // arm before it ran, and once one surely runs the Else cannot.
        let (mut ran, mut none): (bool, Option<(Vars, usize)>) = (false, None);
        for (head, body) in arms(steps, at, end) {
            let held = match head {
                Some(i) => holds(&self.vars, &params(&steps[i])),
                None if ran => Ok(false),
                None if none.is_some() => Err(String::new()),
                None => Ok(true),
            };
            match (held, head) {
                (Ok(false), _) => {}
                (Ok(true), _) => match self.block(m, body) {
                    Flow::Next => ran = true,
                    left => return left,
                },
                (Err(e), Some(i)) => {
                    self.unresolved(m, i, &e);
                    none.get_or_insert_with(|| (self.vars.clone(), self.log.len()));
                    self.unsure(m, &[body], &why);
                }
                (Err(_), None) => self.otherwise(m, body, none.take(), &why),
            }
        }
        Flow::Next
    }

    /// An Else in doubt: walked from `none`, the state where no arm ran,
    /// then what the arms in doubt before it assigned is lost as well.
    fn otherwise(&mut self, m: usize, body: Range<usize>, none: Option<(Vars, usize)>, why: &str) {
        let (vars, mark) = none.expect("an arm in doubt before the Else");
        self.vars = vars;
        self.unsure(m, &[body], why);
        self.lose(mark, why);
    }

    /// Walk each of `arms` as steps that may or may not run, each from the
    /// state before them; what they assign is lost after. An arm that
    /// leaves (Exit method, Break) puts the rest of the method in doubt.
    pub(super) fn unsure(&mut self, m: usize, arms: &[Range<usize>], why: &str) -> Flow {
        let (entry, mark) = (self.vars.clone(), self.log.len());
        let (mut left, mut jumps) = (false, Vec::new());
        self.doubt += 1;
        for arm in arms {
            self.vars = entry.clone();
            match self.block(m, arm.clone()) {
                Flow::Next => {}
                Flow::Abort => self.fog = true,
                Flow::Break | Flow::Exit => left = true,
                Flow::Jump { from, to } => jumps.push((from, to)),
            }
        }
        self.vars = entry;
        self.lose(mark, why);
        for (from, to) in jumps {
            left |= self.doubted(m, from, to);
        }
        self.doubt -= usize::from(!left);
        Flow::Next
    }
}
