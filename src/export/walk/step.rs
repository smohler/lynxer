//! One step that is not control flow: a Run Sub, an assignment, a script,
//! a tip or liquid step, or anything else that writes a variable.
use super::value::{fill, get, number, show};
use super::{base, params, Walk};
use crate::export::tree::{filename, resolve};
use crate::export::uses::writes;
use crate::model::pass::{Flow, Value};

impl Walk<'_> {
    pub(super) fn step(&mut self, m: usize, pc: usize) -> Flow {
        let name = base(&self.methods[m].steps()[pc]);
        match name.as_str() {
            "Run Sub" => return self.sub(m, pc),
            "Run Script" => {
                self.marked(m, pc, &name);
                let why = format!("may be changed by the Run Script at {}", self.at(m, pc));
                self.cloud(&why);
            }
            "Expression" | "String Builder" => self.set(m, pc, &name),
            "Load Tips" => self.load(m, pc),
            "Eject Tips" => self.eject(m, pc),
            "Aspirate" | "Dispense" | "Mix" => self.liquid(m, pc),
            "Set Tip Type" | "Get Lid" | "Put Lid" => {
                self.marked(m, pc, &name);
                self.written(m, pc);
            }
            _ => self.written(m, pc),
        }
        Flow::Next
    }

    /// Walk the method a Run Sub names, as the tree resolved it.
    fn sub(&mut self, m: usize, pc: usize) -> Flow {
        let file = filename(&self.methods[m].steps()[pc]);
        let file = file.ok_or("names its method through a variable".to_string());
        let found = file.and_then(|file| {
            let path = resolve(self.files, &file, &["Methods/", ""]);
            let index = path.and_then(|p| self.paths.iter().position(|have| *have == p));
            index.ok_or(format!("runs '{file}', which the tree does not hold"))
        });
        let target = match found {
            Ok(target) if !self.active.contains(&target) => target,
            Ok(_) => {
                self.unresolved(m, pc, "runs a method that is already running");
                return Flow::Next;
            }
            Err(why) => {
                self.unresolved(m, pc, &why);
                let why = format!("may be changed by the Run Sub at {}", self.at(m, pc));
                self.cloud(&why);
                return Flow::Next;
            }
        };
        self.calls.push(self.site(m, pc));
        let flow = self.method(target);
        self.calls.pop();
        flow
    }

    /// Expression holds arithmetic, String Builder text; either may embed
    /// `#variables#`. A String Builder that does not clear its variable
    /// adds to what the variable holds.
    fn set(&mut self, m: usize, pc: usize, name: &str) {
        let p = params(&self.methods[m].steps()[pc]);
        let (target, at) = (get(&p, "AssignToVariable"), self.at(m, pc));
        let keep = get(&p, "ClearVariable") == "False";
        let text = fill(&self.vars, get(&p, "Expression"));
        let text = text.map_err(|why| format!("is built at {at} from a value that is lost: {why}"));
        let value =
            text.and_then(
                |text| match (name, keep, self.vars.get(&super::value::key(target))) {
                    ("Expression", false, _) => {
                        let value = number(&text).map(show);
                        value.ok_or(format!(
                            "is the Expression '{text}' at {at}, which the walk does not evaluate"
                        ))
                    }
                    ("Expression", true, _) => {
                        Err(format!("is added to by the Expression at {at}"))
                    }
                    (_, true, Some(Value::Known(held))) => Ok(format!("{held}{text}")),
                    (_, true, Some(Value::Lost(why))) => Err(why.clone()),
                    _ => Ok(text),
                },
            );
        self.assign(target, value.map_or_else(Value::Lost, Value::Known));
    }

    /// Any other step that assigns a variable assigns what only the run knows.
    fn written(&mut self, m: usize, pc: usize) {
        let step = &self.methods[m].steps()[pc];
        let command = step.command_name().unwrap_or_default();
        let why = format!("is set by the {command} at {}", self.at(m, pc));
        for (key, value) in params(step) {
            if writes(&command, &key) {
                self.assign(&value, Value::Lost(why.clone()));
            }
        }
    }
}
