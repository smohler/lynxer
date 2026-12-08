//! A `.met` method rewritten through lynxer's parser and writer (which
//! round-trip every fleet method): parameter values and the resource map's
//! nests and labware change; parameter keys, command names and ids, which
//! MM4 defines, never do. With `--strip`, prose (`strip::PROSE`) becomes
//! neutral text.
use crate::model::Mapper;
use crate::strip;
use lynxer::model::method::MM4Method;

/// `method` with the names it holds hashed.
pub fn rewrite(method: &mut MM4Method, map: &mut Mapper) {
    for prop in &mut method.properties.simple_properties {
        match map.strip && prop.name == "Description" {
            true => prop.value = strip::prose(&prop.value, map),
            false => swap(&mut prop.value, map),
        }
    }
    for stack in method
        .resource_maps
        .iter_mut()
        .flat_map(|m| m.stacks.iter_mut())
    {
        swap(&mut stack.location_name, map);
        for elem in &mut stack.elements {
            swap(&mut elem.name, map);
            swap(&mut elem.labware_name, map);
        }
    }
    for step in method.steps_mut() {
        let command = step.command_name().unwrap_or_default();
        let items = step.properties.parameters.iter_mut();
        for item in items.flat_map(|d| d.items.items.iter_mut()) {
            let key = item
                .simple
                .first()
                .map(|s| s.value.clone())
                .unwrap_or_default();
            let Some(value) = item.simple.get_mut(1) else {
                continue;
            };
            match map.strip && strip::is_prose(&command, &key) {
                true => value.value = strip::prose(&value.value, map),
                false => swap(&mut value.value, map),
            }
        }
    }
}

fn swap(value: &mut String, map: &mut Mapper) {
    if let Some(new) = map.value(value) {
        *value = new;
    }
}

/// A method's text, or `None` when lynxer cannot read it (copied as it is
/// and caught by the audit).
pub fn parse(text: &str) -> Option<MM4Method> {
    MM4Method::from_str(text).ok()
}
