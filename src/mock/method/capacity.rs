//! Room in the wells a runnable method fills. A runnable method moves one
//! volume throughout; it is kept small enough that the most dispenses its
//! tree can make into one well fit the smallest well it can dispense into
//! (tests/features/import/mir.feature: the check finds no overflow).
use super::context::Binding;
use super::templates::{Op, Piece};
use crate::export::walk::lower::well_volume;
use crate::model::mock::Instrument;

/// Turns a mock loop can run (Loop Until 2..=8 from 0).
const TURNS: u32 = 9;

/// Methods of one tree that may dispense into the same instance name: a
/// method and the Run Sub chain below it (`calls::DEPTH` deep), which runs
/// at the start or end of a method, never inside a loop.
const TREE: u32 = 4;

/// The most a runnable method's one volume may be, in uL.
pub(super) fn top(inst: &Instrument, binding: &Binding, pieces: &[Piece], most: u32) -> u32 {
    let defs = inst.plates.plates.iter().flatten();
    let elements = binding.map.stacks.iter().flat_map(|s| &s.elements);
    let plates = elements.filter(|e| e.category == "Plate");
    let room = plates
        .filter_map(|e| defs.clone().find(|d| d.id == e.labware_id))
        .filter_map(well_volume)
        .fold(f64::MAX, f64::min);
    let shared = room / f64::from(dispenses(pieces).max(1) * TREE);
    (shared.floor() as u32).min(most).max(2)
}

/// The most dispenses a run of `pieces` makes, a loop counted at its
/// longest and both arms of an If counted.
fn dispenses(pieces: &[Piece]) -> u32 {
    let (mut depth, mut count) = (0u32, 0u32);
    for piece in pieces {
        match piece {
            Piece::Op(Op::LoopBegin) => depth += 1,
            Piece::Op(Op::LoopEnd) => depth = depth.saturating_sub(1),
            Piece::Op(Op::Dispense | Op::Disp(_)) => {
                count = count.saturating_add(TURNS.saturating_pow(depth));
            }
            _ => {}
        }
    }
    count
}

/// `v`, drawn from `2..=top`, moved into `2..=room` in proportion.
pub(super) fn scale(v: u32, top: u32, room: Option<u32>) -> u32 {
    match room {
        Some(room) if room < top && top > 2 => {
            let span = u64::from(v - 2) * u64::from(room - 2) / u64::from(top - 2);
            2 + span as u32
        }
        _ => v,
    }
}
