//! `--with wild`: methods the templates never write, kept only when the MIR
//! check finds nothing (tests/features/tool/mock.feature, Wild methods).
//! A wild method recombines the mock's pieces with none of the templates'
//! rules: tip cycles of any liquid steps in any order, tips held across a
//! loop, loose Load/Eject Tips and liquid steps, the workflow blocks, lid
//! steps anywhere, volumes over the whole range. The check is the filter.
use super::blocks::{block, LID};
use super::context::Context;
use super::sieve::Sieve;
use super::templates::{Op, Piece};
use crate::model::mock::{GeneratedMethod, Instrument};
use rand::Rng;

/// Candidates drawn per method before falling back to a mock method. Each
/// is drawn from the instrument's one stream, so a seed reproduces which
/// candidate survives.
pub(super) const TRIES: usize = 64;

/// The first of up to [`TRIES`] candidates the check passes, or `None`.
pub(super) fn generate(
    rng: &mut impl Rng,
    inst: &Instrument,
    index: usize,
) -> Option<GeneratedMethod> {
    let sieve = Sieve::new(inst)?;
    let name = format!("Wild {} {index:02}", inst.dims.head.as_str());
    let (ctx, refs) = (Context::new(inst), super::build::refs(inst, &name));
    let named = || (name.clone(), refs.clone());
    (0..TRIES)
        .map(|_| super::build::made(&mut *rng, inst, named(), &ctx, None))
        .find(|candidate| sieve.passes(candidate))
}

/// Comment, tool on, two to seven drawn pieces, tool off. `lid`: the method
/// has a lidded plate, so lid steps may be drawn; one taken off is put back
/// before the tool comes off.
pub(super) fn pieces(rng: &mut impl Rng, branches: bool, lid: bool) -> Vec<Piece> {
    use Op::*;
    let mut out = ops(vec![Comment, LoadTool]);
    let mut off = false;
    for _ in 0..rng.gen_range(2..=7) {
        match rng.gen_range(0..10) {
            0..=2 => out.extend(ops(cycle(rng))),
            3 => out.extend(ops([vec![LoopBegin], cycle(rng), vec![LoopEnd]].concat())),
            // Tips held over every turn of a loop.
            4 => out.extend(ops([
                vec![LoadTips, LoopBegin],
                liquid(rng),
                vec![LoopEnd, EjectTips],
            ]
            .concat())),
            5 => out.extend(
                block(rng, 0..=11, branches)
                    .into_iter()
                    .filter(|p| !is_lid(p)),
            ),
            6 if lid => {
                off = !off;
                out.push(lid_step(off));
            }
            _ => out.push(Piece::Op(loose(rng))),
        }
    }
    if off {
        out.push(lid_step(false));
    }
    out.push(Piece::Op(UnloadTool));
    out
}

fn ops(v: Vec<Op>) -> Vec<Piece> {
    v.into_iter().map(Piece::Op).collect()
}

/// Load tips, one to six liquid steps, eject.
fn cycle(rng: &mut impl Rng) -> Vec<Op> {
    [vec![Op::LoadTips], liquid(rng), vec![Op::EjectTips]].concat()
}

/// One to six Aspirate, Dispense or Mix steps at any of four plates, in any order.
fn liquid(rng: &mut impl Rng) -> Vec<Op> {
    (0..rng.gen_range(1..=6)).map(|_| step(rng)).collect()
}

fn step(rng: &mut impl Rng) -> Op {
    let plate = rng.gen_range(0..4);
    match rng.gen_range(0..3) {
        0 => Op::Asp(plate),
        1 => Op::Disp(plate),
        _ => Op::MixAt(plate),
    }
}

/// A step on its own: a Load or Eject Tips, or a liquid step.
fn loose(rng: &mut impl Rng) -> Op {
    match rng.gen_range(0..4) {
        0 => Op::LoadTips,
        1 => Op::EjectTips,
        _ => step(rng),
    }
}

/// Get Lid (`off`) or Put Lid, on its own.
fn lid_step(off: bool) -> Piece {
    Piece::Lines(if off { &LID[..1] } else { &LID[1..] })
}

fn is_lid(piece: &Piece) -> bool {
    matches!(piece, Piece::Lines(lines) if *lines == LID)
}
