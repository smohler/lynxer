use crate::held;
use crate::model::op::{Liquid, Offset, Op};
use crate::model::program::{At, Node, Program};
use std::collections::BTreeSet;

fn at(step: usize) -> At {
    At {
        method: "m".into(),
        step,
    }
}

/// An op at `step`, inside the loops opened at `loops`.
fn node(step: usize, op: Op, loops: &[usize]) -> Node {
    Node {
        op,
        at: at(step),
        sure: true,
        calls: Vec::new(),
        loops: loops.iter().map(|s| at(*s)).collect(),
    }
}

fn liquid(volume: Option<Vec<f64>>) -> Liquid {
    Liquid {
        head: "96".into(),
        labware: Some("p".into()),
        offset: Offset::default(),
        volume,
    }
}

fn load() -> Op {
    Op::LoadTips {
        head: "96".into(),
        tipbox: Some("tips".into()),
        offset: Offset::default(),
    }
}

fn aspirate(v: f64) -> Op {
    Op::Aspirate(liquid(Some(vec![v])))
}

fn dispense(v: Option<f64>) -> Op {
    Op::Dispense(liquid(Some(v.into_iter().collect())))
}

/// What the tips hold before `step` in the program of `ops`.
fn before(ops: Vec<Node>, step: usize, reached: &[usize]) -> Option<f64> {
    let program = Program {
        ops,
        ..Program::default()
    };
    let reached: BTreeSet<At> = reached.iter().map(|s| at(*s)).collect();
    held(&program, "96", &reached)[&at(step)]
}

#[test]
fn a_dispense_holds_what_was_aspirated_since_the_load() {
    let ops = vec![
        node(0, load(), &[]),
        node(1, aspirate(10.0), &[]),
        node(2, aspirate(5.0), &[]),
        node(3, dispense(Some(4.0)), &[]),
        node(4, dispense(None), &[]),
    ];
    assert_eq!(before(ops.clone(), 3, &[]), Some(15.0));
    assert_eq!(before(ops, 4, &[]), Some(11.0));
}

/// Three turns unrolled, each taking up more: no one amount, in the loop
/// or after it.
#[test]
fn liquid_taken_up_in_a_loop_is_no_one_amount() {
    let mut ops = vec![node(0, load(), &[])];
    ops.extend((0..3).map(|_| node(2, aspirate(10.0), &[1])));
    ops.push(node(4, dispense(None), &[]));
    assert_eq!(before(ops.clone(), 2, &[]), None);
    assert_eq!(before(ops, 4, &[]), None);
}

/// A turn that dispenses what it took up leaves the tips as it found them,
/// as does one that loads its own tips; a loop shown once may run again.
#[test]
fn a_turn_that_leaves_the_tips_as_it_found_them_holds_one_amount() {
    let turn = |ops: &mut Vec<Node>| {
        ops.push(node(2, aspirate(10.0), &[1]));
        ops.push(node(3, dispense(None), &[1]));
    };
    let mut ops = vec![node(0, load(), &[])];
    (0..3).for_each(|_| turn(&mut ops));
    assert_eq!(before(ops, 3, &[]), Some(10.0));
    let ops = vec![node(2, load(), &[1]), node(3, aspirate(10.0), &[1])];
    let mut ops = ops;
    ops.push(node(5, dispense(None), &[]));
    assert_eq!(before(ops, 5, &[]), Some(10.0));
    let ops = vec![
        node(0, load(), &[]),
        node(2, aspirate(10.0), &[1]),
        node(4, dispense(None), &[]),
    ];
    assert_eq!(before(ops, 4, &[]), None);
}

/// An Aspirate that may not run leaves the tips holding one of two amounts.
#[test]
fn liquid_taken_up_where_it_may_not_run_is_no_one_amount() {
    let mut maybe = node(1, aspirate(10.0), &[]);
    maybe.sure = false;
    let ops = vec![node(0, load(), &[]), maybe, node(2, dispense(None), &[])];
    assert_eq!(before(ops, 2, &[]), None);
}

#[test]
fn a_step_a_jump_reaches_holds_no_known_amount_until_the_next_load() {
    let ops = vec![
        node(0, load(), &[]),
        node(1, aspirate(10.0), &[]),
        node(4, dispense(None), &[]),
        node(5, load(), &[]),
        node(6, aspirate(10.0), &[]),
        node(7, dispense(None), &[]),
    ];
    assert_eq!(before(ops.clone(), 4, &[3]), None);
    assert_eq!(before(ops, 7, &[3]), Some(10.0));
}
