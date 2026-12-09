//! The pipettor's range on small programs: a 96 head of 150 uL (151.5 uL as
//! MM4 allows it) in 200 uL tips.
use super::stroke::range;
use super::tests::{kinds, liquid, load, program};
use crate::model::finding::Kind;
use crate::model::op::Op;
use crate::model::program::Program;

fn on_150(ops: Vec<Op>) -> Program {
    let mut p = program(ops);
    p.deck.heads[0].max_volume = Some(150.0);
    p
}

#[test]
fn mm4_allows_one_percent_past_max_volume() {
    let mut head = program(vec![]).deck.heads[0].clone();
    head.max_volume = Some(4230.0);
    assert_eq!(range(&head), Some(4272.3));
    head.max_volume = None;
    assert_eq!(range(&head), None);
}

#[test]
fn an_aspirate_past_the_range_fits_the_tip_but_not_the_head() {
    let ops = vec![load(), Op::Aspirate(liquid("src", 180.0))];
    assert_eq!(kinds(&on_150(ops)), vec![Kind::Stroke]);
}

#[test]
fn the_range_counts_what_the_tips_already_hold() {
    let ops = vec![
        load(),
        Op::Aspirate(liquid("src", 100.0)),
        Op::Aspirate(liquid("src", 51.0)),
        Op::Aspirate(liquid("src", 1.0)),
    ];
    let found = super::super::check(&on_150(ops));
    let at: Vec<(Kind, usize)> = found.iter().map(|f| (f.kind, f.at.step)).collect();
    assert_eq!(at, vec![(Kind::Stroke, 3)]);
}

#[test]
fn a_mix_takes_its_volume_over_what_is_held() {
    let ops = vec![
        load(),
        Op::Aspirate(liquid("src", 100.0)),
        Op::Mix(liquid("src", 60.0)),
    ];
    assert_eq!(kinds(&on_150(ops)), vec![Kind::Stroke]);
}

#[test]
fn with_tips_unknown_the_step_alone_is_measured() {
    // No Load Tips: a caller may have loaded them, holding what it pleased.
    let ops = vec![Op::Aspirate(liquid("src", 160.0))];
    assert_eq!(kinds(&on_150(ops)), vec![Kind::Stroke]);
    let ops = vec![Op::Aspirate(liquid("src", 150.0))];
    assert_eq!(kinds(&on_150(ops)), vec![]);
}

#[test]
fn a_head_of_unknown_range_is_never_a_finding() {
    let ops = vec![load(), Op::Aspirate(liquid("src", 190.0))];
    assert_eq!(kinds(&program(ops)), vec![]);
}
