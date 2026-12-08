//! Tipbox instances after tipboxes were chosen for the
//! destination tool: every instance of a replaced tipbox names the
//! destination's, Set Tip Type names its tip type, and the bundle's tipbox
//! and tip type leave the bundle so the import does not install them.
use crate::export::files::text;
use crate::export::prune::prune;
use crate::import::bundle::errors::InstallError;
use crate::model::head::{Choice, Site};
use crate::model::install::Side;
use crate::model::method::{MM4Method, Step};
use std::collections::BTreeSet;

/// (instance, the tip type it held, the tip type it holds now) of one method.
type Moved = Vec<(String, String, String)>;

/// Point `method` at the chosen tipboxes; whether anything changed. Each
/// choice learns the instances it replaces.
pub(super) fn method(method: &mut MM4Method, choices: &mut [Choice]) -> bool {
    let mut moved = Moved::new();
    for map in &mut method.resource_maps {
        for stack in &mut map.stacks {
            for elem in &mut stack.elements {
                let (table, nest) = (&map.worktable_name, &stack.location_name);
                let here = |c: &&mut Choice| {
                    c.at.id == elem.labware_id && c.at.worktable == *table && c.at.nest == *nest
                };
                let Some(choice) = choices.iter_mut().find(here) else {
                    continue;
                };
                elem.labware_id = choice.id.clone();
                elem.labware_name = choice.tipbox.clone();
                elem.category = "Tipbox".to_string();
                let site = Site {
                    worktable: table.clone(),
                    nest: nest.clone(),
                    instance: elem.name.clone(),
                };
                if !choice.sites.contains(&site) {
                    choice.sites.push(site);
                }
                moved.push((
                    elem.name.clone(),
                    choice.was_tip.clone(),
                    choice.tip.clone(),
                ));
            }
        }
    }
    let renamed = rename(method.steps_mut(), &moved);
    renamed || !moved.is_empty()
}

fn starts(step: &Step, command: &str) -> bool {
    let name = step.command_name().unwrap_or_default();
    name.starts_with(command)
}

/// Each Set Tip Type naming a replaced tip type names the tip type of the
/// tipbox the next Load Tips loads from; when that Load Tips does not say
/// which, of the first instance of the method that held the old tip type.
fn rename(steps: &mut [Step], moved: &Moved) -> bool {
    let mut changed = false;
    for at in 0..steps.len() {
        if !starts(&steps[at], "Set Tip Type(") {
            continue;
        }
        let mut loads = steps[at + 1..].iter().filter(|s| starts(s, "Load Tips("));
        let keys = ["plate", "plateVariable"];
        let from = loads.next().map(|s| keys.map(|k| s.get_parameter(k)));
        let from: Vec<String> = from.into_iter().flatten().flatten().collect();
        let Some(value) = tip_name(&mut steps[at]) else {
            continue;
        };
        let held = |m: &&(String, String, String)| m.1 == *value;
        let loaded = moved.iter().filter(held).find(|m| from.contains(&m.0));
        let Some(new) = loaded.or_else(|| moved.iter().find(held)) else {
            continue;
        };
        changed |= *value != new.2;
        *value = new.2.clone();
    }
    changed
}

/// The value of a Set Tip Type step's `tipTypeName`.
fn tip_name(step: &mut Step) -> Option<&mut String> {
    let items = step.properties.parameters.iter_mut();
    let mut items = items.flat_map(|d| d.items.items.iter_mut());
    let named = items.find(|i| i.simple.len() > 1 && i.simple[0].value == "tipTypeName");
    named.map(|i| &mut i.simple[1].value)
}

/// Take the replaced tipboxes no nest holds any more out of the bundle,
/// and each tip type no tipbox left in the bundle and no step names.
pub(super) fn drop(
    bundle: &mut Side,
    methods: &[MM4Method],
    choices: &[Choice],
) -> Result<(), InstallError> {
    if choices.is_empty() {
        return Ok(());
    }
    let left = unplaced(methods, choices);
    let gone: BTreeSet<&str> = left.iter().map(|c| c.at.id.as_str()).collect();
    let data = &bundle.data;
    let sets = [&data.tipboxes, &data.system_tipboxes];
    let boxes = sets.into_iter().flat_map(|c| c.tipboxes.iter().flatten());
    let kept = boxes.filter(|b| !gone.contains(b.id.as_str()));
    let mut named: BTreeSet<String> = kept.filter_map(|b| b.tip_type.clone()).collect();
    let steps = methods.iter().flat_map(|m| m.steps());
    named.extend(steps.filter_map(|s| s.get_parameter("tipTypeName")));
    let tips: BTreeSet<&str> = left.iter().map(|c| c.was_tip.as_str()).collect();
    let files = &mut bundle.files;
    for entry in files.workspace.iter_mut().chain(files.system.iter_mut()) {
        let xml = if entry.path.ends_with("TipboxType.config") {
            prune(text(entry)?, "MMLabware", |_, id| !gone.contains(id))
        } else if entry.path.ends_with("TipType.config") {
            let stays = |name: &str, _: &str| !tips.contains(name) || named.contains(name);
            prune(text(entry)?, "MMTipType", stays)
        } else {
            continue;
        };
        let xml = xml.map_err(|e| InstallError::Xml(entry.path.clone(), e))?;
        entry.bytes = xml.into_bytes();
    }
    Ok(())
}

/// The choices whose old tipbox no nest of any method holds any more.
fn unplaced<'a>(methods: &[MM4Method], choices: &'a [Choice]) -> Vec<&'a Choice> {
    let maps = methods.iter().flat_map(|m| &m.resource_maps);
    let elems = maps.flat_map(|m| &m.stacks).flat_map(|s| &s.elements);
    let placed: BTreeSet<&str> = elems.map(|e| e.labware_id.as_str()).collect();
    let left = choices.iter();
    left.filter(|c| !placed.contains(c.at.id.as_str()))
        .collect()
}
