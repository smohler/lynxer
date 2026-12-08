//! A `.met` method rewritten through lynxer's parser and writer (which
//! round-trip every fleet method): parameter values and the resource map's
//! nests and labware change; parameter keys, command names and ids, which
//! MM4 defines, never do.
use crate::model::Mapper;
use lynxer::model::method::MM4Method;

/// `method` with the names it holds hashed.
pub fn rewrite(method: &mut MM4Method, map: &mut Mapper) {
    let swap = |value: &mut String, map: &mut Mapper| {
        if let Some(new) = map.value(value) {
            *value = new;
        }
    };
    for prop in &mut method.properties.simple_properties {
        swap(&mut prop.value, map);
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
    let steps = method.steps_mut().iter_mut();
    let items = steps
        .flat_map(|s| s.properties.parameters.iter_mut())
        .flat_map(|d| d.items.items.iter_mut());
    for item in items {
        if let Some(value) = item.simple.get_mut(1) {
            swap(&mut value.value, map);
        }
    }
}

/// A method's text, or `None` when lynxer cannot read it (copied as it is
/// and caught by the audit).
pub fn parse(text: &str) -> Option<MM4Method> {
    MM4Method::from_str(text).ok()
}
