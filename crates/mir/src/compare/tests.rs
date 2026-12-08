//! The comparison on small programs: a stamp from a tipbox into a plate.
use crate::compare;
use crate::model::deck::{Deck, Head, Kind as Shape, Labware};
use crate::model::difference::Change;
use crate::model::op::{Liquid, Offset, Op};
use crate::model::program::{At, Gap, Node, Program};

fn head(name: &str, independent: bool) -> Head {
    Head {
        name: name.into(),
        rows: 8,
        cols: 12,
        independent,
        max_volume: None,
    }
}

fn program(nest: &str, head: Head, ops: Vec<Op>) -> Program {
    let shape = |name: &str, kind| Labware {
        name: format!("{name}@{nest}"),
        kind,
        rows: 8,
        cols: 12,
        ..Labware::default()
    };
    let deck = Deck {
        labware: vec![shape("P1", Shape::Plate), shape("T", Shape::Tipbox)],
        heads: vec![head],
        ..Deck::default()
    };
    let ops = ops.into_iter().enumerate().map(|(step, op)| Node {
        op,
        at: At {
            method: "m".into(),
            step,
        },
        sure: true,
        calls: Vec::new(),
        loops: Vec::new(),
    });
    Program {
        deck,
        ops: ops.collect(),
        ..Program::default()
    }
}

fn stamp(nest: &str, head: &str, volume: Option<Vec<f64>>) -> Vec<Op> {
    let liquid = Liquid {
        head: head.into(),
        labware: Some(format!("P1@{nest}")),
        offset: Offset::default(),
        volume,
    };
    vec![
        Op::LoadTips {
            head: head.into(),
            tipbox: Some(format!("T@{nest}")),
            offset: Offset::default(),
        },
        Op::Aspirate(liquid.clone()),
        Op::Dispense(liquid),
        Op::EjectTips { head: head.into() },
    ]
}

fn sv(nest: &str, volume: f64) -> Program {
    program(
        nest,
        head("96SV", false),
        stamp(nest, "96SV", Some(vec![volume])),
    )
}

fn kinds(a: &Program, b: &Program) -> Vec<Change> {
    compare(a, b).into_iter().map(|d| d.kind).collect()
}

#[test]
fn a_program_is_like_itself() {
    assert_eq!(kinds(&sv("N1", 10.0), &sv("N1", 10.0)), vec![]);
}

#[test]
fn a_nest_move_is_no_difference() {
    assert_eq!(kinds(&sv("N1", 10.0), &sv("N9", 10.0)), vec![]);
}

#[test]
fn another_head_over_the_same_wells_is_no_difference() {
    let vvp = program(
        "N1",
        head("VVP96", true),
        stamp("N1", "VVP96", Some(vec![10.0; 96])),
    );
    assert_eq!(kinds(&vvp, &sv("N1", 10.0)), vec![]);
}

#[test]
fn another_volume_is_reported_at_its_well() {
    let found = compare(&sv("N1", 10.0), &sv("N1", 20.0));
    let kinds: Vec<Change> = found.iter().map(|d| d.kind).collect();
    assert_eq!(kinds, vec![Change::VolumeDiffers; 2]);
    assert_eq!(
        found[1].message,
        "Dispense on P1 moves 20 uL at A1, the export 10 uL"
    );
    assert_eq!(found[1].destination.as_ref().map(|a| a.step), Some(2));
}

#[test]
fn a_volume_only_the_run_knows_is_no_difference() {
    let unknown = program("N1", head("96SV", false), stamp("N1", "96SV", None));
    assert_eq!(kinds(&sv("N1", 10.0), &unknown), vec![]);
}

#[test]
fn an_offset_reaches_other_wells() {
    let mut moved = sv("N1", 10.0);
    if let Op::Dispense(l) = &mut moved.ops[2].op {
        l.offset.row = Some(1);
    }
    assert_eq!(kinds(&sv("N1", 10.0), &moved), vec![Change::WellsDiffer]);
}

#[test]
fn lost_and_added_ops_are_reported() {
    let mut fewer = sv("N1", 10.0);
    fewer.ops.remove(1);
    assert_eq!(kinds(&sv("N1", 10.0), &fewer), vec![Change::OpMissing]);
    assert_eq!(kinds(&fewer, &sv("N1", 10.0)), vec![Change::OpAdded]);
}

#[test]
fn only_a_gap_the_export_had_not_is_new() {
    let gap = |step| Gap {
        at: At {
            method: "m".into(),
            step,
        },
        what: "Run Script".into(),
        why: "runs a script".into(),
    };
    let (mut was, mut now) = (sv("N1", 10.0), sv("N1", 10.0));
    was.gaps = vec![gap(4)];
    now.gaps = vec![gap(7), gap(9)];
    assert_eq!(kinds(&was, &now), vec![Change::NewGap]);
}

#[test]
fn labware_off_the_deck_is_any_labware() {
    let off = |nest: &str| {
        let mut p = sv("N1", 10.0);
        if let Op::Mix(l) | Op::Dispense(l) = &mut p.ops[2].op {
            l.labware = Some(nest.into());
        }
        p
    };
    assert_eq!(kinds(&off("alpha_22"), &off("bravo_22")), vec![]);
}

#[test]
fn a_volume_past_the_destination_heads_range_is_reported() {
    // VVP96 of 1250 uL to 96SV of 1000 uL: 1100 uL a channel fit only the first.
    let ranged = |p: &mut Program, max| p.deck.heads[0].max_volume = Some(max);
    let mut vvp = program(
        "N1",
        head("VVP96", true),
        stamp("N1", "VVP96", Some(vec![1100.0])),
    );
    let (mut small, mut big) = (sv("N1", 1100.0), sv("N1", 1100.0));
    ranged(&mut vvp, 1250.0);
    ranged(&mut small, 1000.0);
    ranged(&mut big, 1250.0);
    let found = compare(&vvp, &small);
    assert_eq!(
        found.iter().map(|d| d.kind).collect::<Vec<_>>(),
        vec![Change::Stroke]
    );
    assert_eq!(
        found[0].message,
        "Aspirate on P1 takes 1100 uL a channel; this head holds 1010 uL"
    );
    assert_eq!(kinds(&vvp, &big), vec![]);
    assert_eq!(
        kinds(&sv("N1", 1100.0), &small),
        vec![],
        "the export's range unknown"
    );
}

#[test]
fn a_transfer_run_in_passes_is_the_transfer() {
    // 1500 uL a channel as two passes of 750 between the same wells.
    let mut passes = sv("N1", 750.0);
    let pair: Vec<Node> = passes.ops[1..3].to_vec();
    passes.ops.splice(3..3, pair);
    assert_eq!(kinds(&sv("N1", 1500.0), &passes), vec![]);
    assert_eq!(
        kinds(&sv("N1", 1000.0), &passes),
        vec![Change::VolumeDiffers; 2]
    );
}
