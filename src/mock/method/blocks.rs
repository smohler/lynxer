//! Composed workflows: tool on, two to five blocks, tool off. Every block
//! leaves the head as it found it (tool on, no tips), so blocks compose in
//! any order. Op blocks run through the step filler; line blocks are
//! commands the tour ran in MM4, rendered with the method's own plates,
//! free nests, lidded plate and arm (`{gripper}`).
use super::templates::{tip_cycle, Op, Piece};
use super::tour::Line;
use rand::Rng;

pub fn compose(rng: &mut impl Rng, branches: bool) -> Vec<Piece> {
    let mut out = vec![Piece::Op(Op::Comment), Piece::Op(Op::LoadTool)];
    // The first block moves liquid, so every workflow is a transfer at heart.
    out.extend(block(rng, 0..=5, branches));
    for _ in 0..rng.gen_range(1..=4) {
        out.extend(block(rng, 0..=11, branches));
    }
    out.push(Piece::Op(Op::UnloadTool));
    out
}

fn ops(v: Vec<Op>) -> Vec<Piece> {
    v.into_iter().map(Piece::Op).collect()
}

/// `--with branches`, what one arm of an If runs: liquid work as often as not, else a plate
/// move, a timed wait, a head move or only a remark. Each leaves the head as
/// it found it, so whichever arm MM4 takes, the rest of the method still runs.
fn arm(rng: &mut impl Rng) -> Vec<Piece> {
    use Op::*;
    match rng.gen_range(0..8) {
        0..=2 => ops(tip_cycle(rng)),
        3 => ops([vec![LoopBegin], tip_cycle(rng), vec![LoopEnd]].concat()),
        4 => vec![Piece::Lines(SHUFFLE)],
        5 => vec![Piece::Lines(CLOCK)],
        6 => vec![Piece::Op(MoveToPlate), Piece::Lines(TO_LOCATION)],
        _ => vec![Piece::Op(Comment)],
    }
}

pub(super) fn block(
    rng: &mut impl Rng,
    kinds: std::ops::RangeInclusive<u32>,
    branches: bool,
) -> Vec<Piece> {
    use Op::*;
    match (rng.gen_range(kinds), branches) {
        (4, false) => ops([vec![IfVar], tip_cycle(rng), vec![Else, Comment, EndIf]].concat()),
        (9, false) => vec![Piece::Lines(BRANCH)],
        (kind, _) => rich(rng, kind),
    }
}

/// The blocks; an If here does work in every arm (`--with branches`).
fn rich(rng: &mut impl Rng, kind: u32) -> Vec<Piece> {
    use Op::*;
    match kind {
        0..=2 => ops(tip_cycle(rng)),
        3 => ops([vec![LoopBegin], tip_cycle(rng), vec![LoopEnd]].concat()),
        4 => [
            ops([vec![IfVar], tip_cycle(rng), vec![Else]].concat()),
            arm(rng),
            ops(vec![EndIf]),
        ]
        .concat(),
        5 => [
            vec![Piece::Lines(SECTION)],
            ops(tip_cycle(rng)),
            vec![Piece::Lines(END_SECTION)],
        ]
        .concat(),
        6 => vec![Piece::Lines(SHUFFLE)],
        7 => vec![Piece::Lines(LID)],
        8 => vec![Piece::Lines(FOREACH)],
        9 => [
            vec![Piece::Lines(MODE)],
            arm(rng),
            vec![Piece::Lines(ELSE_IF)],
            arm(rng),
            vec![Piece::Lines(ELSE)],
            arm(rng),
            vec![Piece::Lines(END_IF)],
        ]
        .concat(),
        10 => vec![Piece::Lines(CLOCK)],
        _ => vec![Piece::Op(MoveToPlate), Piece::Lines(TO_LOCATION)],
    }
}

const SECTION: &[Line] = &[(
    "Section",
    &[("Data", "Transfer"), ("CollapsedState", "False")],
)];
const END_SECTION: &[Line] = &[("End Section", &[("Data", "Transfer")])];

/// A plate out to a free nest and back with the arm's gripper.
const SHUFFLE: &[Line] = &[
    ("Comment", &[("Comment", "Move a plate out and back")]),
    (
        "Move Plate({gripper})",
        &[
            ("_source", "{plate_loc}"),
            ("_sourceByLocation", "True"),
            ("_destination", "{free1}"),
            ("_destinationByLocation", "True"),
        ],
    ),
    (
        "Move Plate({gripper})",
        &[
            ("_source", "{free1}"),
            ("_sourceByLocation", "True"),
            ("_destination", "{plate_loc}"),
            ("_destinationByLocation", "True"),
        ],
    ),
];

/// A lidded plate's lid off to a free nest and back on. A workflow drawing
/// this block puts the two steps at its ends (`build::ends`).
pub(super) const LID: &[Line] = &[
    (
        "Get Lid({gripper})",
        &[("_source", "{lid}"), ("_destination", "{free2}")],
    ),
    (
        "Put Lid({gripper})",
        &[("_source", "{free2}"), ("_destination", "{lid}")],
    ),
];

const FOREACH: &[Line] = &[
    (
        "String Builder",
        &[
            ("Expression", "A01,B01,C01"),
            ("AssignToVariable", "Flow.wells"),
        ],
    ),
    (
        "Begin ForEach",
        &[
            ("_listVariable", "Flow.wells"),
            ("_elementVariable", "Flow.well"),
            ("_indexVariable", "Flow.index"),
        ],
    ),
    (
        "Write To Output",
        &[("OutputVariable", ""), ("Output", "Well done")],
    ),
    ("ForEach Loop", &[]),
];

/// The same with a remark in every arm.
const BRANCH: &[Line] = &[
    MODE[0],
    MODE[1],
    ("Comment", &[("Comment", "Mode 1")]),
    ELSE_IF[0],
    ("Comment", &[("Comment", "Mode 2")]),
    ("Else", &[]),
    ("Comment", &[("Comment", "Any other mode")]),
    ("End If", &[]),
];

/// If / Else If / Else on a mode the method sets itself: the Else If arm runs.
const MODE: &[Line] = &[
    (
        "Expression",
        &[("Expression", "2"), ("AssignToVariable", "Flow.mode")],
    ),
    (
        "If",
        &[
            ("VariableName", "Flow.mode"),
            ("VariableValue", "1"),
            ("Operator", "Matches"),
            ("UseValueVariable", "False"),
            ("ValueVariable", ""),
        ],
    ),
];
const ELSE_IF: &[Line] = &[(
    "Else If",
    &[
        ("VariableName", "Flow.mode"),
        ("VariableValue", "2"),
        ("Operator", "Matches"),
        ("UseValueVariable", "False"),
        ("ValueVariable", ""),
    ],
)];
const ELSE: &[Line] = &[("Else", &[])];
const END_IF: &[Line] = &[("End If", &[])];

const CLOCK: &[Line] = &[
    (
        "TimeStamp",
        &[("VariableName", "Flow.start"), ("UseCustomFormat", "False")],
    ),
    ("Wait", &[("Duration", "1"), ("DurationVariable", "")]),
    (
        "Time past",
        &[
            ("_resultVariable", "Flow.elapsed"),
            ("_timestampVariable", "Flow.start"),
        ],
    ),
    (
        "Write To Output",
        &[("OutputVariable", ""), ("Output", "Block timed")],
    ),
];

/// Move To Location for the head; skipped where the catalog has none (384SV).
const TO_LOCATION: &[Line] = &[("Move To Location({head})", &[("plate", "{free1}")])];
