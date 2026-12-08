//! Assemble one method (plus its scripts) for an instrument.
use super::blocks::{compose, LID};
use super::context::{bind, Context};
use super::steps::Filler;
use super::templates::{Op, Piece, Template};
use super::tour::{lidded, render, vars, Vars};
use crate::model::method::{
    CollectionProperties, MM4Method, MethodProperties, SimpleProperty, Step, StepItems,
    StepsCollection,
};
use crate::model::mock::{Dimensions, GeneratedMethod, Instrument, Refs};
use rand::Rng;

const METHOD_TYPE: &str = "MethodManager.Data.Dto.MethodDto, MethodManager.Data";
const SMTP: &[(&str, &str)] = &[
    ("SendEmailNotification", "False"),
    ("UseGlobalEmailSettings", "True"),
    ("Sender", ""),
    ("SMTPServer", ""),
    ("SMTPPort", "587"),
    ("SMTPUser", ""),
    ("SMTPPassword", ""),
    ("SMTPEnableSsl", "True"),
    ("NotificationInTestMode", "False"),
    ("NotificationStart", "False"),
    ("NotificationPauseOrError", "False"),
    ("NotificationFinish", "False"),
    ("Recipients", ""),
];

pub fn generate(
    rng: &mut impl Rng,
    inst: &Instrument,
    index: usize,
    template: Option<Template>,
) -> GeneratedMethod {
    // `--with wild`: a wild method when one survives the check, else a mock one.
    let wild =
        (template.is_none() && inst.dims.wild).then(|| super::wild::generate(rng, inst, index));
    if let Some(method) = wild.flatten() {
        return method;
    }
    // Composed workflows are half of all methods; the fleet's fixed shapes share the rest.
    let template = template.unwrap_or_else(|| match rng.gen_bool(0.5) {
        true => Template::Workflow,
        false => Template::ALL[rng.gen_range(0..Template::ALL.len() - 1)],
    });
    let name = label(template, inst, index);
    if let (Template::Stamp, Some(stamp)) = (template, inst.dims.stamp) {
        return super::quadrant::generate(rng, inst, name, stamp);
    }
    let (ctx, refs) = (Context::new(inst), refs(inst, &name));
    made(rng, inst, (name, refs), &ctx, Some(template))
}

/// One method named `name`, with `refs` its reference state, shaped by
/// `template`, or wild when `None`: wild pieces, lid steps where they were
/// drawn, volumes over the whole range.
pub(super) fn made(
    rng: &mut impl Rng,
    inst: &Instrument,
    (name, refs): (String, Refs),
    ctx: &Context,
    template: Option<Template>,
) -> GeneratedMethod {
    let mut binding = bind(rng, ctx);
    let lids = matches!(template, None | Some(Template::Workflow));
    let lid = lids.then(|| lidded(&mut binding, inst)).flatten();
    let estimate_time = rng.gen_bool(0.3);
    let smtp = rng.gen_bool(0.5);
    let mut filler = Filler::new(rng, ctx, &binding, estimate_time);
    filler.refs = refs;
    filler.draw_spread(inst.dims.varied);
    let pieces = match template {
        Some(t) => shape(&mut filler, t, &inst.dims),
        None => super::wild::pieces(filler.rng, inst.dims.branches, lid.is_some()),
    };
    let top = super::capacity::top(inst, &binding, &pieces, ctx.max_volume);
    filler.top = template.map(|_| top);
    let steps = run_pieces(&mut filler, &pieces, inst, lid, template.is_some());
    let variables = std::mem::take(&mut filler.refs.added);
    let method = assemble(steps, &binding.map, smtp);
    let scripts = pieces
        .iter()
        .filter_map(|p| match p {
            Piece::Op(Op::RunScript(stem)) => Some(stem.to_string()),
            _ => None,
        })
        .collect();
    GeneratedMethod {
        name,
        method,
        scripts,
        variables,
        helpers: Vec::new(),
    }
}

/// `Stamp 96SV 01`: template, head, position among the workspace's methods.
fn label(template: Template, inst: &Instrument, index: usize) -> String {
    let (shape, head) = (template.title(), inst.dims.head.as_str());
    format!("{shape} {head} {index:02}")
}

/// Reference state for one method: the workspace table as methods before it
/// left it, the programmer's style, and `Workflow24SV06` as its tidy scope.
pub(super) fn refs(inst: &Instrument, name: &str) -> Refs {
    Refs {
        on: inst.dims.references,
        style: Some(inst.dims.style),
        scope: name.replace(' ', ""),
        table: inst
            .variables
            .variables
            .variable
            .iter()
            .map(|v| (v.name.clone(), v.value.clone()))
            .collect(),
        elsewhere: assigned(&inst.methods),
        ..Refs::default()
    }
}

/// Every variable the methods generated so far assign.
fn assigned(methods: &[GeneratedMethod]) -> Vec<String> {
    let all: Vec<MM4Method> = methods.iter().map(|m| m.method.clone()).collect();
    crate::export::uses::uses(&all)
        .assigned
        .into_iter()
        .collect()
}

/// The template's pieces; runnable methods drop what a test-mode run cannot resolve.
fn shape<R: Rng>(f: &mut Filler<'_, R>, template: Template, dims: &Dimensions) -> Vec<Piece> {
    let runnable = dims.runnable;
    let pieces = match template {
        Template::Workflow => compose(f.rng, dims.branches),
        t => t.ops(dims.branches).into_iter().map(Piece::Op).collect(),
    };
    pieces
        .into_iter()
        .filter(|p| !(runnable && matches!(p, Piece::Op(Op::RunScript(_) | Op::Storage))))
        .collect()
}

/// Steps for `pieces`. Line blocks take the tour's placeholder values, drawn
/// once, on first use, so methods without line blocks draw nothing extra.
/// `to_ends`: a lid block goes to the method's ends (wild methods keep their
/// lid steps where they were drawn).
fn run_pieces<R: Rng>(
    f: &mut Filler<'_, R>,
    pieces: &[Piece],
    inst: &Instrument,
    lid: Option<String>,
    to_ends: bool,
) -> Vec<Step> {
    let mut values: Option<Vars> = None;
    let (mut out, mut lid_steps) = (Vec::new(), Vec::new());
    for piece in pieces {
        let steps: Vec<Step> = match piece {
            Piece::Op(op) => f.op(*op).into_iter().collect(),
            Piece::Lines(lines) => {
                let v = values.get_or_insert_with(|| {
                    let mut v = vars(f, inst);
                    let lid = lid.clone().unwrap_or_else(|| v["plate"].clone());
                    v.insert("lid", lid);
                    v
                });
                let steps = render(f, v, lines);
                // The lid block's steps go to the method's ends, below.
                // A second lid block is drawn (no draw moves) and dropped.
                match to_ends && *lines == LID {
                    true if lid_steps.is_empty() => std::mem::replace(&mut lid_steps, steps),
                    true => Vec::new(),
                    false => steps,
                }
            }
        };
        // Variables these steps reference that the method assigns itself.
        out.extend(f.assignments());
        out.extend(steps);
    }
    ends(lid_steps, &mut out);
    out
}

/// A workflow that handles a lid takes it off before anything touches the
/// plate (right after the leading Comment) and puts it back as its last
/// step, so it never pipettes under it, however often it runs. The block is
/// rendered where it was drawn, so no draw moves. Get Lid keeps the lid in
/// the gripper until Put Lid, so the gripper moves no plate in between: the
/// shuffle blocks' Move Plate steps are dropped, their Comment stays
/// (tests/data/mm4/MK6129760292619971758-lid-gripper.log).
fn ends(lid: Vec<Step>, out: &mut Vec<Step>) {
    let mut lid = lid.into_iter();
    let (Some(off), Some(on)) = (lid.next(), lid.next()) else {
        return;
    };
    out.retain(|s| {
        !s.command_name()
            .is_some_and(|n| n.starts_with("Move Plate("))
    });
    let comment = out.first().and_then(|s| s.command_name());
    let at = usize::from(comment.as_deref() == Some("Comment"));
    out.insert(at, off);
    out.push(on);
}

pub(super) fn assemble(
    steps: Vec<Step>,
    map: &crate::model::method::WorktableResourceMap,
    smtp: bool,
) -> MM4Method {
    let prop = |name: &str, value: &str| SimpleProperty {
        name: name.to_string(),
        value: value.to_string(),
    };
    let mut simple_properties = vec![
        prop("Name", ""),
        prop("UserPermission", "False"),
        // Fleet sub-methods are ordinary methods: 39 of 40 say False.
        prop("SubMethodOnly", "False"),
        prop("Description", ""),
        prop("PlateIndex", "-1"),
        prop("PlateName", ""),
        prop("ScheduleID", ""),
    ];
    if smtp {
        simple_properties.extend(SMTP.iter().map(|(n, v)| prop(n, v)));
    }
    let capacity = SimpleProperty {
        name: "Capacity".to_string(),
        value: steps.len().to_string(),
    };
    MM4Method {
        name: "Root".to_string(),
        method_type: METHOD_TYPE.to_string(),
        properties: MethodProperties {
            simple_properties,
            collections: vec![StepsCollection {
                name: "Steps".to_string(),
                properties: CollectionProperties { capacity },
                items: StepItems { steps },
            }],
        },
        resource_maps: vec![map.clone()],
    }
}
