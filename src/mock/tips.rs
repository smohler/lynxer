//! Tip types, their tipboxes, and the read-only vendor definitions.
use crate::mock::labware::{plate, round1, uuid, Format};
use crate::model::mock::{Dimensions, Head, Sysdefs, SystemDefs};
use crate::model::user::tips::{Tip, TipCollection, TipboxCollection};
use rand::seq::SliceRandom;
use rand::Rng;

/// Tip types for the head, named `<prefix>-<channels>-<volume><F|NF>`;
/// `prefix` is `MK` for user definitions or the vendor stem for system ones.
pub fn tips(
    rng: &mut impl Rng,
    head: Head,
    count: usize,
    prefix: &str,
    read_only: bool,
) -> TipCollection {
    let volumes: &[u32] = match head {
        Head::Vvp96 | Head::Sv96 => &[35, 200, 300, 1250],
        Head::Sv24 => &[1000, 5000],
        Head::Sv384 => &[30, 100],
    };
    let mut chosen = volumes.to_vec();
    chosen.shuffle(rng);
    chosen.truncate(count);
    chosen.sort();
    let tips = chosen
        .into_iter()
        .map(|volume| {
            let filtered = if rng.gen_bool(0.6) { "F" } else { "NF" };
            let depth = round1(rng.gen_range(4.0..10.0));
            Tip {
                id: uuid(rng),
                name: format!("{prefix}-{}-{volume}{filtered}", head.channels()),
                read_only,
                display: false,
                volume: volume as f64,
                length: round1(rng.gen_range(40.0..95.0)),
                orifice_diameter: round1(rng.gen_range(0.5..1.5)),
                // Depth per mandrel of the head these tips fit (`MLV;21.00` in the fleet).
                loading_depths: Some(match head.channels() {
                    384 => format!("384;{depth}"),
                    24 => format!("MLV;{depth}"),
                    _ => format!("L;{depth},LV;{depth}"),
                }),
                hp_correction_data_table: Some(String::new()),
                part_number: Some(String::new()),
                equation_a: None,
                equation_b: None,
                equation_minimum: None,
                equation_maximum: None,
            }
        })
        .collect();
    TipCollection {
        version: Some("1.00".to_string()),
        tips: Some(tips),
    }
}

/// One tipbox per tip type, sharing its name and pointing at it by id.
pub fn tipboxes(
    rng: &mut impl Rng,
    dims: &Dimensions,
    tips: &TipCollection,
    read_only: bool,
) -> TipboxCollection {
    let (rows, cols, spacing) = match dims.head {
        Head::Vvp96 | Head::Sv96 => (8, 12, 9.0),
        Head::Sv24 => (4, 6, 18.0),
        Head::Sv384 => (16, 24, 4.5),
    };
    let format = Format {
        tag: "TIPBOX",
        rows,
        cols,
        spacing,
        height: (60.0, 75.0),
        circular: true,
    };
    let boxes = tips
        .tips
        .iter()
        .flatten()
        .map(|tip| {
            let mut tipbox = plate(rng, dims, &format, tip.name.clone(), "DynamicDevices");
            tipbox.category = "Tipbox".to_string();
            tipbox.tip_type = Some(tip.name.clone());
            tipbox.tip_type_id = Some(tip.id.clone());
            tipbox.read_only = read_only;
            tipbox.taper_code = "FlatBottom".to_string();
            tipbox
        })
        .collect();
    TipboxCollection {
        version: Some("0.00".to_string()),
        tipboxes: Some(boxes),
    }
}

/// Vendor definitions per `Sysdefs`; `DdxOld` adds an `_old` decoy copy.
pub fn system(rng: &mut impl Rng, dims: &Dimensions) -> Vec<SystemDefs> {
    let stems: &[&str] = match dims.sysdefs {
        Sysdefs::Ddx | Sysdefs::DdxOld => &["DDX"],
        Sysdefs::DdiDdx => &["DDX", "DDI"],
    };
    let mut out: Vec<SystemDefs> = stems
        .iter()
        .map(|stem| {
            let tips = tips(rng, dims.head, 3, stem, true);
            let tipboxes = tipboxes(rng, dims, &tips, true);
            SystemDefs {
                stem: stem.to_string(),
                decoy: false,
                tips,
                tipboxes,
            }
        })
        .collect();
    if dims.sysdefs == Sysdefs::DdxOld {
        let mut decoy = out[0].clone();
        decoy.decoy = true;
        for tip in decoy.tips.tips.iter_mut().flatten() {
            tip.volume -= 5.0;
        }
        out.push(decoy);
    }
    out
}

/// One system set a whole fleet shares: tips and tipboxes for every channel
/// count (96, 24, 384) under each stem, so every workspace in one MM4
/// install finds the system definitions its methods use.
pub fn fleet_system(rng: &mut impl Rng, dims: &Dimensions) -> Vec<SystemDefs> {
    let mut out: Vec<SystemDefs> = Vec::new();
    for head in [Head::Sv96, Head::Sv24, Head::Sv384] {
        let one = Dimensions {
            head,
            ..dims.clone()
        };
        for defs in system(rng, &one) {
            match out
                .iter_mut()
                .find(|d| d.stem == defs.stem && d.decoy == defs.decoy)
            {
                Some(have) => {
                    let tips = defs.tips.tips.into_iter().flatten();
                    have.tips.tips.get_or_insert_with(Vec::new).extend(tips);
                    let boxes = defs.tipboxes.tipboxes.into_iter().flatten();
                    have.tipboxes
                        .tipboxes
                        .get_or_insert_with(Vec::new)
                        .extend(boxes);
                }
                None => out.push(defs),
            }
        }
    }
    out
}
