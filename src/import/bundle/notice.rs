//! Lynxer's opinions are flagged where the operator sees them. A method
//! lynxer rewrote on import is no longer the method that was validated, so
//! it opens with a Comment saying what changed and a Show Message that holds
//! the run until someone acknowledges it. Whoever revalidates the method
//! removes both.
use super::head::build::plain;
use crate::mock::catalog::command;
use crate::model::method::Step;

/// Starts the header Comment of every method lynxer rewrote.
pub const MARK: &str = "lynxer:revalidate::";

/// Open `steps` with the header for `what` lynxer did; the steps added.
pub(super) fn flag(steps: &mut Vec<Step>, what: &str) -> usize {
    let (Some(comment), Some(message)) = (command("Comment"), command("Show Message")) else {
        return 0;
    };
    let Some(like) = steps.first().cloned() else {
        return 0;
    };
    let note = format!(
        "{MARK} {what} on import. This is not the method that was validated: revalidate it, then remove this comment and the message below."
    );
    let shown = format!(
        "lynxer changed this method on import: {what}. It has not been validated since. Revalidate it before use, then remove this message."
    );
    let header = [
        enabled(plain(&like, comment, &[("Comment", &note)])),
        enabled(plain(&like, message, &[("Message", &shown)])),
    ];
    // Every target moves down with the steps the header pushes.
    jumps(steps, |_, target| target + header.len());
    steps.splice(0..0, header);
    2
}

/// The header runs even when the step it was shaped after is disabled.
fn enabled(mut step: Step) -> Step {
    for prop in &mut step.properties.simple_properties {
        if prop.name == "Enabled" {
            prop.value = "True".to_string();
        }
    }
    step
}

/// Go To Step names its target by position. Every jump takes the target
/// `to` returns for (where the jump sits, the target it names).
pub(super) fn jumps(steps: &mut [Step], to: impl Fn(usize, usize) -> usize) {
    for (here, step) in steps.iter_mut().enumerate() {
        if step.command_name().as_deref() != Some("Go To Step") {
            continue;
        }
        let items = step.properties.parameters.iter_mut();
        for item in items.flat_map(|p| &mut p.items.items) {
            let target = item.simple.first().map(|k| k.value.as_str()) == Some("TargetStep");
            let value = item.simple.get_mut(1).filter(|_| target);
            let moved = value.and_then(|v| Some((to(here, v.value.parse::<usize>().ok()?), v)));
            if let Some((n, value)) = moved {
                value.value = n.to_string();
            }
        }
    }
}
