//! Tip and liquid steps as MIR ops: the tipbox a Load Tips loads from, and
//! what each Aspirate, Dispense and Mix moves where.
use super::lower::head;
use super::value::{get, number, read, Params};
use super::{params, Walk};
use crate::model::pass::Value;
use lynx_mir::{Offset, Op};

/// Why what of a step is lost is lost.
type Lost = Vec<String>;

fn keep<T>(lost: &mut Lost, found: Result<T, String>) -> Option<T> {
    found.map_err(|why| lost.push(why)).ok()
}

impl Walk<'_> {
    /// The Load Tips at `pc` as a MIR op.
    pub(super) fn load(&mut self, m: usize, pc: usize) {
        let step = &self.methods[m].steps()[pc];
        let (p, command) = (params(step), step.command_name().unwrap_or_default());
        let tips = self.instance(m, &p);
        if let Err(why) = &tips {
            self.unresolved(m, pc, why);
        }
        let offset = Offset {
            row: self.offset(&p, "rowOffset").ok(),
            col: self.offset(&p, "columnOffset").ok(),
        };
        let op = Op::LoadTips {
            head: head(&command),
            tipbox: tips.ok().map(|t| self.key(m, &t)),
            offset,
        };
        self.emit(m, pc, op);
    }

    pub(super) fn eject(&mut self, m: usize, pc: usize) {
        let command = self.methods[m].steps()[pc].command_name();
        let head = head(&command.unwrap_or_default());
        self.emit(m, pc, Op::EjectTips { head });
    }

    /// An Aspirate, Dispense or Mix as a MIR op; a gap for what of it only
    /// the run knows.
    pub(super) fn liquid(&mut self, m: usize, pc: usize) {
        let step = &self.methods[m].steps()[pc];
        let (p, command) = (params(step), step.command_name().unwrap_or_default());
        let mut lost = Lost::new();
        let plate = keep(&mut lost, self.instance(m, &p));
        let row = keep(&mut lost, self.offset(&p, "rowOffset"));
        let col = keep(&mut lost, self.offset(&p, "columnOffset"));
        let volume = keep(&mut lost, self.volumes(&p, &head(&command)));
        if !lost.is_empty() {
            self.unresolved(m, pc, &lost.join("; "));
        }
        let op = lynx_mir::Liquid {
            head: head(&command),
            labware: plate.filter(|p| !p.is_empty()).map(|p| self.key(m, &p)),
            offset: Offset { row, col },
            volume,
        };
        self.emit(m, pc, liquid_op(&command, op));
    }

    /// The labware instance a step names: what its plate variable holds, or
    /// the variable's own text where the method places an instance of that
    /// name; the plate picked from the worktable only where the step names
    /// no variable. A variable nobody set is lost, whatever `plate` says.
    fn instance(&self, m: usize, p: &Params) -> Result<String, String> {
        let (var, direct) = (get(p, "plateVariable"), get(p, "plate"));
        let placed = |name: &str| self.element(m, name).is_some();
        match self.vars.get(&super::value::key(var)) {
            _ if var.is_empty() && direct.is_empty() => Err("names no labware".to_string()),
            _ if var.is_empty() => Ok(direct.to_string()),
            Some(Value::Known(held)) => Ok(held.clone()),
            Some(Value::Lost(why)) => Err(format!("takes its labware from '{var}', which {why}")),
            None if placed(var) => Ok(var.to_string()),
            None => Err(format!(
                "takes its labware from {}",
                read(&self.vars, var).unwrap_err()
            )),
        }
    }

    /// The id of the definition the method's resource maps give `instance`.
    fn element(&self, m: usize, instance: &str) -> Option<String> {
        let maps = self.methods[m].resource_maps.iter();
        let mut elements = maps.flat_map(|map| &map.stacks).flat_map(|s| &s.elements);
        let found = elements.find(|e| e.name == instance)?;
        Some(found.labware_id.to_lowercase())
    }

    /// The row or column offset in effect: the variable's value where the
    /// step names one, else the number written, else none.
    fn offset(&self, p: &Params, axis: &str) -> Result<i64, String> {
        let var = get(p, &format!("{axis}Variable"));
        if var.is_empty() {
            return Ok(get(p, axis).trim().parse().unwrap_or(0));
        }
        let held = read(&self.vars, var)?;
        let whole = number(&held).filter(|n| n.fract() == 0.0);
        whole
            .map(|n| n as i64)
            .ok_or(format!("'{var}' holds '{held}', not a whole number"))
    }

    /// The volume of each channel, one value when all agree. On a head that
    /// moves a volume per channel (VVP96) each named channel takes its place
    /// in the head's column-major order and a channel the step does not name
    /// moves nothing (smohler/lynxer-archive#80); elsewhere the channels are as the step lists
    /// them (an SV step names `A01` only).
    fn volumes(&self, p: &Params, head: &str) -> Result<Vec<f64>, String> {
        let named = self.named(p)?;
        let mut out: Vec<f64> = match self.grid(head) {
            Some(grid) if !named.is_empty() => placed(&named, grid, head)?,
            _ => named.into_iter().map(|(_, v)| v).collect(),
        };
        if out.windows(2).all(|pair| pair[0] == pair[1]) {
            out.truncate(1);
        }
        Ok(out)
    }

    /// (channel, volume) of each channel the step names: input data where
    /// the step names it, else the channel's variable, else its number; a
    /// channel switched off moves nothing.
    fn named(&self, p: &Params) -> Result<Vec<(String, f64)>, String> {
        let amount = |var: &str| {
            let held = read(&self.vars, var)?;
            number(&held).ok_or(format!("'{var}' holds '{held}', not one volume"))
        };
        let mut channels: Vec<&str> = Vec::new();
        for (key, _) in p {
            let channel = key
                .strip_suffix(".volume")
                .or(key.strip_suffix(".volumeVariable"));
            channels.extend(channel.filter(|c| c.len() == 3 && !channels.contains(c)));
        }
        let data = get(p, "inputDataName")
            .rsplit(';')
            .next()
            .unwrap_or_default();
        let mut out = Vec::new();
        for channel in channels {
            let var = get(p, &format!("{channel}.volumeVariable"));
            let on = get(p, &format!("{channel}.enable")) != "False";
            let volume = match (on, data.trim_matches(','), var) {
                (false, _, _) => 0.0,
                (true, "", "") => get(p, &format!("{channel}.volume"))
                    .trim()
                    .parse()
                    .unwrap_or(0.0),
                (true, "", var) => amount(var)?,
                (true, data, _) => amount(data).map_err(|why| format!("input data: {why}"))?,
            };
            out.push((channel.to_string(), volume));
        }
        Ok(out)
    }
}

/// The volumes of `named` channels on a `rows` x `cols` head in its
/// column-major order (`A01`, `B01`, ... `H01`, `A02`), none elsewhere.
fn placed(
    named: &[(String, f64)],
    (rows, cols): (u32, u32),
    head: &str,
) -> Result<Vec<f64>, String> {
    let mut out = vec![0.0; (rows * cols) as usize];
    for (channel, volume) in named {
        let row = channel
            .bytes()
            .next()
            .map_or(u32::MAX, |b| u32::from(b.wrapping_sub(b'A')));
        let col = channel[1..].parse::<u32>().unwrap_or(0);
        if row >= rows || col == 0 || col > cols {
            return Err(format!(
                "names channel {channel}, which a {head} does not have"
            ));
        }
        out[((col - 1) * rows + row) as usize] = *volume;
    }
    Ok(out)
}

/// The MIR op of an Aspirate, Dispense or Mix.
fn liquid_op(command: &str, liquid: lynx_mir::Liquid) -> Op {
    match command.split('(').next().unwrap_or_default() {
        "Aspirate" => Op::Aspirate(liquid),
        "Dispense" => Op::Dispense(liquid),
        _ => Op::Mix(liquid),
    }
}

impl Walk<'_> {
    /// The rows and columns of `head` when it moves a volume per channel.
    fn grid(&self, head: &str) -> Option<(u32, u32)> {
        let found = self.heads.iter().find(|h| h.name == head);
        found.filter(|h| h.independent).map(|h| (h.rows, h.cols))
    }
}
