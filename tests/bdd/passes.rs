//! A generated stamp run through the way MethodManager would run it, far
//! enough to see its tip cycles: loops over a counter, the Ifs on it, the
//! assignments inside them and a Run Sub into `Methods/Quadrants`.
use crate::binding::params;
use lynxer::model::method::{MM4Method, Step};
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

/// One Aspirate, Dispense or Mix as it ran.
#[derive(Debug, Clone)]
pub struct Move {
    pub verb: String,
    /// The step is a 384SV's: it reaches every quadrant at once.
    pub whole: bool,
    pub plate: String,
    pub row: i64,
    pub column: i64,
    /// The step carries a row or column offset parameter at all.
    pub offset: bool,
    /// Every volume a channel of the step moves: one entry when all agree.
    pub volumes: BTreeSet<String>,
}

/// A Load Tips and the liquid steps that ran before the next one.
#[derive(Debug, Clone)]
pub struct Cycle {
    pub tipbox: String,
    pub moves: Vec<Move>,
}

type Values = BTreeMap<String, String>;

struct Run<'a> {
    dir: &'a Path,
    vars: Values,
    cycles: Vec<Cycle>,
}

/// The tip cycles of `method` in the order they run; `dir` is `Methods/`.
pub fn cycles(dir: &Path, method: &MM4Method) -> Vec<Cycle> {
    let mut run = Run {
        dir,
        vars: Values::new(),
        cycles: Vec::new(),
    };
    run.method(method);
    run.cycles
}

fn base(step: &Step) -> String {
    let name = step.command_name().unwrap_or_default();
    name.split('(').next().unwrap_or_default().to_string()
}

/// The End If closing the If at `at`.
fn end_if(steps: &[Step], at: usize) -> usize {
    let mut depth = 0;
    for (i, step) in steps.iter().enumerate().skip(at) {
        match base(step).as_str() {
            "If" => depth += 1,
            "End If" if depth == 1 => return i,
            "End If" => depth -= 1,
            _ => {}
        }
    }
    panic!("If at step {at} never ends");
}

impl Run<'_> {
    fn method(&mut self, method: &MM4Method) {
        let steps = method.steps();
        let (mut pc, mut loops, mut ran) = (0, Vec::new(), 0);
        while pc < steps.len() {
            ran += 1;
            assert!(ran < 10_000, "the method never ends");
            let p: Values = params(&steps[pc]).into_iter().collect();
            let get = |k: &str| p.get(k).cloned().unwrap_or_default();
            match base(&steps[pc]).as_str() {
                "Begin Loop" => {
                    self.vars.insert(get("VariableName"), get("VariableValue"));
                    loops.push(pc);
                }
                "Loop Until" => pc = self.until(&p, &mut loops).unwrap_or(pc),
                "If" if self.vars.get(&get("VariableName")) != Some(&get("VariableValue")) => {
                    pc = end_if(steps, pc)
                }
                "Expression" | "String Builder" => {
                    self.vars.insert(get("AssignToVariable"), get("Expression"));
                }
                "Run Sub" if get("Filename").starts_with("Quadrants\\") => {
                    let file = self.dir.join(get("Filename").replace('\\', "/"));
                    self.method(&MM4Method::from_file(&file).expect("the pass method"));
                }
                "Load Tips" => self.cycles.push(Cycle {
                    tipbox: self.held(&p),
                    moves: Vec::new(),
                }),
                "Aspirate" | "Dispense" | "Mix" => self.liquid(&steps[pc], &p),
                _ => {}
            }
            pc += 1;
        }
    }

    /// Step the counter; the Begin Loop to go back to unless it reached its end.
    fn until(&mut self, p: &Values, loops: &mut Vec<usize>) -> Option<usize> {
        let get = |k: &str| p.get(k).cloned().unwrap_or_default();
        let step: i64 = get("StepSize").parse().unwrap_or(1);
        let next = (self.number(&get("VariableName")) + step).to_string();
        self.vars.insert(get("VariableName"), next.clone());
        let top = loops.pop().expect("a Begin Loop");
        (next != get("VariableValue")).then(|| {
            loops.push(top);
            top
        })
    }

    fn number(&self, var: &str) -> i64 {
        let value = self.vars.get(var);
        let value = value.unwrap_or_else(|| panic!("{var} is read before it is assigned"));
        value.parse().unwrap_or_else(|_| panic!("{var} = {value}"))
    }

    /// The labware a step names, through its plate variable when it has one.
    fn held(&self, p: &Values) -> String {
        match p.get("plateVariable").filter(|v| !v.is_empty()) {
            Some(var) => self.vars.get(var).unwrap_or(var).clone(),
            None => p.get("plate").cloned().unwrap_or_default(),
        }
    }

    fn liquid(&mut self, step: &Step, p: &Values) {
        let name = step.command_name().unwrap_or_default();
        let at = |axis: &str| match p.get(&format!("{axis}Variable")) {
            Some(var) if !var.is_empty() => self.number(var),
            _ => p.get(axis).and_then(|v| v.parse().ok()).unwrap_or(0),
        };
        let one = Move {
            verb: base(step),
            whole: name.ends_with("(384SV)"),
            plate: self.held(p),
            row: at("rowOffset"),
            column: at("columnOffset"),
            offset: p
                .keys()
                .any(|k| k.contains("rowOffset") || k.contains("columnOffset")),
            volumes: p
                .iter()
                .filter(|(k, _)| k.ends_with(".volume"))
                .map(|(_, v)| v.clone())
                .collect(),
        };
        let cycle = self.cycles.last_mut().expect("tips before liquid");
        cycle.moves.push(one);
    }
}
