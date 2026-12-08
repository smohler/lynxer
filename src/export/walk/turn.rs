//! Loops: a Begin Loop run through turn by turn to its Loop Until, and a
//! ForEach, whose turns only the run knows.
use super::value::{fill, get, holds, key, number, read, show, Params, Vars};
use super::{params, Walk};
use crate::model::method::Step;
use crate::model::pass::{Flow, Value};

/// Most turns of one loop the walk follows.
pub(super) const TURNS: usize = 4096;

/// The counter of the Loop Until `p` and what it holds once stepped.
fn advance(vars: &Vars, p: &Params) -> Result<(String, String), String> {
    let counter = get(p, "VariableName").to_string();
    let held = read(vars, &counter)?;
    let by = get(p, "StepSize").trim().parse::<f64>().unwrap_or(1.0);
    let next = number(&held).ok_or(format!("'{counter}' holds '{held}', not a number"))? + by;
    Ok((counter, show(next)))
}

/// How many turns the loop from `begin` to `until` runs when its bounds
/// are fixed values and nothing in it sets its counter, as the walk steps
/// and tests it; `None` when that is not known within `most` turns.
pub(crate) fn turns(begin: &Step, until: &Step, most: usize) -> Option<usize> {
    let (begin, until) = (params(begin), params(until));
    let mut vars = Vars::new();
    let start = fill(&vars, get(&begin, "VariableValue")).ok()?;
    vars.insert(key(get(&begin, "VariableName")), Value::Known(start));
    for turn in 1..=most {
        let (counter, next) = advance(&vars, &until).ok()?;
        vars.insert(key(&counter), Value::Known(next));
        if holds(&vars, &until).ok()? {
            return Some(turn);
        }
    }
    None
}

impl Walk<'_> {
    /// Begin Loop sets the counter, the body runs, Loop Until steps the
    /// counter and ends the loop once its condition holds.
    pub(super) fn looped(&mut self, m: usize, begin: usize, until: usize, limit: usize) -> Flow {
        let p = params(&self.methods[m].steps()[begin]);
        let start = fill(&self.vars, get(&p, "VariableValue"));
        let start = start.map_err(|why| format!("starts at a value that is lost: {why}"));
        let start = start.map_or_else(Value::Lost, Value::Known);
        self.assign(get(&p, "VariableName"), start);
        if until == limit {
            self.unresolved(m, begin, "has no Loop Until");
            let body = begin + 1..limit;
            let why = "is set in a loop that never closes";
            return self.unsure(m, std::slice::from_ref(&body), why);
        }
        self.loops.push(self.site(m, begin));
        let flow = self.turns(m, begin, until);
        self.loops.pop();
        match flow {
            Flow::Break => Flow::Next,
            other => other,
        }
    }

    /// The body of the loop, turn after turn, until Loop Until ends it,
    /// the body leaves, or the walk cannot tell whether it goes round again.
    fn turns(&mut self, m: usize, begin: usize, until: usize) -> Flow {
        let (mark, at) = (self.log.len(), self.at(m, begin));
        for turn in 0.. {
            let flow = self.block(m, begin + 1..until);
            if flow != Flow::Next {
                return flow;
            }
            let again = self.again(m, until, turn);
            if let Err(why) = &again {
                let open = format!("how often the loop runs is not known: {why}");
                self.unresolved(m, until, &open);
                self.lose(mark, &format!("is set in a loop of unknown length ({at})"));
            }
            if again != Ok(true) {
                break;
            }
        }
        Flow::Next
    }

    /// Step the counter at Loop Until; whether the loop goes round again.
    fn again(&mut self, m: usize, until: usize, turn: usize) -> Result<bool, String> {
        let p = params(&self.methods[m].steps()[until]);
        let (counter, next) = advance(&self.vars, &p)?;
        self.assign(&counter, Value::Known(next));
        let done = holds(&self.vars, &p)?;
        match !done && turn + 1 >= TURNS {
            true => Err(format!("it runs more than {TURNS} times")),
            false => Ok(!done),
        }
    }

    /// A ForEach runs once per element of a list only the run knows.
    pub(super) fn each(&mut self, m: usize, begin: usize, end: usize) -> Flow {
        let p = params(&self.methods[m].steps()[begin]);
        let why = format!("is an element of the list at {}", self.at(m, begin));
        self.unresolved(
            m,
            begin,
            "runs once for each element of a list only the run knows",
        );
        for key in ["_elementVariable", "_indexVariable"] {
            self.assign(get(&p, key), Value::Lost(why.clone()));
        }
        let why = format!("is set in the ForEach at {}", self.at(m, begin));
        self.unsure(m, std::slice::from_ref(&(begin + 1..end)), &why)
    }
}
