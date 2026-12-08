//! What makes a method a simple stamp, the only work lynxer moves between
//! heads: fixed volumes and plates, every channel alike, and tips loaded
//! and ejected by the method that pipettes with them.
use super::build::typed;
use super::value::{template, Ctx};
use crate::model::catalog::Command;
use crate::model::method::{SimpleParameter, Step};
use std::collections::{BTreeMap, BTreeSet};

type Source = Vec<(String, SimpleParameter)>;

/// Where a liquid command names the volume of its first channel.
const SLOT: [&str; 2] = ["A01.volume", "A01.volumeVariable"];

/// A parameter that names a channel's volume.
fn named((key, value): &(String, SimpleParameter)) -> bool {
    key.contains(".volume") && !value.value.is_empty()
}

/// A value the source step reads from a variable the destination command
/// has no slot for becomes the variable's fixed value from the workspace
/// table; a variable set while the method runs cannot follow.
fn fixed(src: &mut Source, target: &Command, ctx: &Ctx) -> Result<(), String> {
    emptied(src, target, ctx)?;
    let orphan = |(key, value): &&(String, SimpleParameter)| {
        let variable = key.ends_with("Variable") || key.ends_with("VariableName");
        variable && !value.value.is_empty() && template(target, key).is_none()
    };
    let orphans: Vec<(String, String)> = src
        .iter()
        .filter(orphan)
        .map(|(k, v)| (k.clone(), v.value.clone()))
        .collect();
    for (key, variable) in orphans {
        let literal = key.strip_suffix("Variable").unwrap_or_default().to_string();
        let slot = template(target, &literal);
        let known = ctx.names.variables.get(&variable);
        let (Some(value), true) = (known, slot.is_some() || literal.ends_with("volume")) else {
            let what = key.trim_end_matches("Name").trim_end_matches("Variable");
            return Err(format!(
                "{}: reads '{what}' from the variable '{variable}', which a {} step cannot; give the step a fixed value",
                ctx.at, ctx.swap.to
            ));
        };
        let ty = slot.map_or("System.Double, mscorlib", |p| p.ty);
        src.retain(|(k, _)| *k != literal && *k != key);
        src.push((literal, typed(ty, value)));
    }
    Ok(())
}

/// A Dispense that names no volume empties its tips (a 384SV Dispense has
/// no volume to name). Where the destination command asks for one it is
/// what the tips hold; when only the run knows that, the step cannot follow.
fn emptied(src: &mut Source, target: &Command, ctx: &Ctx) -> Result<(), String> {
    let asks = SLOT.iter().any(|key| template(target, key).is_some());
    if !target.name.starts_with("Dispense(") || !asks || src.iter().any(named) {
        return Ok(());
    }
    let Some(held) = ctx.held.filter(|held| *held > 0.0) else {
        return Err(format!(
            "{}: the step names no volume and empties its tips, and what they hold is not one amount lynxer can tell (a volume read while the method runs, or liquid moved in a loop or If); a {} step needs the volume",
            ctx.at, ctx.swap.to
        ));
    };
    let volume = typed("System.Double, mscorlib", &held.to_string());
    src.push(("A01.volume".to_string(), volume));
    Ok(())
}

/// A head lays one value on everything it reaches in a pass: a 96SV on
/// its 96 channels, a 384SV on all four quadrants as well. `parts` (who
/// asks, for what, how much: the channels of a step, the quadrant passes
/// of a tip cycle) fit `to` only when all ask the same; the finding says
/// what the distribution is.
pub(super) fn alike<'a>(
    parts: impl IntoIterator<Item = (String, &'a str, String)>,
    at: &str,
    to: &str,
) -> Result<(), String> {
    let mut asked: BTreeMap<&str, Vec<(String, String)>> = BTreeMap::new();
    for (who, field, value) in parts {
        asked.entry(field).or_default().push((who, value));
    }
    for (field, parts) in &asked {
        let Some((who, _)) = parts.iter().find(|(_, value)| *value != parts[0].1) else {
            continue;
        };
        let kind = who.split(' ').next().unwrap_or_default();
        return Err(format!(
            "{at} {who} differs from the others in '{field}' ({}); {to} moves every {kind} alike",
            spread(parts)
        ));
    }
    Ok(())
}

/// A distribution as a finding shows it: every part's value where they
/// are few, else the different values there are.
fn spread(parts: &[(String, String)]) -> String {
    let show = |value: &String| match value.is_empty() {
        true => "none".to_string(),
        false => value.clone(),
    };
    let mut values: Vec<String> = parts.iter().map(|(_, value)| show(value)).collect();
    if values.len() > 8 {
        let mut seen = BTreeSet::new();
        values.retain(|value| seen.insert(value.clone()));
        values.truncate(8);
    }
    values.join(", ")
}

/// What each channel of a step asks, field by field.
fn channels(src: &Source) -> impl Iterator<Item = (String, &str, String)> {
    src.iter().filter_map(|(key, value)| {
        let (channel, field) = key.split_once('.')?;
        let part = (format!("channel {channel}"), field, value.value.clone());
        (channel.len() == 3).then_some(part)
    })
}

/// Whether every channel of `step` asks the same, as `to` moves them.
pub(super) fn even(step: &Step, at: &str, to: &str) -> Result<(), String> {
    let held = super::build::params(step).into_iter();
    let src: Source = held.map(|(key, value)| (key, value.clone())).collect();
    alike(channels(&src), at, to)
}

/// Whether `target` can take the step holding `src`: values where it has
/// slots for them, one value for all channels where it moves them
/// together, and a Dispense that empties the tips where it names no volume.
pub(super) fn fits(src: &mut Source, target: &Command, ctx: &Ctx) -> Result<(), String> {
    fixed(src, target, ctx)?;
    if target.channels.labels().len() == 1 {
        alike(channels(src), &format!("{}:", ctx.at), &ctx.swap.to)?;
    }
    drained(src, target, ctx)
}

/// A Dispense of `target` that has no volume to name empties its tips (a
/// 384SV Dispense). The step may move there only when it dispenses all
/// its tips hold; its volume then goes.
fn drained(src: &mut Source, target: &Command, ctx: &Ctx) -> Result<(), String> {
    let asks = SLOT.iter().any(|key| template(target, key).is_some());
    let named = src.iter().filter(|p| named(p));
    let named: Vec<String> = named.map(|(_, v)| v.value.trim().to_string()).collect();
    if !target.name.starts_with("Dispense(") || asks || named.is_empty() {
        return Ok(());
    }
    let all = |held: f64| {
        let volumes = named.iter().map(|v| v.parse::<f64>().ok());
        { volumes }.all(|v| v.is_some_and(|v| (v - held).abs() < 1e-9))
    };
    if !ctx.held.is_some_and(all) {
        let held = ctx
            .held
            .map_or("an amount only the run knows".to_string(), |h| {
                format!("{h} uL")
            });
        return Err(format!(
            "{}: the step dispenses {} uL and its tips hold {held}; a {} Dispense names no volume and empties its tips",
            ctx.at, named[0], ctx.swap.to
        ));
    }
    src.retain(|(key, _)| !key.contains(".volume"));
    Ok(())
}

/// First and last step of each tip cycle of `head`: a Load Tips and the
/// Eject Tips that ends it, or the method's last step when none does.
pub(super) fn cycles(steps: &[Step], head: &str) -> Vec<(usize, usize)> {
    let (load, eject) = (format!("Load Tips({head})"), format!("Eject Tips({head})"));
    let (mut out, mut open) = (Vec::new(), None);
    for (n, step) in steps.iter().enumerate() {
        let name = step.command_name().unwrap_or_default();
        if name == load && open.is_none() {
            open = Some(n);
        } else if let Some(first) = open.filter(|_| name == eject) {
            out.push((first, n));
            open = None;
        }
    }
    out.extend(open.map(|first| (first, steps.len() - 1)));
    out
}

/// Tips must not cross a Run Sub: the tool goes on and comes off around
/// each stretch of head steps, so a stretch owns its tips. The tip cycles
/// of a method that owns its tips.
pub(super) fn own_tips(
    steps: &[Step],
    label: &str,
    head: &str,
) -> Result<Vec<(usize, usize)>, String> {
    let cycles = cycles(steps, head);
    let only = "lynxer moves a method between heads only when it loads and ejects its own tips";
    for (n, step) in steps.iter().enumerate() {
        let name = step.command_name().unwrap_or_default();
        let loaded = cycles.iter().any(|(a, b)| (*a..=*b).contains(&n));
        let base = name.strip_suffix(&format!("({head})")).unwrap_or(&name);
        match (base, loaded) {
            ("Aspirate" | "Dispense" | "Mix", false) if base != name => {
                return Err(format!(
                    "{label} step {n}: {name} uses tips another method loaded; {only}"
                ));
            }
            ("Run Sub", true) => {
                return Err(format!(
                    "{label} step {n}: Run Sub while holding tips; {only}"
                ));
            }
            _ => {}
        }
    }
    let ejected = |(_, last): &(usize, usize)| {
        steps[*last].command_name().unwrap_or_default() == format!("Eject Tips({head})")
    };
    match cycles.last().is_some_and(|c| !ejected(c)) {
        true => Err(format!("{label}: ends holding tips a later method ejects")),
        false => Ok(cycles),
    }
}
