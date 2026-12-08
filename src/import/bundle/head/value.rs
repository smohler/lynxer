//! One step rewritten for the other head: every parameter the destination
//! command takes, filled from the source step where the two agree.
use super::build::{item, params, retarget, typed, usual};
use crate::model::catalog::{Command, Param};
use crate::model::head::{Names, Quadrants, Swap};
use crate::model::method::{ParameterItem, SimpleParameter, Step};
use std::collections::BTreeSet;

/// Source parameters with no counterpart that do not change the work.
const QUIET: [&str; 5] = [
    "VID",
    "headerMapping",
    "multiVVPParametersTable",
    "tipLoadForceString",
    "preAspirateLLD",
];

pub(super) struct Ctx<'a> {
    /// `<method> step <n>`, for findings.
    pub at: &'a str,
    pub swap: &'a Swap,
    pub names: &'a Names,
    /// Set when each tip cycle is written once per quadrant.
    pub quads: Option<&'a Quadrants>,
    /// What a channel's tip holds before the step, when known.
    pub held: Option<f64>,
    pub notes: &'a mut Vec<String>,
}

type Source = Vec<(String, SimpleParameter)>;

fn get<'a>(src: &'a Source, key: &str) -> Option<&'a SimpleParameter> {
    src.iter().find(|(k, _)| k == key).map(|(_, v)| v)
}

/// `A01.volume` -> `volume`; `None` for a parameter of the whole step.
fn field(name: &str) -> Option<&str> {
    let (ch, field) = name.split_once('.')?;
    let b = ch.as_bytes();
    let label = b.len() == 3 && b[0].is_ascii_uppercase() && b[1..].iter().all(u8::is_ascii_digit);
    label.then_some(field)
}

/// The catalog's parameter behind a concrete name.
pub(super) fn template<'a>(cmd: &'a Command, name: &str) -> Option<&'a Param> {
    let per_channel = field(name).map(|f| format!("{{ch}}.{f}"));
    let is = |p: &&Param| p.name == name || Some(p.name) == per_channel.as_deref();
    cmd.params.iter().find(is)
}

fn held(step: &Step) -> Source {
    let held = params(step).into_iter();
    held.map(|(k, v)| (k, v.clone())).collect()
}

/// `step` as a step of `target`, or why it cannot be one.
pub(super) fn convert(
    step: &Step,
    source: Option<&Command>,
    target: &'static Command,
    ctx: &mut Ctx,
) -> Result<Step, String> {
    let mut src = held(step);
    let schema = target.expanded_params();
    super::simple::fits(&mut src, target, ctx)?;
    // SV names its plate through a variable; a plate picked from the
    // worktable is written `plate`, as MethodManager writes it.
    let plate = get(&src, "plate").filter(|p| !p.value.is_empty()).cloned();
    let direct = plate.filter(|_| template(target, "plate").is_none());
    let tips = target.name.starts_with("Load Tips(");
    let (mut used, mut items) = (BTreeSet::new(), Vec::new());
    for (name, param) in &schema {
        match (&direct, name.as_str()) {
            (Some(plate), "plateVariable") => {
                used.insert("plate".to_string());
                items.push(item("plate", plate.clone()));
            }
            (Some(_), "height") if tips => {}
            (Some(_), "commandFlags") if tips => items.push(item(name, typed(param.ty, "11"))),
            _ => items.push(item(
                name,
                pick(name, param, &src, source, target, ctx, &mut used),
            )),
        }
    }
    literals(&mut items, &src, &mut used);
    unplaced(&src, &used, source, ctx);
    Ok(retarget(step, target, items))
}

/// The value of one destination parameter.
fn pick(
    name: &str,
    param: &Param,
    src: &Source,
    source: Option<&Command>,
    target: &Command,
    ctx: &mut Ctx,
    used: &mut BTreeSet<String>,
) -> SimpleParameter {
    // A channel the source lacks takes what its first channel holds.
    let first = field(name).map(|f| format!("A01.{f}"));
    let key = [Some(name.to_string()), first]
        .into_iter()
        .flatten()
        .find(|k| get(src, k).is_some());
    let held = key.as_ref().and_then(|k| get(src, k));
    used.extend(key.clone());
    let was = key
        .as_ref()
        .and_then(|k| source.and_then(|c| template(c, k)));
    match (param.reference, held) {
        (Some("vid"), _) => typed(param.ty, target.id),
        (Some(kind @ ("pressure" | "scheme" | "motion")), Some(v))
            if was.and_then(|p| p.reference) != Some(kind) =>
        {
            typed(param.ty, &stand_in(kind, &v.value, ctx, true))
        }
        (Some(kind @ ("pressure" | "scheme" | "motion")), None) => {
            let usual = param.default.unwrap_or("");
            typed(param.ty, &stand_in(kind, usual, ctx, false))
        }
        (_, Some(v)) if name.contains("lags") => flags(name, param, v, was, ctx),
        (_, Some(v)) if v.is_null || v.param_type.as_deref() == Some(param.ty) => v.clone(),
        // A step that writes no offset sits at A1, whatever the fleet's
        // most frequent offset is (`columnOffset=10` on Mix(96SV)).
        (_, None) if matches!(name, "rowOffset" | "columnOffset") => typed(param.ty, "0"),
        _ => usual(name, param),
    }
}

/// Flag words differ per head. The source head's usual word becomes the
/// destination's usual word; an unusual one is kept and pointed out.
fn flags(
    name: &str,
    param: &Param,
    held: &SimpleParameter,
    was: Option<&Param>,
    ctx: &mut Ctx,
) -> SimpleParameter {
    let usual_here = was.and_then(|p| p.default) == Some(held.value.as_str());
    if usual_here || was.is_none() {
        return usual(name, param);
    }
    let (at, from) = (ctx.at, &ctx.swap.from);
    let note = format!(
        "{at}: {name}={} kept as written for {from}; check the step in MethodManager",
        held.value
    );
    ctx.notes.push(note);
    held.clone()
}

/// The destination's profile standing in for the one the step named: the
/// one of the same name, else the destination's first.
fn stand_in(kind: &str, was: &str, ctx: &mut Ctx, tell: bool) -> String {
    let (list, label) = match kind {
        "pressure" => (&ctx.names.pressures, "pressure"),
        "scheme" => (&ctx.names.schemes, "pipette scheme"),
        _ => (&ctx.names.motions, "motion profile"),
    };
    let same = list.iter().find(|n| n.eq_ignore_ascii_case(was));
    let Some(pick) = same.or(list.first()).filter(|_| !was.is_empty()) else {
        return was.to_string();
    };
    if tell && same.is_none() {
        let to = &ctx.swap.to;
        let note = format!("'{was}' has no {label} of that name for {to}; using '{pick}'");
        if !ctx.notes.contains(&note) {
            ctx.notes.push(note);
        }
    }
    pick.clone()
}

/// What the catalog's schema has no slot for and the step still needs.
fn literals(items: &mut Vec<ParameterItem>, src: &Source, used: &mut BTreeSet<String>) {
    volumes(items, src, used);
    offsets(items, src, used);
}

/// An SV step is known to the catalog with its volume in a variable; a
/// fixed volume sits in `<ch>.volume` just before it.
fn volumes(items: &mut Vec<ParameterItem>, src: &Source, used: &mut BTreeSet<String>) {
    let name = |i: &ParameterItem| i.simple[0].value.clone();
    let has = items.iter().any(|i| name(i).ends_with(".volume"));
    let mut at = 0;
    while !has && at < items.len() {
        let key = name(&items[at]);
        let literal = key
            .strip_suffix("Variable")
            .filter(|k| k.ends_with(".volume"));
        if let Some((key, value)) = literal.and_then(|k| Some((k, get(src, k)?))) {
            used.insert(key.to_string());
            items.insert(at, item(key, value.clone()));
            at += 1;
        }
        at += 1;
    }
}

/// The catalog knows most liquid commands without a literal `rowOffset` or
/// `columnOffset`, yet a quadrant pass lands by them. One the source holds
/// sits right after the plate, in place of an offset variable left empty,
/// as the fleet writes it.
fn offsets(items: &mut Vec<ParameterItem>, src: &Source, used: &mut BTreeSet<String>) {
    let name = |i: &ParameterItem| i.simple[0].value.clone();
    // Column first: both land right after the plate, the row ahead.
    for axis in ["columnOffset", "rowOffset"] {
        let held = get(src, axis).filter(|v| !v.value.is_empty());
        let Some(value) = held.filter(|_| !items.iter().any(|i| name(i) == axis)) else {
            continue;
        };
        let var = format!("{axis}Variable");
        items.retain(|i| name(i) != var || !i.simple[1].value.is_empty());
        let plate = |i: &ParameterItem| matches!(name(i).as_str(), "plate" | "plateVariable");
        let after = items
            .iter()
            .rposition(plate)
            .map_or(items.len(), |at| at + 1);
        items.insert(after, item(axis, value.clone()));
        used.insert(axis.to_string());
    }
}

/// A note for what the source step set that the destination has no place for.
fn unplaced(src: &Source, used: &BTreeSet<String>, source: Option<&Command>, ctx: &mut Ctx) {
    let mut lost = Vec::new();
    for (key, value) in src.iter().filter(|(k, _)| !used.contains(k)) {
        let other_channel = field(key).is_some() && !key.starts_with("A01.");
        let usual = source
            .and_then(|c| template(c, key))
            .and_then(|p| p.default);
        let quiet = QUIET.iter().any(|q| key.starts_with(q));
        let unset = value.is_null || value.value.is_empty() || usual == Some(&value.value);
        if !(other_channel || quiet || unset) {
            lost.push(format!("{key}={}", value.value));
        }
    }
    if !lost.is_empty() {
        let (at, to) = (ctx.at, &ctx.swap.to);
        ctx.notes
            .push(format!("{at}: {to} has no place for {}", lost.join(", ")));
    }
}
