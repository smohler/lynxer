//! Parameter values: what each catalog reference resolves to on the
//! instrument, and how variables are read and assigned.
use super::steps::Filler;
use super::templates::Op;
use crate::model::catalog::{Command, Param};
use rand::seq::SliceRandom;
use rand::Rng;

const LEAVES: &[&str] = &["volume", "cycles", "plate", "count", "done", "message"];

impl<R: Rng> Filler<'_, R> {
    pub(super) fn fill(
        &mut self,
        cmd: &Command,
        name: &str,
        param: &Param,
        volume: &str,
    ) -> String {
        let pick = |rng: &mut R, list: &[String]| list.choose(rng).cloned().unwrap_or_default();
        match param.reference {
            _ if self.ctx.runnable && matches!(name, "rowOffset" | "columnOffset") => {
                "0".to_string()
            }
            // Runnable SV steps name the placed labware itself, not a variable.
            _ if self.ctx.runnable && name == "plateVariable" => self.instance("Plate"),
            Some("vid") => cmd.id.to_string(),
            // A test-mode run needs a plate where it aspirates and dispenses.
            Some("location" | "labware-instance") if self.ctx.runnable => self.instance("Plate"),
            Some("location") => self.location(),
            Some("labware-instance") if self.rng.gen_bool(0.5) => self.location(),
            Some("labware-instance") => self.instance("Plate"),
            Some("labware-name") => pick(
                self.rng,
                &self
                    .ctx
                    .labware
                    .iter()
                    .map(|l| l.0.clone())
                    .collect::<Vec<_>>(),
            ),
            Some("labware-id") => pick(
                self.rng,
                &self
                    .ctx
                    .labware
                    .iter()
                    .map(|l| l.1.clone())
                    .collect::<Vec<_>>(),
            ),
            Some("tiptype") => self.tip(),
            Some("scheme") => pick(self.rng, &self.ctx.schemes),
            Some("pressure") => pick(self.rng, &self.ctx.pressures),
            Some("motion") => pick(self.rng, &self.ctx.motions),
            Some("axis-speed") => pick(self.rng, &self.ctx.axis_speeds),
            Some("gripper-speed") => pick(self.rng, &self.ctx.gripper_speeds),
            // Runnable steps use their literal values, not a variable of unknown type.
            Some("variable")
                if self.ctx.runnable && !matches!(name, "AssignToVariable" | "VariableName") =>
            {
                String::new()
            }
            Some("variable") if name == "AssignToVariable" => self.assign(),
            Some("variable") => self.read_variable(),
            _ if param.ty == "Null" => String::new(),
            _ if name.ends_with(".enable") => "True".to_string(),
            _ if name.ends_with(".volume") => volume.to_string(),
            _ if param.ty.starts_with("System.String")
                && (name.ends_with("Variable") || name.ends_with("VariableName")) =>
            {
                String::new()
            }
            _ => param.default.unwrap_or("").to_string(),
        }
    }

    pub(super) fn location(&mut self) -> String {
        self.ctx
            .locations
            .choose(self.rng)
            .cloned()
            .unwrap_or_default()
    }

    /// A resource-map instance of `category`, or any instance, or a location.
    /// Instances of `category` a runnable step can use (see `instance`).
    pub(super) fn fitting(&self, category: &str) -> Vec<String> {
        self.binding
            .instances
            .iter()
            .filter(|(_, c)| c == category)
            .filter(|(n, _)| {
                let wells = self.binding.wells.get(n.as_str()).copied().unwrap_or(1);
                !self.ctx.runnable
                    || category != "Plate"
                    || wells == 1
                    || wells >= self.ctx.head.channels()
            })
            .map(|(n, _)| n.clone())
            .collect()
    }

    pub(super) fn instance(&mut self, category: &str) -> String {
        let of_kind: Vec<&String> = self
            .binding
            .instances
            .iter()
            .filter(|(_, c)| c == category)
            // A runnable step at offset 0,0 needs every channel over a well: a
            // trough, or at least as many wells as the head has channels.
            .filter(|(n, _)| {
                let wells = self.binding.wells.get(n.as_str()).copied().unwrap_or(1);
                !self.ctx.runnable
                    || category != "Plate"
                    || wells == 1
                    || wells >= self.ctx.head.channels()
            })
            .map(|(n, _)| n)
            .collect();
        match of_kind.choose(self.rng) {
            Some(name) => name.to_string(),
            None => self
                .binding
                .instances
                .choose(self.rng)
                .map(|(n, _)| n.clone())
                .unwrap_or_else(|| self.location()),
        }
    }

    pub(super) fn tip(&mut self) -> String {
        self.ctx
            .tips
            .choose(self.rng)
            .cloned()
            .unwrap_or_else(|| "None".to_string())
    }

    /// A fresh variable this method assigns.
    pub(super) fn assign(&mut self) -> String {
        let name = format!(
            "MK.{}.{}",
            LEAVES.choose(self.rng).expect("leaves"),
            self.assigned.len() + 1
        );
        self.assigned.push(name.clone());
        name
    }

    /// A variable to read: from the workspace file, assigned earlier here,
    /// or defined nowhere, in rotation. Runnable methods never read a
    /// variable from outside.
    pub(super) fn read_variable(&mut self) -> String {
        let pick = self.rng.gen_range(0..3);
        let readable: Vec<&String> = (self.assigned.iter())
            .filter(|a| !self.hidden.contains(a))
            .collect();
        if pick == 1 && !readable.is_empty() {
            readable
                .choose(self.rng)
                .map(|a| a.to_string())
                .unwrap_or_default()
        } else if (pick == 0 || self.ctx.runnable) && !self.ctx.variables.is_empty() {
            self.ctx
                .variables
                .choose(self.rng)
                .cloned()
                .unwrap_or_default()
        } else {
            format!("MK.input.{}", LEAVES.choose(self.rng).expect("leaves"))
        }
    }

    /// Track If arms: what an arm assigns is hidden once the arm closes,
    /// since MM4 may not have run it
    /// (tests/data/mm4/MK15673844187784754099-if-arm-variable.log).
    pub(super) fn arm(&mut self, op: &Op) {
        let close = match op {
            Op::IfVar => {
                self.arms.push(self.assigned.len());
                return;
            }
            Op::Else => self.arms.last().copied(),
            Op::EndIf => self.arms.pop(),
            _ => return,
        };
        let start = close.unwrap_or(0).min(self.assigned.len());
        self.hidden.extend(self.assigned[start..].iter().cloned());
    }
}
