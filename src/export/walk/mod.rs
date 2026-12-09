//! The tree walked in the order it runs, lowered to a MIR program
//! (tests/features/import/mir.feature) from which `record` reads what it
//! pipettes (`model::pass::Record`, heads.feature Quadrants and Volumes).
//! It follows what a reader can follow without running anything: loops
//! over fixed bounds turn by turn, Ifs on values it knows, Expression and
//! String Builder assignments, Run Sub into the tree's other methods,
//! workspace table values. Whatever only the run knows (a User Input, what
//! a script set, a list) is a gap at the step that needed it.
//! The methods and the Run Sub resolution are `tree::tree`'s.
#[cfg(test)]
mod chains;
#[cfg(test)]
mod channels;
mod flow;
mod heads;
mod jump;
#[cfg(test)]
mod jumps;
#[cfg(test)]
mod kit;
mod liquid;
pub(crate) mod lower;
mod record;
mod step;
#[cfg(test)]
mod tests;
mod turn;
mod value;

pub(crate) use flow::close;
pub use lower::lower;
pub(crate) use turn::turns;

use crate::model::bundle::{Files, Tree};
use crate::model::method::{MM4Method, Step};
use crate::model::pass::{Record, Value};
use crate::model::zip::InstrumentData;
use lynx_mir::{At, Gap, Node};
use std::collections::BTreeMap;
use value::{Params, Vars, ANY};

/// Steps the walk follows before it gives up on a tree.
const BUDGET: usize = 200_000;

pub(super) struct Walk<'a> {
    files: &'a Files,
    paths: &'a [String],
    methods: &'a [MM4Method],
    vars: Vars,
    /// Every variable assigned so far, in order; `*` where all were lost.
    log: Vec<String>,
    gaps: Vec<Gap>,
    /// Methods running, and the Run Sub steps that called them.
    active: Vec<usize>,
    calls: Vec<At>,
    loops: Vec<At>,
    /// The workspace's pipetting heads (`heads::heads`).
    heads: Vec<lynx_mir::Head>,
    /// (method, step) -> length of `log` when the walk last reached the step:
    /// what a Go To back to it may assign again.
    marks: BTreeMap<(usize, usize), usize>,
    /// Above zero inside a branch or loop the walk could not decide.
    doubt: usize,
    /// A step that may have aborted the run was passed.
    fog: bool,
    left: usize,
    /// The run as MIR ops, in the order the walk met them.
    ops: Vec<Node>,
}

/// What `tree`, parsed as `methods`, pipettes when its first method runs.
pub fn passes(files: &Files, tree: &Tree, methods: &[MM4Method], data: &InstrumentData) -> Record {
    lower(files, tree, methods, data).0
}

/// What the pass record of `program` is.
pub(crate) use record::record;

/// `method` walked by itself as the method at `path`, over a workspace
/// table: its ops and gaps, on no deck.
pub(crate) fn alone(
    method: &MM4Method,
    path: &str,
    table: Vec<(String, String)>,
) -> lynx_mir::Program {
    let paths = [path.to_string()];
    let (ops, gaps) = run(
        &Files::default(),
        &paths,
        std::slice::from_ref(method),
        table,
    );
    lynx_mir::Program {
        version: lynx_mir::VERSION,
        ops,
        gaps,
        ..lynx_mir::Program::default()
    }
}

fn run(
    files: &Files,
    paths: &[String],
    methods: &[MM4Method],
    table: Vec<(String, String)>,
) -> (Vec<Node>, Vec<Gap>) {
    let known = table
        .into_iter()
        .map(|(k, v)| (value::key(&k), Value::Known(v)));
    let mut walk = Walk {
        files,
        paths,
        methods,
        vars: known.collect(),
        log: Vec::new(),
        gaps: Vec::new(),
        active: Vec::new(),
        calls: Vec::new(),
        loops: Vec::new(),
        heads: heads::heads(files),
        marks: BTreeMap::new(),
        doubt: 0,
        fog: false,
        left: BUDGET,
        ops: Vec::new(),
    };
    if !methods.is_empty() {
        walk.method(0);
    }
    (walk.ops, walk.gaps)
}

/// The command without its head: `Load Tips` of `Load Tips(96SV)`.
fn base(step: &Step) -> String {
    let name = step.command_name().unwrap_or_default();
    name.split('(').next().unwrap_or_default().to_string()
}

fn params(step: &Step) -> Params {
    let items = step.properties.parameters.iter();
    items
        .flat_map(|d| &d.items.items)
        .filter(|i| i.simple.len() > 1)
        .map(|i| (i.simple[0].value.clone(), i.simple[1].value.clone()))
        .collect()
}

impl Walk<'_> {
    fn site(&self, m: usize, pc: usize) -> At {
        At {
            method: self.paths[m].clone(),
            step: pc,
        }
    }

    /// `<method> step <n>`, for a reason that points back at a step.
    fn at(&self, m: usize, pc: usize) -> String {
        format!("{} step {pc}", self.paths[m])
    }

    /// Note once that the step at `pc` could not be followed.
    fn unresolved(&mut self, m: usize, pc: usize, why: &str) {
        let at = self.site(m, pc);
        if self.gaps.iter().any(|g| g.at == at) {
            return;
        }
        let step = &self.methods[m].steps()[pc];
        self.gaps.push(Gap {
            at,
            what: step.command_name().unwrap_or_default(),
            why: why.to_string(),
        });
    }

    fn assign(&mut self, name: &str, value: Value) {
        if !name.is_empty() {
            self.log.push(name.to_string());
            self.vars.insert(value::key(name), value);
        }
    }

    /// Every variable may have changed, those the walk never met too: `why`
    /// says what changed them.
    fn cloud(&mut self, why: &str) {
        self.log.push(ANY.to_string());
        self.vars
            .insert(ANY.to_string(), Value::Lost(why.to_string()));
        for value in self.vars.values_mut() {
            *value = Value::Lost(why.to_string());
        }
    }

    /// Forget what was assigned since `mark` in the log.
    fn lose(&mut self, mark: usize, why: &str) {
        let names = self.log[mark..].to_vec();
        if names.iter().any(|n| n == ANY) {
            self.cloud(why);
        }
        for name in names.iter().filter(|n| *n != ANY) {
            self.vars
                .insert(value::key(name), Value::Lost(why.to_string()));
        }
    }

    /// Count one step against the budget; false once it is spent.
    fn spend(&mut self, m: usize, pc: usize) -> bool {
        if self.left == 0 {
            let why = "the walk stopped here: the tree runs more steps than it follows";
            self.unresolved(m, pc, why);
            return false;
        }
        self.left -= 1;
        true
    }

    fn doubtful(&self) -> bool {
        self.doubt > 0 || self.fog
    }
}
