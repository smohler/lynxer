//! `--with references`: once a step's values are filled, each value the
//! command could also take from a variable is drawn literal or reference on
//! its own, so commands mix both and may land all literal. A reference
//! reuses a workspace variable that already holds the value (another
//! method's, perhaps), adds one to the workspace table, or is assigned in
//! the method just before the step. The variable always holds the literal's
//! value and the literal stays, so the run is the same whichever MM4 reads.
use super::steps::Filler;
use crate::mock::catalog::command;
use crate::model::method::{ParameterItem, Step};
use crate::model::mock::Style;
use crate::model::workspace::variables::Variable;
use rand::seq::SliceRandom;
use rand::Rng;

/// Chance a value is referenced: head-command values (volume, height,
/// offsets, air gaps) go through variables far more often in the fleet.
const HEAD: f64 = 0.5;
const LOGIC: f64 = 0.3;

impl<R: Rng> Filler<'_, R> {
    /// Draw literal or reference for every value of `cmd` that has one.
    pub(super) fn references(&mut self, cmd: &str, items: &mut [ParameterItem]) {
        if !self.refs.on {
            return;
        }
        let names: Vec<String> = items.iter().map(|i| i.simple[0].value.clone()).collect();
        let mut chosen: Vec<(String, String, Option<String>)> = Vec::new();
        for i in 0..items.len() {
            let Some(base) = pair_base(&names[i]) else {
                continue;
            };
            let Some(lit) = names.iter().position(|n| *n == base) else {
                continue;
            };
            let value = held(&base, &items[lit].simple[1].value);
            if value.is_empty() || !items[i].simple[1].value.is_empty() {
                continue;
            }
            // Channels of one step share one draw per value (`A01.volume`, ...).
            let key = base
                .split_once('.')
                .map_or(base.as_str(), |(_, k)| k)
                .to_string();
            let found = chosen.iter().find(|(k, v, _)| *k == key && *v == value);
            let var = match found {
                Some((_, _, var)) => var.clone(),
                None => {
                    let var = self.draw_ref(cmd, &key, &value);
                    chosen.push((key, value, var.clone()));
                    var
                }
            };
            if let Some(var) = var {
                items[i].simple[1].value = var;
            }
        }
        self.compare_ref(cmd, items, &names);
        self.plate_ref(cmd, items);
    }

    /// A runnable SV step names its plate directly (`plate`, renamed from the
    /// catalog's `plateVariable`); a reference turns it back into
    /// `plateVariable`, naming a variable that holds the same instance.
    fn plate_ref(&mut self, cmd: &str, items: &mut [ParameterItem]) {
        let has =
            |name: &str| command(cmd).is_some_and(|c| c.params.iter().any(|p| p.name == name));
        if !has("plateVariable") || has("plate") {
            return;
        }
        let Some(item) = items.iter_mut().find(|i| i.simple[0].value == "plate") else {
            return;
        };
        let instance = item.simple[1].value.clone();
        if instance.is_empty() {
            return;
        }
        if let Some(var) = self.draw_ref(cmd, "plate", &instance) {
            item.simple[0].value = "plateVariable".to_string();
            item.simple[1].value = var;
        }
    }

    /// If / Loop Until compare against `VariableValue`, or against a
    /// variable when `UseValueVariable` is on.
    fn compare_ref(&mut self, cmd: &str, items: &mut [ParameterItem], names: &[String]) {
        let at = |n: &str| names.iter().position(|x| x == n);
        let (Some(lit), Some(flag), Some(var)) = (
            at("VariableValue"),
            at("UseValueVariable"),
            at("ValueVariable"),
        ) else {
            return;
        };
        let value = items[lit].simple[1].value.clone();
        if value.is_empty() || items[flag].simple[1].value != "False" {
            return;
        }
        if let Some(name) = self.draw_ref(cmd, "value", &value) {
            items[flag].simple[1].value = "True".to_string();
            items[var].simple[1].value = name;
        }
    }

    /// `None` for a literal, else the variable that now holds `value`.
    fn draw_ref(&mut self, cmd: &str, key: &str, value: &str) -> Option<String> {
        let chance = if cmd.contains('(') { HEAD } else { LOGIC };
        if !self.rng.gen_bool(chance) {
            return None;
        }
        let same: Vec<String> = self
            .refs
            .table
            .iter()
            .filter(|(_, v)| v == value)
            .map(|(n, _)| n.clone())
            .collect();
        if !same.is_empty() && self.rng.gen_bool(0.5) {
            return same.choose(self.rng).cloned();
        }
        let name = self.fresh_name(key);
        // Assigned just before an Else If would sit in the arm above it,
        // which does not run when the Else If is reached: table it instead
        // (tests/data/mm4/MK8753916300972305129-shuffle-else-if.log).
        if self.rng.gen_bool(0.5) || cmd == "Else If" {
            self.refs.table.push((name.clone(), value.to_string()));
            let entry = Variable {
                name: name.clone(),
                value: value.to_string(),
            };
            self.refs.added.push(entry);
        } else {
            self.refs.pending.push((name.clone(), value.to_string()));
            self.assigned.push(name.clone());
        }
        Some(name)
    }
}

impl<R: Rng> Filler<'_, R> {
    /// A name nobody holds yet, in the programmer's style of the moment.
    /// MM4 matches variable names ignoring case (`plate` is `Plate`), so
    /// neither may another name differing only in case
    /// (tests/data/mm4/MK2502877348344245060-shuffle-variable-case.log).
    fn fresh_name(&mut self, key: &str) -> String {
        let key = key.trim_start_matches('_');
        let style = match self.refs.style {
            Some(Style::Mixed) | None if self.rng.gen_bool(0.5) => Style::Tidy,
            Some(Style::Mixed) | None => Style::Cowboy,
            Some(s) => s,
        };
        let stem = match style {
            Style::Tidy => format!("{}.{key}", self.refs.scope),
            _ => cowboy(self.rng, key),
        };
        let taken = |n: &str, f: &Self| {
            let same = |t: &String| t.eq_ignore_ascii_case(n);
            f.refs.table.iter().any(|(t, _)| same(t))
                || f.assigned.iter().any(same)
                || f.refs.pending.iter().any(|(p, _)| same(p))
                || f.refs.elsewhere.iter().any(same)
        };
        let mut name = stem.clone();
        let mut n = 2;
        while taken(&name, self) {
            name = format!("{stem}{n}");
            n += 1;
        }
        name
    }

    /// Steps assigning what the step just built references: Expression for
    /// numbers, String Builder for text. They go right before that step.
    pub(super) fn assignments(&mut self) -> Vec<Step> {
        let pending = std::mem::take(&mut self.refs.pending);
        let on = std::mem::replace(&mut self.refs.on, false);
        let steps = pending
            .into_iter()
            .map(|(name, value)| {
                let kind = match value.parse::<f64>() {
                    Ok(_) => "Expression",
                    Err(_) => "String Builder",
                };
                let cmd = command(kind).expect("catalog lacks assignment commands");
                let overrides = [("Expression", value), ("AssignToVariable", name)];
                self.step(cmd, &overrides)
            })
            .collect();
        self.refs.on = on;
        steps
    }
}

/// What the variable holds for literal `value` of `base`: MM4 reads
/// `loadZForceFractionVariable` as a percent (5-100) while the literal is a
/// fraction (fleet: a tip-load force variable = 30;
/// tests/data/mm4/MK17532318403586101658-shuffle.log).
fn held(base: &str, value: &str) -> String {
    match value.parse::<f64>() {
        Ok(v) if base == "loadZForceFraction" => format!("{}", (v * 100.0).round()),
        _ => value.to_string(),
    }
}

/// `heightVariable` -> `height`, `A01.volumeVariable` -> `A01.volume`,
/// `LabwareNameVar` -> `LabwareName`; outputs and counters are not pairs
/// (their literal partner does not exist).
fn pair_base(name: &str) -> Option<String> {
    let base = name
        .strip_suffix("Variable")
        .or_else(|| name.strip_suffix("Var"))?;
    (!base.is_empty()).then(|| base.to_string())
}

/// Plain names as people type them: `volume`, `Volume`, `myVolume`, `volume_3`.
fn cowboy(rng: &mut impl Rng, key: &str) -> String {
    if key.is_empty() {
        return "value".to_string();
    }
    let mut chars = key.chars();
    let cap = chars
        .next()
        .map(|c| c.to_uppercase().collect::<String>() + chars.as_str())
        .unwrap_or_default();
    let low = key[..1].to_lowercase() + &key[1..];
    match rng.gen_range(0..4) {
        0 => low,
        1 => cap,
        2 => format!("my{cap}"),
        _ => format!("{low}_{}", rng.gen_range(1..=9)),
    }
}
