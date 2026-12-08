//! The check on small programs: one head, one plate, one tipbox.
use crate::model::deck::{Deck, Head, Kind as Shape, Labware, TipKind};
use crate::model::finding::Kind;
use crate::model::op::{Liquid, Offset, Op};
use crate::model::program::{At, Node, Program};
use crate::{check, from_json, to_json};

pub(super) fn deck() -> Deck {
    let plate = |name: &str, rows, cols, well| Labware {
        name: name.into(),
        rows,
        cols,
        well_volume: Some(well),
        ..Labware::default()
    };
    let tipbox = Labware {
        name: "tips".into(),
        kind: Shape::Tipbox,
        rows: 8,
        cols: 12,
        tip: Some("T200".into()),
        ..Labware::default()
    };
    Deck {
        labware: vec![
            plate("src", 8, 12, 300.0),
            plate("dst", 8, 12, 300.0),
            tipbox,
        ],
        tips: vec![TipKind {
            name: "T200".into(),
            capacity: 200.0,
        }],
        heads: vec![Head {
            name: "96".into(),
            rows: 8,
            cols: 12,
            independent: false,
            max_volume: None,
        }],
    }
}

pub(super) fn liquid(labware: &str, volume: f64) -> Liquid {
    Liquid {
        head: "96".into(),
        labware: Some(labware.into()),
        offset: Offset::default(),
        volume: Some(vec![volume]),
    }
}

pub(super) fn load() -> Op {
    Op::LoadTips {
        head: "96".into(),
        tipbox: Some("tips".into()),
        offset: Offset::default(),
    }
}

fn eject() -> Op {
    Op::EjectTips { head: "96".into() }
}

pub(super) fn program(ops: Vec<Op>) -> Program {
    let node = |(step, op)| Node {
        op,
        at: At {
            method: "m".into(),
            step,
        },
        sure: true,
        calls: Vec::new(),
        loops: Vec::new(),
    };
    let ops = ops.into_iter().enumerate().map(node).collect();
    Program {
        version: crate::VERSION,
        deck: deck(),
        ops,
        ..Program::default()
    }
}

pub(super) fn kinds(program: &Program) -> Vec<Kind> {
    check(program).into_iter().map(|f| f.kind).collect()
}

fn stamp() -> Vec<Op> {
    vec![
        load(),
        Op::Aspirate(liquid("src", 50.0)),
        Op::Dispense(liquid("dst", 50.0)),
        eject(),
    ]
}

#[test]
fn a_stamp_is_clean() {
    assert_eq!(kinds(&program(stamp())), vec![]);
}

#[test]
fn liquid_without_tips() {
    let ops = vec![load(), eject(), Op::Aspirate(liquid("src", 50.0))];
    assert_eq!(kinds(&program(ops)), vec![Kind::NoTips]);
}

#[test]
fn tips_loaded_twice_and_ejected_twice() {
    let ops = vec![load(), load(), eject(), eject()];
    assert_eq!(
        kinds(&program(ops)),
        vec![Kind::TipsLoaded, Kind::NoTipsToEject]
    );
}

#[test]
fn more_than_the_tip_holds() {
    let ops = vec![
        load(),
        Op::Aspirate(liquid("src", 150.0)),
        Op::Aspirate(liquid("src", 100.0)),
    ];
    assert_eq!(kinds(&program(ops)), vec![Kind::TipOverfill]);
}

#[test]
fn a_dispense_gives_at_most_what_the_tips_hold() {
    // 400 asked twice, 150 held each time: the 300 uL well fills, no more.
    let (take, give) = (
        Op::Aspirate(liquid("src", 150.0)),
        Op::Dispense(liquid("dst", 400.0)),
    );
    let ops = vec![load(), take.clone(), give.clone(), take, give];
    assert_eq!(kinds(&program(ops)), vec![]);
}

#[test]
fn a_head_holds_unknown_tips_until_told() {
    let ops = vec![Op::Aspirate(liquid("src", 50.0)), eject(), eject()];
    assert_eq!(kinds(&program(ops)), vec![Kind::NoTipsToEject]);
}

#[test]
fn set_tip_type_none_clears_the_head() {
    let forget = Op::ForgetTips { head: "96".into() };
    let ops = vec![load(), forget, load(), Op::Aspirate(liquid("src", 50.0))];
    assert_eq!(kinds(&program(ops)), vec![]);
}

fn at(row: i64, col: i64) -> Offset {
    Offset {
        row: Some(row),
        col: Some(col),
    }
}

fn load_at(offset: Offset) -> Op {
    Op::LoadTips {
        head: "96".into(),
        tipbox: Some("tips".into()),
        offset,
    }
}

#[test]
fn partial_loads_tip_only_the_channels_over_the_tipbox() {
    // A07..A12 over the tipbox's last row, then A01 over H12.
    let ops = vec![
        load_at(at(7, -6)),
        load_at(at(7, 11)),
        Op::Aspirate(liquid("src", 50.0)),
    ];
    assert_eq!(kinds(&program(ops)), vec![]);
    let ops = vec![load_at(at(7, 11)), load_at(at(7, 11))];
    assert_eq!(kinds(&program(ops)), vec![Kind::TipsLoaded]);
}

#[test]
fn a_well_filled_past_its_volume() {
    let pass = [
        Op::Aspirate(liquid("src", 150.0)),
        Op::Dispense(liquid("dst", 150.0)),
    ];
    let ops = [vec![load()], pass.to_vec(), pass.to_vec(), pass.to_vec()].concat();
    assert_eq!(kinds(&program(ops)), vec![Kind::WellOverflow]);
}

#[test]
fn pipetting_under_a_lid() {
    let mut ops = stamp();
    ops.insert(
        0,
        Op::LidOn {
            labware: Some("dst".into()),
        },
    );
    assert_eq!(kinds(&program(ops)), vec![Kind::Lidded]);
}

#[test]
fn an_op_that_may_not_run_raises_nothing_after() {
    let mut p = program(vec![load(), eject(), Op::Aspirate(liquid("src", 50.0))]);
    p.ops[1].sure = false;
    assert_eq!(kinds(&p), vec![]);
}

#[test]
fn an_opaque_step_forgets_the_tips() {
    let script = Op::Opaque {
        what: "Run Script".into(),
    };
    let ops = vec![script, Op::Aspirate(liquid("src", 50.0)), eject(), eject()];
    assert_eq!(kinds(&program(ops)), vec![Kind::NoTipsToEject]);
}

#[test]
fn json_round_trips() {
    let mut p = program(stamp());
    p.ops[2].sure = false;
    assert_eq!(from_json(&to_json(&p)).unwrap(), p);
}
