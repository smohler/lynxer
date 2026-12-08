//! `--cover`: instrument k takes the k-th value of every dimension, so one
//! run with enough instruments shows every value at least once, and the
//! summary table says which instruments carry which value.
use crate::mock::run::Written;
use crate::model::mock::{Dimensions, Generation, Head, Layout, Naming, Sysdefs};
use std::fmt::Write as _;

const DEVICE_SETS: [&[&str]; 5] = [
    &[],
    &["LiCONiC"],
    &["Lunatic"],
    &["BioShake"],
    &["LiCONiC", "BioShake"],
];

fn pick<T: Copy>(values: &[T], k: usize) -> T {
    values[(k - 1) % values.len()]
}

/// Override the sampled dimensions for instrument `k` (1-based).
pub fn apply(k: usize, dims: &mut Dimensions) {
    dims.head = pick(&Head::ALL, k);
    dims.layout = pick(&Layout::ALL, k);
    dims.naming = pick(&Naming::ALL, k);
    dims.devices = pick(&DEVICE_SETS, k)
        .iter()
        .map(|d| d.to_string())
        .collect();
    dims.sysdefs = pick(&Sysdefs::ALL, k);
    dims.generation = pick(&Generation::ALL, k);
    dims.workspace_name = pick(&[false, true], k);
    dims.quirks = pick(&[false, true, false], k);
    dims.clutter = pick(&[true, false, false], k);
    dims.rig.barcode_reader = pick(&[true, false], k);
    dims.rig.barcode_mid = pick(&[false, false, true], k);
    crate::mock::dims::fit(dims);
}

/// One line per dimension value: which instruments carry it, or `missing`.
pub fn table(written: &[Written]) -> String {
    let mut out = format!("coverage ({} instruments)\n", written.len());
    let mut row = |dimension: &str, value: &str, hit: Vec<&str>| {
        let _ = match hit.is_empty() {
            true => writeln!(out, "  {dimension:<15} {value:<20} missing"),
            false => writeln!(out, "  {dimension:<15} {value:<20} {}", hit.join(",")),
        };
    };
    let names = |f: &dyn Fn(&Dimensions) -> bool| -> Vec<&str> {
        written
            .iter()
            .filter(|w| f(&w.dims))
            .map(|w| w.name.as_str())
            .collect()
    };
    for head in Head::ALL {
        row("head", head.as_str(), names(&|d| d.head == head));
    }
    for layout in Layout::ALL {
        row(
            "worktables",
            layout.as_str(),
            names(&|d| d.layout == layout),
        );
    }
    for naming in Naming::ALL {
        row("naming", naming.as_str(), names(&|d| d.naming == naming));
    }
    for device in ["LiCONiC", "Lunatic", "BioShake"] {
        row(
            "device",
            device,
            names(&|d| d.devices.iter().any(|x| x == device)),
        );
    }
    for sysdefs in Sysdefs::ALL {
        row(
            "sysdefs",
            sysdefs.as_str(),
            names(&|d| d.sysdefs == sysdefs),
        );
    }
    for generation in Generation::ALL {
        row(
            "generation",
            generation.as_str(),
            names(&|d| d.generation == generation),
        );
    }
    row("workspace-name", "on", names(&|d| d.workspace_name));
    row("quirks", "on", names(&|d| d.quirks));
    row("clutter", "on", names(&|d| d.clutter));
    out
}
