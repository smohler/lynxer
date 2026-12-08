//! Parts of names a method works with. A hash keeps a name equal to
//! itself, not its parts, so a name a method finds by part stays as it is:
//! - the pattern of a comparison MM4 makes by part of a value (`If scheme
//!   BeginsWith "Fine"` keeps `Fine Transfer`);
//! - the text around the variables of a value a method builds
//!   (`DDX-96-340NF_#n,D2#` names the tipbox `DDX-96-340NF_01`).
//!
//! A part shorter than three characters, a number or a flag is not one.
use crate::model::{Pattern, Place};
use crate::stop;
use lynxer::model::method::{MM4Method, Step};
use std::collections::BTreeSet;

/// Operators that compare by part of a value, and where the part stands.
const PARTIAL: &[(&str, Place)] = &[
    ("beginswith", Place::Begin),
    ("endswith", Place::End),
    ("contains", Place::Anywhere),
    ("omits", Place::Anywhere),
    ("matches", Place::Anywhere),
];

impl Pattern {
    /// Whether a method could find this pattern in `name` (lowercase).
    pub fn holds(&self, name: &str) -> bool {
        match self.place {
            Place::Begin => name.starts_with(&self.text),
            Place::End => name.ends_with(&self.text),
            Place::Anywhere => name.contains(&self.text),
        }
    }
}

/// Every pattern `methods` compare or build names with.
pub fn patterns(methods: &[MM4Method], stop: &BTreeSet<String>) -> Vec<Pattern> {
    let mut out = Vec::new();
    for step in methods.iter().flat_map(|m| m.steps()) {
        compared(step, &mut out);
        built(step, &mut out);
    }
    let named = |p: &Pattern| {
        let text = &p.text;
        text.chars().count() >= 3 && text.chars().any(char::is_alphanumeric)
    };
    out.retain(|p| named(p) && stop::chosen(&p.text, stop));
    out.sort();
    out.dedup();
    out
}

/// The literal a step compares a variable with by part.
fn compared(step: &Step, out: &mut Vec<Pattern>) {
    let get = |k: &str| step.get_parameter(k).unwrap_or_default().to_lowercase();
    if get("UseValueVariable") == "true" {
        return;
    }
    let operator = get("Operator");
    if let Some((_, place)) = PARTIAL.iter().find(|(op, _)| *op == operator) {
        let text = get("VariableValue").trim().to_string();
        out.push(Pattern {
            text,
            place: *place,
            built: false,
        });
    }
}

/// The text around the `#variable#` tokens of each value a step builds:
/// the first part begins the name, the last ends it.
fn built(step: &Step, out: &mut Vec<Pattern>) {
    let items = step
        .properties
        .parameters
        .iter()
        .flat_map(|d| &d.items.items);
    let values = items.filter_map(|i| i.simple.get(1)).map(|s| &s.value);
    for value in values.filter(|v| v.matches('#').count() >= 2) {
        let parts: Vec<&str> = value.split('#').step_by(2).collect();
        let last = parts.len() - 1;
        for (i, part) in parts.iter().enumerate() {
            let place = match i {
                0 => Place::Begin,
                _ if i == last => Place::End,
                _ => Place::Anywhere,
            };
            let text = part.to_lowercase();
            out.push(Pattern {
                text,
                place,
                built: true,
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_pattern_holds_where_the_method_looks() {
        let begin = Pattern {
            text: "low".to_string(),
            place: Place::Begin,
            built: false,
        };
        assert!(begin.holds("low volume") && !begin.holds("blood slow"));
        let end = Pattern {
            text: "_tips".to_string(),
            place: Place::End,
            built: false,
        };
        assert!(end.holds("dye_tips") && !end.holds("dye_tips_01"));
    }
}
