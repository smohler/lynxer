//! Labware, tip types and tipboxes synthesised from format rules: SBS
//! footprint, rows × cols with matching well spacing, A01 offsets derived
//! from the spacing, everything else drawn from plausible ranges.
use crate::model::mock::{Dimensions, Generation};
use crate::model::user::plate::{Plate, Plates};
use rand::seq::SliceRandom;
use rand::Rng;
use std::collections::BTreeSet;
use uuid::Uuid;

pub struct Format {
    pub tag: &'static str,
    pub rows: u32,
    pub cols: u32,
    pub spacing: f64,
    pub height: (f64, f64),
    pub circular: bool,
}

pub(super) const FORMATS: &[Format] = &[
    Format {
        tag: "PCR96",
        rows: 8,
        cols: 12,
        spacing: 9.0,
        height: (15.0, 22.0),
        circular: true,
    },
    Format {
        tag: "FB96",
        rows: 8,
        cols: 12,
        spacing: 9.0,
        height: (14.0, 15.5),
        circular: true,
    },
    Format {
        tag: "DW96",
        rows: 8,
        cols: 12,
        spacing: 9.0,
        height: (40.0, 44.5),
        circular: false,
    },
    Format {
        tag: "DW24",
        rows: 4,
        cols: 6,
        spacing: 18.0,
        height: (42.0, 44.0),
        circular: false,
    },
    Format {
        tag: "PP384",
        rows: 16,
        cols: 24,
        spacing: 4.5,
        height: (14.0, 15.0),
        circular: false,
    },
    Format {
        tag: "RES1",
        rows: 1,
        cols: 1,
        spacing: 0.0,
        height: (30.0, 45.0),
        circular: false,
    },
];

const VENDORS: &[&str] = &[
    "MK",
    "Agilent",
    "Corning",
    "Eppendorf",
    "Greiner",
    "Nunc",
    "Axygen",
    "Bio-Rad",
];

pub fn uuid(rng: &mut impl Rng) -> String {
    Uuid::from_u128(rng.gen()).to_string()
}

pub fn round1(v: f64) -> f64 {
    (v * 10.0).round() / 10.0
}

pub fn plates(rng: &mut impl Rng, dims: &Dimensions) -> Plates {
    let mut names = BTreeSet::new();
    let mut out = Vec::new();
    while out.len() < dims.labware {
        let format = FORMATS.choose(rng).expect("formats");
        let vendor = VENDORS.choose(rng).expect("vendors");
        let mut name = format!("{vendor}_{}", format.tag);
        if !names.insert(name.clone()) {
            name = format!("{name}_{}", out.len() + 1);
            names.insert(name.clone());
        }
        out.push(plate(rng, dims, format, name, vendor));
    }
    crate::mock::stamp::ensure(rng, dims, &mut out);
    // Every workspace has a lidded plate, so Get Lid and Put Lid can run.
    if !out.iter().any(|p| p.lid_height > Some(0.0)) {
        if let Some(p) = out.iter_mut().find(|p| p.rows * p.cols > 1) {
            (p.lid_height, p.lid_bottom) = (Some(3.0), Some(round1(p.height - 1.2)));
        }
    }
    if dims.rig.tools.iter().any(|t| t.is_sv()) {
        let holder = tool_holder(&out[0]);
        out.push(holder);
    }
    Plates {
        version: Some("0.00".to_string()),
        plates: Some(out),
    }
}

pub const HOLDER_NAME: &str = "Tool Holder";

/// The 1x1 plate SV tools park in (LM400, LM500), shaped from a generated plate.
fn tool_holder(like: &Plate) -> Plate {
    Plate {
        id: "7001be00-0000-4000-8000-000000000001".to_string(),
        name: HOLDER_NAME.to_string(),
        manufacturer: "MK".to_string(),
        rows: 1,
        cols: 1,
        height: 10.0,
        well_depth: 1.0,
        stack_height: 10.0,
        length: 127.8,
        width: 85.5,
        lid_height: Some(0.0),
        lid_bottom: Some(0.0),
        ..like.clone()
    }
}

/// (name, id) of the tool holder definition.
pub fn holder(plates: &Plates) -> (String, String) {
    plates
        .plates
        .iter()
        .flatten()
        .find(|p| p.name == HOLDER_NAME)
        .map(|p| (p.name.clone(), p.id.clone()))
        .expect("SV rigs define a tool holder")
}

pub fn plate(
    rng: &mut impl Rng,
    dims: &Dimensions,
    f: &Format,
    name: String,
    vendor: &str,
) -> Plate {
    let current = dims.generation == Generation::Current;
    let height = round1(rng.gen_range(f.height.0..=f.height.1));
    let (rows, cols) = (f.rows as f64, f.cols as f64);
    let (well_width, well_length) = if f.spacing == 0.0 {
        (72.0, 108.0)
    } else {
        (round1(f.spacing * 0.8), round1(f.spacing * 0.8))
    };
    let part = format!(
        "{}-{}",
        vendor.to_uppercase(),
        rng.gen_range(100_000..999_999)
    );
    let trough = f.rows == 1 && f.cols == 1;
    let id = uuid(rng);
    // About 40% of fleet plates carry a lid; the id decides, so no draw shifts.
    let lidded = !trough && id.starts_with(['0', '1', '2', '3', '4', '5']);
    let (lid_height, lid_bottom) = lid(lidded, f, height);
    Plate {
        id,
        name,
        read_only: false,
        display: false,
        manufacturer: vendor.to_string(),
        part_number: current.then_some(part),
        notes: current.then(String::new),
        color: "-16777216".to_string(),
        well_color: current.then(|| "-65536".to_string()),
        rows: f.rows,
        cols: f.cols,
        height,
        length: 127.8,
        width: 85.5,
        well_depth: round1(height - rng.gen_range(1.0..3.0)),
        // A trough centres the head's A01 over its middle, per channel pitch
        // (9mm, 4.5mm, 18mm), as the fleet's 1x1 reservoirs do.
        well_row_spacing: if trough { 0.1 } else { f.spacing },
        well_col_spacing: if trough { 0.1 } else { f.spacing },
        pipette_to_a01_center_row_offset: if trough { -31.5 } else { 0.0 },
        pipette_to_a01_center_col_offset: if trough { -49.5 } else { 0.0 },
        pipette_to_a01_center_row_offset4_5: current.then_some(if trough { -33.75 } else { 0.0 }),
        pipette_to_a01_center_col_offset4_5: current.then_some(if trough { -51.75 } else { 0.0 }),
        pipette_to_a01_center_row_offset18: trough.then_some(-27.0),
        pipette_to_a01_center_col_offset18: trough.then_some(-45.0),
        a01_center_row_offset: round1((85.5 - (rows - 1.0) * f.spacing) / 2.0),
        a01_center_col_offset: round1((127.8 - (cols - 1.0) * f.spacing) / 2.0),
        z_clear: 10.0,
        z_tip_touch: 1.0,
        well_is_circular: f.circular,
        gripper_z_offset: current.then_some(0.0),
        well_width,
        well_length,
        well_width_bottom: round1(well_width * 0.7),
        well_length_bottom: round1(well_length * 0.7),
        stack_height: round1(height - rng.gen_range(2.0..6.0)),
        category: "Plate".to_string(),
        tip_type: current.then(String::new),
        tip_type_id: None,
        taper_code: [
            "FlatBottom",
            if f.circular { "RoundBottom" } else { "VBottom" },
        ]
        .choose(rng)
        .expect("taper")
        .to_string(),
        taper_height: 0.0,
        square_area_adjust: 1.0,
        volume_data_table: current.then(String::new),
        lid_height: Some(lid_height),
        lid_bottom: Some(lid_bottom),
        flange_height: Some(0.0),
        lid_z_offset: current.then_some(0.0),
    }
}

/// (LidHeight, LidBottom) as the fleet writes them: a 2-3mm lid resting just
/// below the plate's top, or zeros for no lid.
fn lid(lidded: bool, f: &Format, height: f64) -> (f64, f64) {
    match (lidded, f.rows * f.cols >= 384) {
        (false, _) => (0.0, 0.0),
        (true, wide) => (if wide { 2.0 } else { 3.0 }, round1(height - 1.2)),
    }
}
