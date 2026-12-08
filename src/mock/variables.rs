//! `WorkspaceVariables.config`: `PREFIX.group.leaf` names methods can read,
//! assign, or miss.
use crate::model::workspace::variables::{Variable, Variables, WorkspaceVariables};
use rand::seq::SliceRandom;
use rand::Rng;
use std::collections::BTreeSet;

const PREFIXES: &[&str] = &["XFER", "PREP", "DILUTE", "QC", "ASSAY", "MK", "CHECK"];
const GROUPS: &[&str] = &[
    "input",
    "transfer",
    "source",
    "destination",
    "settings",
    "aspirate",
    "dispense",
];
const LEAVES: &[&str] = &[
    "volume",
    "labware",
    "nest",
    "tool",
    "hpc",
    "llt",
    "count",
    "wells",
    "replicates",
    "mix",
    "port",
];

/// `count` distinct `PREFIX.group.leaf` variables; values are numbers,
/// booleans, ports, or names of the instrument's labware and locations.
pub fn variables(
    rng: &mut impl Rng,
    count: usize,
    labware: &[String],
    locations: &[String],
) -> WorkspaceVariables {
    let mut seen = BTreeSet::new();
    let mut variable = Vec::new();
    while variable.len() < count {
        let name = format!(
            "{}.{}.{}",
            PREFIXES.choose(rng).expect("prefix"),
            GROUPS.choose(rng).expect("group"),
            LEAVES.choose(rng).expect("leaf")
        );
        if !seen.insert(name.clone()) {
            continue;
        }
        let value = match rng.gen_range(0..6) {
            0 => rng.gen_range(1..=384).to_string(),
            1 => format!("{:.1}", rng.gen_range(0.5..1000.0)),
            2 => if rng.gen_bool(0.5) { "True" } else { "False" }.to_string(),
            3 => format!("COM{}", rng.gen_range(1..=9)),
            4 => labware.choose(rng).cloned().unwrap_or_default(),
            _ => locations.choose(rng).cloned().unwrap_or_default(),
        };
        variable.push(Variable { name, value });
    }
    WorkspaceVariables {
        variables: Variables { variable },
    }
}
