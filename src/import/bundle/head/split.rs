//! A transfer the destination tool cannot hold in one go runs as the
//! fewest equal passes that fit (smohler/lynxer-archive#22): an Aspirate that carries more than
//! the tool's `MaxVolume` a channel (volume plus air gaps), with the
//! Dispense after it, written once per pass between the same wells, after
//! a `lynxer:note:: split` Comment. The tips stay on across the passes, and
//! a Mix before the Aspirate or after the Dispense runs once. Any other
//! liquid step past the tool blocks, named.
use super::build::{self, params, plain};
use super::need::{amount, carried, Table, LIQUID};
use crate::import::bundle::notice::jumps;
use crate::mock::catalog::command;
use crate::model::method::{ParameterItem, Step};

const EPS: f64 = 1e-6;

/// Volume a channel: (channel, amount).
type Volumes = Vec<(String, f64)>;

/// Every oversized transfer of `head` in `steps` as passes; the steps added.
pub(super) fn split(
    steps: &mut Vec<Step>,
    label: &str,
    head: &str,
    max: f64,
    table: &Table,
) -> Result<usize, String> {
    let (mut out, mut lands) = (Vec::new(), Vec::new());
    let mut n = 0;
    while n < steps.len() {
        let step = &steps[n];
        let carries = liquid(step, head).then(|| carried(step, table)).flatten();
        let Some(need) = carries.filter(|c| *c > max + EPS) else {
            lands.push(out.len());
            out.push(step.clone());
            n += 1;
            continue;
        };
        let at = format!("{label} step {n}");
        let name = step.command_name().unwrap_or_default();
        let refuse = |why: &str| {
            format!("{at}: {name} carries {need} uL per channel (volume plus air gaps); the {head} tool holds at most {max} uL, {why}")
        };
        let d = pair(steps, n, head, table)
            .ok_or_else(|| refuse("and only an Aspirate followed by its Dispense splits"))?;
        let passes = passes(&steps[n], max, table)
            .ok_or_else(|| refuse("and its volumes do not split into passes"))?;
        lands.extend(std::iter::repeat_n(out.len(), d + 1 - n));
        out.extend(written(&steps[n..=d], &passes, head, max, table));
        n = d + 1;
    }
    let (added, end) = (out.len() - steps.len(), out.len());
    jumps(&mut out, |_, target| *lands.get(target).unwrap_or(&end));
    *steps = out;
    Ok(added)
}

fn liquid(step: &Step, head: &str) -> bool {
    let name = step.command_name().unwrap_or_default();
    let base = name.strip_suffix(&format!("({head})"));
    base.is_some_and(|b| LIQUID.contains(&b))
}

/// The Dispense the Aspirate at `a` gives to: the next step but Comments,
/// moving what was taken up or naming no volume.
fn pair(steps: &[Step], a: usize, head: &str, table: &Table) -> Option<usize> {
    let comment = |s: &Step| s.command_name().as_deref() == Some("Comment");
    let d = (a + 1..steps.len()).find(|&n| !comment(&steps[n]))?;
    let name = steps[d].command_name().unwrap_or_default();
    if name != format!("Dispense({head})") {
        return None;
    }
    let (took, gives) = (volumes(&steps[a], table)?, volumes(&steps[d], table)?);
    let same = took.len() == gives.len()
        && took
            .iter()
            .zip(&gives)
            .all(|(a, b)| a.0 == b.0 && (a.1 - b.1).abs() < EPS);
    (gives.is_empty() || same).then_some(d)
}

/// The volume of each channel a step names; `None` when only the run knows one.
fn volumes(step: &Step, table: &Table) -> Option<Volumes> {
    let held = params(step);
    let channels = held.iter().filter_map(|(k, _)| k.strip_suffix(".volume"));
    let mut out = Vec::new();
    for channel in channels {
        if let Some(v) = amount(&held, &format!("{channel}.volume"), table) {
            out.push((channel.to_string(), v?));
        }
    }
    Some(out)
}

/// What each channel takes up on each pass: the fewest passes whose
/// volume, rounded up to 0.01 uL, fits beside the air gaps; the last
/// takes what is left, so each well gets what it did.
fn passes(aspirate: &Step, max: f64, table: &Table) -> Option<Vec<Volumes>> {
    let took = volumes(aspirate, table)?;
    let held = params(aspirate);
    let gap =
        |c: &str, part: &str| amount(&held, &format!("{c}.{part}"), table).unwrap_or(Some(0.0));
    let gaps: Vec<f64> = took
        .iter()
        .map(|(c, _)| Some(gap(c, "leadingAirGap")? + gap(c, "trailingAirGap")?))
        .collect::<Option<_>>()?;
    share(&took, &gaps, max)
}

/// `took` a channel, beside `gaps` of air, as the fewest passes under `max`.
fn share(took: &Volumes, gaps: &[f64], max: f64) -> Option<Vec<Volumes>> {
    let up = |v: f64, n: usize| (v / n as f64 * 100.0).ceil() / 100.0;
    let fits = |n: usize| {
        took.iter()
            .zip(gaps)
            .all(|((_, v), g)| up(*v, n) + g <= max + EPS)
    };
    let n = (2..=1000).find(|&n| fits(n))?;
    let pass = |k: usize| {
        let each = took.iter().map(|(c, v)| {
            let part = up(*v, n);
            let last = ((v - part * (n - 1) as f64) * 100.0).round() / 100.0;
            (c.clone(), if k + 1 == n { last } else { part })
        });
        each.collect()
    };
    Some((0..n).map(pass).collect())
}

/// The note, then the Aspirate and Dispense once per pass with its volumes,
/// Comments between them kept once ahead of the first.
fn written(block: &[Step], passes: &[Volumes], head: &str, max: f64, table: &Table) -> Vec<Step> {
    let (aspirate, dispense) = (&block[0], &block[block.len() - 1]);
    let most = |v: &Volumes| v.iter().map(|(_, v)| *v).fold(0.0, f64::max);
    let total: f64 = passes.iter().map(most).sum();
    let name = aspirate.command_name().unwrap_or_default();
    let text = format!(
        "lynxer:note:: split: {name} moves {} uL a channel; the {head} tool holds {max} uL, so it runs as {} passes of {} uL",
        round(total),
        passes.len(),
        most(&passes[0])
    );
    let mut out = Vec::new();
    out.extend(command("Comment").map(|c| plain(aspirate, c, &[("Comment", &text)])));
    out.extend(block[1..block.len() - 1].iter().cloned());
    let names = !volumes(dispense, table).is_some_and(|v| v.is_empty());
    for pass in passes {
        out.push(with(aspirate, pass));
        out.push(if names {
            with(dispense, pass)
        } else {
            dispense.clone()
        });
    }
    out
}

fn round(v: f64) -> f64 {
    (v * 100.0).round() / 100.0
}

/// `step` moving `pass`: each channel's literal volume, its variable cleared.
/// A channel known only by its variable gets the literal just before it, as
/// translation writes a fixed SV volume (`value.rs::volumes`).
fn with(step: &Step, pass: &Volumes) -> Step {
    let mut out = step.clone();
    let Some(dict) = out.properties.parameters.as_mut() else {
        return out;
    };
    let items = std::mem::take(&mut dict.items.items);
    let key = |i: &ParameterItem| {
        i.simple
            .first()
            .map(|k| k.value.clone())
            .unwrap_or_default()
    };
    let has: Vec<String> = items.iter().map(key).collect();
    for mut item in items {
        let name = key(&item);
        let channel = name.strip_suffix(".volumeVariable");
        let found = |c: &str| {
            pass.iter()
                .find(|(p, _)| p == c)
                .map(|(_, v)| round(*v).to_string())
        };
        if let Some(v) = channel.and_then(found) {
            let literal = format!("{}.volume", channel.unwrap_or_default());
            if !has.contains(&literal) {
                dict.items.items.push(build::item(
                    &literal,
                    build::typed("System.Double, mscorlib", &v),
                ));
            }
            item.simple[1].value = String::new();
        } else if let Some(v) = name.strip_suffix(".volume").and_then(found) {
            item.simple[1].value = v;
        }
        dict.items.items.push(item);
    }
    out
}

#[cfg(test)]
mod tests {
    fn share(took: &[f64], gaps: &[f64], max: f64) -> Option<Vec<Vec<f64>>> {
        let took = took.iter().map(|v| ("A01".to_string(), *v)).collect();
        let passes = super::share(&took, gaps, max)?;
        Some(
            passes
                .iter()
                .map(|p| p.iter().map(|c| c.1).collect())
                .collect(),
        )
    }

    #[test]
    fn the_fewest_equal_passes_that_fit() {
        assert_eq!(share(&[150.0], &[0.0], 80.0), Some(vec![vec![75.0]; 2]));
        assert_eq!(share(&[1500.0], &[0.0], 1000.0), Some(vec![vec![750.0]; 2]));
    }

    #[test]
    fn air_gaps_take_room_in_every_pass() {
        // 150 beside 20 of air: 65 + 20 > 80, so three passes of 50.
        assert_eq!(share(&[150.0], &[20.0], 80.0), Some(vec![vec![50.0]; 3]));
    }

    #[test]
    fn the_last_pass_takes_what_rounding_left() {
        let passes = share(&[100.0], &[0.0], 33.4).unwrap();
        assert_eq!(passes, [[33.34], [33.34], [33.32]]);
    }

    #[test]
    fn air_gaps_the_tool_cannot_hold_do_not_split() {
        assert_eq!(share(&[150.0], &[80.0], 80.0), None);
    }
}
