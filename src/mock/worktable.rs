//! Worktable layouts: SBS locations on a 5-wide grid, one waste, and the
//! zero-footprint `WORKTABLESOURCETAG` marker every export carries. Dual
//! instruments add a Right side and a `Complete` union with side prefixes.
use crate::mock::{XSD, XSI};
use crate::model::configuration::worktable::{
    MMLocation, MMLocationToolFilter, ToolFilter, Worktable, WorktableKind,
};
use crate::model::mock::{Dimensions, Generation, Head, Layout, Naming};
use crate::model::rig::Rod;
use rand::Rng;

pub fn build(rng: &mut impl Rng, dims: &Dimensions) -> Vec<(WorktableKind, Worktable, ToolFilter)> {
    let left = locations(rng, dims, 0.0);
    let mut out = vec![(WorktableKind::Left, worktable(left.clone()), filter(&left))];
    if dims.layout == Layout::Dual {
        let right = locations(rng, dims, 1000.0);
        let complete: Vec<MMLocation> = prefixed("Left", &left)
            .chain(prefixed("Right", &right))
            .collect();
        out.push((
            WorktableKind::Right,
            worktable(right.clone()),
            filter(&right),
        ));
        out.push((
            WorktableKind::Complete,
            worktable(complete.clone()),
            filter(&complete),
        ));
    }
    out
}

fn worktable(locations: Vec<MMLocation>) -> Worktable {
    Worktable {
        xmlns_xsi: Some(XSI.to_string()),
        xmlns_xsd: Some(XSD.to_string()),
        locations,
        tool_filter: None,
    }
}

/// The gripper is blocked on the waste, the shape real ToolFilter files have.
fn filter(locations: &[MMLocation]) -> ToolFilter {
    ToolFilter {
        xmlns_xsi: Some(XSI.to_string()),
        xmlns_xsd: Some(XSD.to_string()),
        filters: locations
            .iter()
            .filter(|l| l.is_waste)
            .map(|l| MMLocationToolFilter {
                name: l.name.clone(),
                blocked_tool_names: vec!["Gripper".to_string()],
            })
            .collect(),
    }
}

fn prefixed<'a>(
    side: &'a str,
    locations: &'a [MMLocation],
) -> impl Iterator<Item = MMLocation> + 'a {
    locations.iter().map(move |l| MMLocation {
        name: format!("{side}:{}", l.name),
        ..l.clone()
    })
}

fn locations(rng: &mut impl Rng, dims: &Dimensions, x_shift: f64) -> Vec<MMLocation> {
    let current = dims.generation == Generation::Current;
    let length = if rng.gen_bool(0.5) {
        127.8
    } else {
        127.76000213623047
    };
    // A Lynx deck is wider than deep: more columns (X) than rows (Y).
    let rows = ((dims.locations as f64 / 2.0).sqrt().floor() as usize).max(1);
    let cols = dims.locations.div_ceil(rows);
    let mut out: Vec<MMLocation> = (1..=dims.locations)
        .map(|n| {
            let (col, row) = (((n - 1) % cols) as f64, ((n - 1) / cols) as f64);
            let waste = n == dims.locations;
            MMLocation {
                name: dims.naming.location(n),
                x_pos: round2(8.45 + x_shift + col * 140.2 + rng.gen_range(-0.3..0.3)),
                y_pos: round2(-9.6 - row * 104.6 + rng.gen_range(-0.3..0.3)),
                z_pos: round2(-238.8 + rng.gen_range(-0.4..0.4)),
                length,
                width: 85.5,
                is_waste: waste,
                waste_height: if waste { 50.0 } else { 0.0 },
                waste_name: None,
                z_clearance: current.then_some(0.0),
                linked_location: None,
            }
        })
        .collect();
    if x_shift == 0.0 {
        out.extend(parks(dims));
    }
    out.push(MMLocation {
        name: format!("WORKTABLESOURCETAG{}", stamp(rng)),
        waste_name: Some("Lynx:Left".to_string()),
        z_clearance: current.then_some(0.0),
        linked_location: current.then(|| "-0".to_string()),
        ..MMLocation::default()
    });
    out
}

/// Where an SV tool parks in its tool holder: `SV24` (LM400) or
/// `toolholder_24` (LM500), by the instrument's naming style.
pub fn park(dims: &Dimensions, head: Head) -> String {
    let n = head.channels();
    match Naming::ALL
        .iter()
        .position(|s| *s == dims.naming)
        .unwrap_or(0)
        % 2
    {
        0 => format!("SV{n}"),
        _ => format!("toolholder_{n}"),
    }
}

/// Where a magnetic rod tool parks: `96MagRod` or `toolholder_96MagRod`.
pub fn rod_park(dims: &Dimensions, rod: Rod) -> String {
    match Naming::ALL
        .iter()
        .position(|s| *s == dims.naming)
        .unwrap_or(0)
        % 2
    {
        0 => rod.as_str().to_string(),
        _ => format!("toolholder_{}", rod.as_str()),
    }
}

/// Every park location name the rig needs: SV tools, then rods.
pub fn park_names(dims: &Dimensions) -> Vec<String> {
    let sv = dims
        .rig
        .tools
        .iter()
        .filter(|t| t.is_sv())
        .map(|h| park(dims, *h));
    let rods = dims.rig.rods.iter().map(|r| rod_park(dims, *r));
    sv.chain(rods).collect()
}

/// One SBS-sized park location per tool on the Head Motor, in a row in
/// front of the grid.
fn parks(dims: &Dimensions) -> Vec<MMLocation> {
    let current = dims.generation == Generation::Current;
    park_names(dims)
        .into_iter()
        .enumerate()
        .map(|(i, name)| MMLocation {
            name,
            x_pos: round2(8.45 + i as f64 * 140.2),
            y_pos: 104.6,
            z_pos: -238.8,
            length: 127.8,
            width: 85.5,
            z_clearance: current.then_some(0.0),
            ..MMLocation::default()
        })
        .collect()
}

fn round2(v: f64) -> f64 {
    (v * 100.0).round() / 100.0
}

/// A fake export timestamp in the `6/2/2026 11:35:30 AM` shape.
fn stamp(rng: &mut impl Rng) -> String {
    format!(
        "{}/{}/2026 {}:{:02}:{:02} {}",
        rng.gen_range(1..=12),
        rng.gen_range(1..=28),
        rng.gen_range(1..=12),
        rng.gen_range(0..60),
        rng.gen_range(0..60),
        if rng.gen_bool(0.5) { "AM" } else { "PM" }
    )
}
