//! Sampling an instrument's dimensions from the fleet's ranges, then pinning
//! them from `--with`.
use crate::mock::errors::MockError;
use crate::model::mock::{Dimensions, Generation, Head, Layout, Naming, Style, Sysdefs};
use crate::model::rig::{Rig, Rod};
use rand::rngs::StdRng;
use rand::Rng;
use rand::SeedableRng;
use std::collections::BTreeMap;

pub(crate) const KNOWN: &[&str] = &[
    "head",
    "tools",
    "dual-worktable",
    "liconic",
    "lunatic",
    "bioshake",
    "sysdefs",
    "generation",
    "workspace-name",
    "quirks",
    "clutter",
    "runnable",
    "anything",
    "references",
    "varied-channels",
    "branches",
    "wild",
    "locations",
    "tour",
    "renamed-locations",
    "missing-device",
    "sibling-tools",
    "template",
    "plates",
    "quadrants",
    "exchange",
];

const DEVICE_FLAGS: [(&str, &str); 3] = [
    ("liconic", "LiCONiC"),
    ("lunatic", "Lunatic"),
    ("bioshake", "BioShake"),
];

/// `--with head=VVP96,dual-worktable,liconic` parsed: flag -> optional value.
#[derive(Debug, Clone, Default)]
pub struct With(BTreeMap<String, Option<String>>);

impl With {
    pub fn parse(args: &[String]) -> Result<With, MockError> {
        let mut map = BTreeMap::new();
        for item in args.iter().flat_map(|a| a.split(',')).map(str::trim) {
            if item.is_empty() {
                continue;
            }
            let (key, value) = match item.split_once('=') {
                Some((k, v)) => (k, Some(v.to_string())),
                None => (item, None),
            };
            if !KNOWN.contains(&key) {
                return Err(MockError::UnknownWith(key.to_string()));
            }
            map.insert(key.to_string(), value);
        }
        Ok(With(map))
    }

    pub fn flag(&self, key: &str) -> bool {
        self.0.contains_key(key)
    }

    pub fn value(&self, key: &str) -> Option<&str> {
        self.0.get(key).and_then(|v| v.as_deref())
    }
}

/// Draw every dimension in a fixed order, then apply `--with` pins.
/// Path-changing quirks default off so scenario paths stay predictable.
pub fn sample<R: Rng + Clone>(rng: &mut R, with: &With) -> Result<Dimensions, MockError> {
    let mut dims = Dimensions {
        head: Head::ALL[rng.gen_range(0..Head::ALL.len())],
        rig: Rig::default(),
        layout: Layout::Left,
        naming: Naming::ALL[rng.gen_range(0..Naming::ALL.len())],
        locations: rng.gen_range(13..=69),
        labware: rng.gen_range(6..=25),
        tips: rng.gen_range(1..=2),
        variables: rng.gen_range(10..=280),
        devices: Vec::new(),
        sysdefs: [Sysdefs::Ddx, Sysdefs::DdiDdx, Sysdefs::DdxOld][rng.gen_range(0..3)],
        generation: [Generation::Current, Generation::Old][usize::from(rng.gen_ratio(1, 4))],
        workspace_name: false,
        quirks: false,
        clutter: false,
        runnable: false,
        tour: false,
        references: false,
        varied: false,
        branches: false,
        wild: false,
        style: Style::Tidy,
        stamp: None,
    };
    dims.rig = rig(rng, dims.head);
    // A forked stream, so rods never shift the draws after this one.
    let mut fork = StdRng::seed_from_u64(rng.clone().gen::<u64>() ^ 0x0006_D0D5);
    dims.rig.rods = rods(&mut fork, &dims.rig.tools);
    pin(&mut dims, with).and_then(|()| crate::mock::stamp::pin(with, &mut dims))?;
    crate::mock::extras::apply(rng, &mut dims, with);
    fit(&mut dims);
    Ok(dims)
}

/// The fleet's shapes: a lone VVP96, or two or three SV tools on a Head
/// Motor with a VVP96 beside them now and then.
fn rig(rng: &mut impl Rng, head: Head) -> Rig {
    let mut tools = vec![head];
    if !(head == Head::Vvp96 && rng.gen_bool(0.5)) {
        for sv in [Head::Sv24, Head::Sv96, Head::Sv384] {
            if sv != head && rng.gen_ratio(2, 3) {
                tools.push(sv);
            }
        }
        if tools.iter().filter(|t| t.is_sv()).count() < 2 {
            let spare = [Head::Sv96, Head::Sv24]
                .into_iter()
                .find(|t| !tools.contains(t));
            tools.extend(spare);
        }
        if head != Head::Vvp96 && rng.gen_ratio(1, 3) {
            tools.push(Head::Vvp96);
        }
    }
    Rig {
        tools,
        rods: Vec::new(),
        barcode_reader: rng.gen_ratio(3, 4),
        io_board: rng.gen_ratio(1, 3),
        barcode_mid: rng.gen_ratio(1, 4),
    }
}

/// Now and then a Head Motor also carries magnetic rods (LM1800).
fn rods(rng: &mut impl Rng, tools: &[Head]) -> Vec<Rod> {
    if !tools.iter().any(Head::is_sv) || !rng.gen_ratio(1, 3) {
        return Vec::new();
    }
    let mut rods: Vec<Rod> = Rod::ALL.into_iter().filter(|_| rng.gen_bool(0.5)).collect();
    if rods.is_empty() {
        rods.push(Rod::ALL[rng.gen_range(0..Rod::ALL.len())]);
    }
    rods
}

/// Keep the rig consistent after pins: the method head is one of the tools,
/// and two arms split SV tools (Left) from a VVP96 (Right).
pub fn fit(dims: &mut Dimensions) {
    let tools = &mut dims.rig.tools;
    if !tools.contains(&dims.head) {
        tools.push(dims.head);
    }
    if dims.layout == Layout::Dual {
        if !tools.contains(&Head::Vvp96) {
            tools.push(Head::Vvp96);
        }
        if !tools.iter().any(Head::is_sv) {
            tools.push(Head::Sv96);
        }
    }
    tools.sort_by_key(|t| Head::ALL.iter().position(|h| h == t));
    tools.dedup();
}

fn pin(dims: &mut Dimensions, with: &With) -> Result<(), MockError> {
    if let Some(head) = with.value("head") {
        dims.head = Head::parse(head).ok_or_else(|| MockError::BadWith(format!("head={head}")))?;
    }
    if let Some(list) = with.value("tools") {
        let bad = || MockError::BadWith(format!("tools={list}"));
        let names: Vec<&str> = list.split('+').collect();
        if names
            .iter()
            .any(|n| Head::parse(n).is_none() && Rod::parse(n).is_none())
        {
            return Err(bad());
        }
        dims.rig.tools = names.iter().filter_map(|n| Head::parse(n)).collect();
        dims.rig.rods = names.iter().filter_map(|n| Rod::parse(n)).collect();
        if dims.rig.tools.is_empty() {
            return Err(bad());
        }
        if with.value("head").is_none() {
            dims.head = dims.rig.tools[0];
        }
    }
    if with.flag("dual-worktable") {
        dims.layout = Layout::Dual;
    }
    dims.devices = DEVICE_FLAGS
        .iter()
        .filter(|(flag, _)| with.flag(flag))
        .map(|(_, device)| device.to_string())
        .collect();
    if let Some(s) = with.value("sysdefs") {
        dims.sysdefs = match s {
            "ddx" => Sysdefs::Ddx,
            "ddi-ddx" => Sysdefs::DdiDdx,
            "ddx-old" => Sysdefs::DdxOld,
            _ => return Err(MockError::BadWith(format!("sysdefs={s}"))),
        };
    }
    if let Some(g) = with.value("generation") {
        dims.generation = match g {
            "old" => Generation::Old,
            "current" => Generation::Current,
            _ => return Err(MockError::BadWith(format!("generation={g}"))),
        };
    }
    if let Some(n) = with.value("locations") {
        let bad = |_| MockError::BadWith(format!("locations={n}"));
        dims.locations = n.parse().map_err(bad)?;
    }
    dims.varied = with.flag("varied-channels");
    dims.branches = with.flag("branches");
    dims.wild = with.flag("wild");
    dims.workspace_name = with.flag("workspace-name");
    dims.quirks = with.flag("quirks");
    dims.clutter = with.flag("clutter");
    dims.tour = with.flag("tour");
    dims.runnable = with.flag("runnable") || dims.tour;
    Ok(())
}
