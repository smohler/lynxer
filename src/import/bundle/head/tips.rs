//! Tips never carry across tools that cannot load them
//! (tests/features/import/heads.feature, "Tips"). When the destination tool
//! cannot load a tipbox the methods load from, a tipbox the destination
//! already defines stands in: one in the tool's format whose tip type has a
//! loading depth for the tool's mandrel and holds the largest volume a
//! channel carries; of those the smallest, of equals the one filtered like
//! the bundle's, then by name. The bundle's tipbox and tip type are then
//! not installed.
use super::need::Needs;
use crate::export::files::text;
use crate::model::configuration::hardware::Hardware;
use crate::model::head::{Choice, Report, Spot, Tool};
use crate::model::install::Side;
use crate::model::traits::MM4File;
use crate::model::user::tips::{Tip, Tipbox};
use crate::model::zip::InstrumentData;
use std::collections::BTreeMap;

/// What the destination's `head` tool loads; `None` when its Lynx.config
/// does not say (no mandrel type), so nothing can be judged.
pub(super) fn tool(dest: &Side, head: &str) -> Option<Tool> {
    let files = dest.files.workspace.iter();
    let lynx = files
        .into_iter()
        .find(|e| e.path == "Configuration/Lynx.config")?;
    let hardware = <Hardware as MM4File>::from_str(text(lynx).ok()?).ok()?;
    let parts = hardware.pipette_tools.iter();
    let part = parts
        .into_iter()
        .find(|t| t.get("Name").map(|n| n.trim()) == Some(head))?;
    let count = |key: &str, usual: u32| {
        let held = part.get(key).and_then(|v| v.trim().parse().ok());
        held.unwrap_or(usual)
    };
    Some(Tool {
        name: head.to_string(),
        mandrel: part.get("MandrelType")?.trim().to_string(),
        // A VVP96 writes no tip grid: 96 channels, 8 x 12.
        rows: count("TipRows", 8),
        cols: count("TipColumns", 12),
        max: part.get("MaxVolume").and_then(|v| v.trim().parse().ok()),
    })
}

/// Does a tip type's `LoadingDepths` (`L;7.2,LV;7.2`) name the mandrel?
fn depth(tip: &Tip, mandrel: &str) -> bool {
    let depths = tip.loading_depths.as_deref().unwrap_or_default();
    let mut keys = depths.split(',').filter_map(|d| d.split(';').next());
    keys.any(|key| key.trim() == mandrel)
}

fn tip<'a>(data: &'a InstrumentData, tipbox: &Tipbox) -> Option<&'a Tip> {
    data.tiptype(tipbox.tip_type.as_deref()?)
}

/// Whether `tool` loads a tipbox of the bundle. One whose tip type or
/// loading depths the bundle does not carry cannot be judged and stays.
pub(super) fn loads(tool: &Tool, tipbox: &Tipbox, tip: Option<&Tip>) -> bool {
    let depths = tip.filter(|t| t.loading_depths.is_some());
    (tipbox.rows, tipbox.cols) == (tool.rows, tool.cols)
        && depths.is_none_or(|t| depth(t, &tool.mandrel))
}

/// `Some(true)` for a filtered tip (`...F`), `Some(false)` for `...NF`.
fn filtered(name: &str) -> Option<bool> {
    match (name.ends_with("NF"), name.ends_with('F')) {
        (true, _) => Some(false),
        (_, true) => Some(true),
        _ => None,
    }
}

/// The destination's tipbox for `tool` that holds `need` uL a channel:
/// the smallest, of equals the one filtered like `like`, then by name.
pub(super) fn choose<'a>(
    dest: &'a InstrumentData,
    tool: &Tool,
    need: f64,
    like: &str,
) -> Option<(&'a Tipbox, &'a Tip)> {
    let sets = [&dest.tipboxes, &dest.system_tipboxes];
    let boxes = sets.into_iter().flat_map(|c| c.tipboxes.iter().flatten());
    let mut fit: Vec<(&Tipbox, &Tip)> = boxes
        .filter(|b| (b.rows, b.cols) == (tool.rows, tool.cols))
        .filter_map(|b| Some((b, tip(dest, b)?)))
        .filter(|(_, t)| depth(t, &tool.mandrel) && t.volume >= need)
        .collect();
    let other = |t: &Tip| filtered(&t.name) != filtered(like);
    fit.sort_by(|a, b| {
        let size = a.1.volume.total_cmp(&b.1.volume);
        let alike = other(a.1).cmp(&other(b.1));
        size.then(alike).then_with(|| a.0.name.cmp(&b.0.name))
    });
    fit.into_iter().next()
}

/// A choice per nest the methods load tips from whose tipbox `tool`
/// cannot load; a blocking finding where the destination defines none that
/// fits.
pub(super) fn picks(bundle: &Side, dest: &Side, tool: &Tool, needs: Needs, report: &mut Report) {
    for (at, need) in needs {
        let Some(was) = bundle.data.tipbox(&at.id) else {
            continue;
        };
        let held = tip(&bundle.data, was);
        let own = held.map_or(0.0, |t| t.volume);
        if loads(tool, was, held) {
            continue;
        }
        if need.is_none() {
            let (was, name) = (&was.name, &tool.name);
            once(&mut report.notes, format!(
                "Tips: a volume moved with '{was}' is only known when the method runs; choosing a {name} tipbox that holds its {own} uL"
            ));
        }
        let need = need.unwrap_or(own);
        let like = held.map_or(was.name.as_str(), |t| t.name.as_str());
        match choose(&dest.data, tool, need, like) {
            Some(found) => report.tips.push(choice(tool, was, at, found)),
            None => once(
                &mut report.blocking,
                none(was, tool, need, dest.data.name()),
            ),
        }
    }
}

fn choice(tool: &Tool, was: &Tipbox, at: Spot, (tipbox, tip): (&Tipbox, &Tip)) -> Choice {
    Choice {
        tool: tool.name.clone(),
        was: was.name.clone(),
        was_tip: was.tip_type.clone().unwrap_or_default(),
        at,
        id: tipbox.id.clone(),
        tipbox: tipbox.name.clone(),
        tip: tip.name.clone(),
        sites: Vec::new(),
    }
}

fn once(lines: &mut Vec<String>, line: String) {
    if !lines.contains(&line) {
        lines.push(line);
    }
}

fn none(was: &Tipbox, tool: &Tool, need: f64, dest: &str) -> String {
    let (name, rows, cols, mandrel) = (&tool.name, tool.rows, tool.cols, &tool.mandrel);
    format!(
        "The methods load tips from '{}', which the {name} tool cannot load; '{dest}' defines no {rows}x{cols} tipbox whose tip type has a loading depth for the {name} mandrel ({mandrel}) and holds {need} uL",
        was.name
    )
}

/// What the import reports for each tipbox chosen: the nest it sits on,
/// given where every bundle nest was placed (by `<worktable>#<nest>`).
pub fn told(choices: &[Choice], nests: &BTreeMap<String, String>) -> Vec<String> {
    let mut out = Vec::new();
    for choice in choices {
        for site in &choice.sites {
            let key = crate::import::bundle::place::key(&site.worktable, &site.nest);
            let nest = nests.get(&key).unwrap_or(&site.nest);
            let note = format!(
                "Tips: {} cannot load '{}'; '{}' loads '{}' (tip type '{}') on nest {nest}",
                choice.tool, choice.was, site.instance, choice.tipbox, choice.tip
            );
            if !out.contains(&note) {
                out.push(note);
            }
        }
    }
    out
}
