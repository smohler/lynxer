//! `--with plates=384|96|reservoir-to-384` and `--with quadrants=...`: what
//! the stamp template works, and the labware a workspace must define for it.
//! Nothing here draws unless one of the two flags asks for a 384-well plate
//! or `--with anything` draws one, so other seeds stay as they were.
use crate::mock::dims::With;
use crate::mock::errors::MockError;
use crate::mock::labware::{plate, FORMATS};
use crate::model::mock::{Dimensions, Head, Layout};
use crate::model::stamp::{Ends, Stamp, Written};
use crate::model::user::plate::Plate;
use rand::Rng;

/// Fewest SBS locations a quadrant stamp needs: two plates, four tipboxes,
/// the waste.
const NESTS: usize = 8;

/// Pin the stamp the flags ask for, and room on the deck for it.
pub fn pin(with: &With, dims: &mut Dimensions) -> Result<(), MockError> {
    dims.stamp = stamp(with)?;
    if dims.stamp.is_some() {
        dims.locations = dims.locations.max(NESTS);
    }
    Ok(())
}

/// `--with anything`: half the 96- and 384-channel workspaces stamp onto
/// 384-well plates, written any of the ways. Always draws the same count;
/// `free` is false when a flag pinned the stamp.
pub fn draw(side: &mut impl Rng, dims: &mut Dimensions, free: bool) {
    let stamp = Stamp {
        ends: Ends::ALL[side.gen_range(0..Ends::ALL.len())],
        written: Written::ALL[side.gen_range(0..Written::ALL.len())],
    };
    if side.gen_bool(0.5) && free && dims.head.channels() != 24 {
        dims.stamp = Some(stamp);
        dims.locations = dims.locations.max(NESTS);
    }
}

/// The heads a 384-well stamp moves between, one to a workspace.
const TRIO: [Head; 3] = [Head::Sv384, Head::Sv96, Head::Vvp96];

/// One deck size for all three, with room for a stamp that arrives as four
/// quadrant passes with fresh tips: a bundle lists every nest of its deck.
const ROOMY: usize = 30;

/// `--fleet --with exchange` (`just mm4::shuffle`): the first three
/// workspaces carry one head each (384SV, 96SV, VVP96), a plain deck and
/// nothing but fixed-value stamps onto 384-well plates, so every import
/// among them is a head exchange lynxer can make. Whether `k` is one.
pub fn exchange(k: usize, seed: u64, dims: &mut Dimensions) -> bool {
    let Some(&head) = TRIO.get(k.wrapping_sub(1)) else {
        return false;
    };
    dims.head = head;
    dims.rig.tools = vec![head];
    dims.rig.rods.clear();
    dims.layout = Layout::Left;
    dims.devices.clear();
    dims.references = false;
    dims.varied = false;
    dims.locations = ROOMY;
    dims.stamp = Some(Stamp {
        ends: Ends::Plates384,
        written: Written::ALL[(seed as usize).wrapping_add(k) % Written::ALL.len()],
    });
    true
}

/// `plates=96` is the stamp as it always was (heads.feature pins it);
/// `quadrants=` alone means 384-well plates.
fn stamp(with: &With) -> Result<Option<Stamp>, MockError> {
    let plates = with.value("plates");
    let ends = match plates {
        None | Some("96") => None,
        Some(v) => Some(
            Ends::ALL
                .into_iter()
                .find(|e| e.as_str() == v)
                .ok_or_else(|| MockError::BadWith(format!("plates={v}")))?,
        ),
    };
    let Some(how) = with.value("quadrants") else {
        if with.flag("quadrants") {
            return Err(MockError::BadWith("quadrants".to_string()));
        }
        return Ok(ends.map(|ends| Stamp {
            ends,
            written: Written::Sequence,
        }));
    };
    let written = Written::ALL
        .into_iter()
        .find(|w| w.as_str() == how)
        .ok_or_else(|| MockError::BadWith(format!("quadrants={how}")))?;
    match (ends, plates) {
        // Quadrants need a 384-well plate to step over.
        (None, Some(_)) => Err(MockError::BadWith(format!("quadrants={how},plates=96"))),
        (ends, _) => Ok(Some(Stamp {
            ends: ends.unwrap_or(Ends::Plates384),
            written,
        })),
    }
}

/// The plate definitions the stamp needs, added when the draw left them out:
/// a 384-well plate, and a single-well reservoir for `reservoir-to-384`.
pub fn ensure(rng: &mut impl Rng, dims: &Dimensions, plates: &mut Vec<Plate>) {
    let Some(stamp) = dims.stamp else {
        return;
    };
    let mut tags = vec!["PP384"];
    if stamp.ends == Ends::Reservoir384 {
        tags.push("RES1");
    }
    for tag in tags {
        let format = FORMATS
            .iter()
            .find(|f| f.tag == tag)
            .expect("a format per tag");
        let wells = format.rows * format.cols;
        if plates.iter().any(|p| p.rows * p.cols == wells) {
            continue;
        }
        plates.push(plate(rng, dims, format, format!("MK_{tag}"), "MK"));
    }
}
