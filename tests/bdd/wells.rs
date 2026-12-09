//! Steps about 384SV work moving to a 96-channel head by quadrants
//! (tests/features/import/heads.feature, "Quadrants"). The oracle runs the
//! bundle's method and the installed one and compares what reaches each
//! well.
use crate::bundles::{load, unpack, workspace};
use crate::heads::{installed, read};
use crate::installs::top_method;
use crate::passes::{cycles, Cycle};
use crate::LynxerWorld;
use cucumber::{given, then};
use lynxer::model::method::MM4Method;
use lynxer::model::zip::InstrumentData;
use std::collections::{BTreeMap, BTreeSet};

const QUADRANTS: [(i64, i64); 4] = [(0, 0), (0, 1), (1, 0), (1, 1)];

/// Wells of the labware an instance of `method` is.
fn wells(data: &InstrumentData, method: &MM4Method, instance: &str) -> u32 {
    let stacks = method.resource_maps.iter().flat_map(|m| &m.stacks);
    let mut elems = stacks.flat_map(|s| &s.elements);
    let elem = elems.find(|e| e.name == instance);
    let elem = elem.unwrap_or_else(|| panic!("{instance} is not placed"));
    let def = data
        .plate(&elem.labware_id)
        .or(data.tipbox(&elem.labware_id));
    let def = def.unwrap_or_else(|| panic!("{instance}: {} undefined", elem.labware_name));
    def.rows * def.cols
}

/// Per bundle method: (path, its cycles, the installed method, its cycles).
type Pair = (String, Vec<Cycle>, MM4Method, Vec<Cycle>);

/// The bundle's workspace, the destination's, and every method of both.
fn both(world: &LynxerWorld, name: &str) -> (InstrumentData, InstrumentData, Vec<Pair>) {
    let bundle = unpack(world, "~/bundle.bdl");
    let dir = workspace(world, name);
    // A pass method only runs through the loop of its caller.
    let own = |(from, _): &(String, MM4Method)| !from.starts_with("Methods/Quadrants/");
    let pairs = installed(world, name).into_iter().filter(own);
    let pairs = pairs.map(|(from, method)| {
        let ours = cycles(&bundle.join("Methods"), &read(&bundle.join(&from)));
        let theirs = cycles(&dir.join("Methods"), &method);
        (from, ours, method, theirs)
    });
    (load(&bundle), load(&dir), pairs.collect())
}

fn work(cycle: &Cycle) -> Vec<(String, String)> {
    let moves = cycle.moves.iter();
    moves.map(|m| (m.verb.clone(), m.plate.clone())).collect()
}

#[then(
    regex = r#"^the method installed on "([^"]+)" runs each tip cycle of the bundle's four times, with row and column offsets 0 0, 0 1, 1 0 and 1 1 on every 384-well plate$"#
)]
fn four_passes(world: &mut LynxerWorld, name: String) {
    let (_, data, pairs) = both(world, &name);
    let mut wide = 0;
    for (from, ours, method, theirs) in pairs {
        assert_eq!(theirs.len(), ours.len() * 4, "{from}: tip cycles");
        let tips: BTreeSet<&String> = theirs.iter().map(|c| &c.tipbox).collect();
        assert_eq!(tips.len(), theirs.len(), "{from}: fresh tips each pass");
        for (n, cycle) in theirs.iter().enumerate() {
            assert_eq!(work(cycle), work(&ours[n / 4]), "{from}: cycle {n}");
            for m in &cycle.moves {
                if wells(&data, &method, &m.plate) == 384 {
                    assert_eq!((m.row, m.column), QUADRANTS[n % 4], "{from}: {m:?}");
                    wide += 1;
                }
            }
        }
    }
    assert!(wide >= 4, "no step on a 384-well plate installed");
}

#[then(
    regex = r#"^the method installed on "([^"]+)" runs one tip cycle for every four of the bundle's, with no row or column offset$"#
)]
fn one_pass(world: &mut LynxerWorld, name: String) {
    let (_, _, pairs) = both(world, &name);
    let mut seen = 0;
    for (from, ours, _, theirs) in pairs {
        assert_eq!(theirs.len() * 4, ours.len(), "{from}: tip cycles");
        for (n, cycle) in theirs.iter().enumerate() {
            assert_eq!(work(cycle), work(&ours[n * 4]), "{from}: cycle {n}");
            let plain = cycle.moves.iter().all(|m| (m.row, m.column) == (0, 0));
            assert!(plain, "{from}: {cycle:?}");
            seen += cycle.moves.len();
        }
    }
    assert!(seen > 0, "no liquid step installed");
}

#[then(
    regex = r#"^no step of the method installed on "([^"]+)" on a single-well labware carries a row or column offset$"#
)]
fn reservoir_plain(world: &mut LynxerWorld, name: String) {
    let (_, data, pairs) = both(world, &name);
    let mut single = 0;
    for (from, _, method, theirs) in pairs {
        for m in theirs.iter().flat_map(|c| &c.moves) {
            if wells(&data, &method, &m.plate) == 1 {
                assert!(!m.offset, "{from}: {m:?}");
                single += 1;
            }
        }
    }
    assert!(
        single >= 4,
        "{single} steps on a single-well labware installed"
    );
}

/// (plate, quadrant, verb) -> the volume that verb moves at each well of
/// the quadrant; a single-well labware counts every channel into its well.
type Tally = BTreeMap<(String, (i64, i64), String), f64>;

/// The volume each move of a cycle moves. A Dispense that names none
/// empties the tips: what was aspirated less what was dispensed.
fn volumes(cycle: &Cycle) -> Vec<f64> {
    let mut held = 0.0;
    let mut out = Vec::new();
    for m in &cycle.moves {
        assert!(m.volumes.len() < 2, "{m:?}: one volume on every channel");
        let named = m
            .volumes
            .iter()
            .next()
            .map(|v| v.parse::<f64>().expect("a volume"));
        let volume = match (m.verb.as_str(), named) {
            ("Dispense", None) => held,
            (_, named) => named.unwrap_or_else(|| panic!("{m:?} names no volume")),
        };
        match m.verb.as_str() {
            "Aspirate" => held += volume,
            "Dispense" => held -= volume,
            _ => {}
        }
        out.push(volume);
    }
    out
}

fn tally(data: &InstrumentData, method: &MM4Method, cycles: &[Cycle]) -> Tally {
    let mut out = Tally::new();
    for cycle in cycles {
        for (m, volume) in cycle.moves.iter().zip(volumes(cycle)) {
            let at: Vec<((i64, i64), f64)> = match (wells(data, method, &m.plate), m.whole) {
                (384, true) => QUADRANTS.iter().map(|q| (*q, volume)).collect(),
                (384, false) => vec![((m.row, m.column), volume)],
                (1, true) => vec![((0, 0), volume * 384.0)],
                (1, false) => vec![((0, 0), volume * 96.0)],
                (wells, _) => panic!("{m:?} on labware of {wells} wells"),
            };
            for (quadrant, volume) in at {
                let key = (m.plate.clone(), quadrant, m.verb.clone());
                *out.entry(key).or_default() += volume;
            }
        }
    }
    out
}

#[then(
    regex = r#"^the method installed on "([^"]+)" moves the same volume in and out of every well as the bundle's$"#
)]
fn same_wells(world: &mut LynxerWorld, name: String) {
    let (bundle, data, pairs) = both(world, &name);
    let mut seen = 0;
    for (from, ours, method, theirs) in pairs {
        let dir = unpack(world, "~/bundle.bdl");
        let was = tally(&bundle, &read(&dir.join(&from)), &ours);
        assert_eq!(was, tally(&data, &method, &theirs), "{from}");
        seen += was.len();
    }
    assert!(seen > 0, "the bundle moves no liquid");
}

/// The plate the stamp dispenses to becomes a 96-well plate the workspace
/// defines.
#[given(regex = r#"^the method of "([^"]+)" stamps a 96-well plate, four tips to a well$"#)]
fn narrow(world: &mut LynxerWorld, name: String) {
    let dir = workspace(world, &name);
    let data = load(&dir);
    let mut plates = data.plates.plates.iter().flatten();
    let plate = plates.find(|p| (p.rows, p.cols) == (8, 12));
    let plate = plate.expect("a 96-well plate");
    let path = dir.join("Methods").join(top_method(&dir));
    let mut method = read(&path);
    let to = cycles(&dir.join("Methods"), &method)
        .iter()
        .flat_map(|c| &c.moves)
        .find(|m| m.verb == "Dispense")
        .expect("a Dispense")
        .plate
        .clone();
    let stacks = method.resource_maps.iter_mut().flat_map(|m| &mut m.stacks);
    for elem in stacks.flat_map(|s| &mut s.elements) {
        if elem.name == to {
            elem.labware_id = plate.id.clone();
            elem.labware_name = plate.name.clone();
        }
    }
    std::fs::write(&path, format!("\u{feff}{}", method.to_xml_string())).expect("write method");
}

#[then(
    regex = r#"^the method installed on "([^"]+)" runs every tip cycle of the bundle's from the same tipbox, on the same plates at the same row and column offsets$"#
)]
fn same_passes(world: &mut LynxerWorld, name: String) {
    let (_, _, pairs) = both(world, &name);
    let mut seen = 0;
    for (from, ours, _, theirs) in pairs {
        assert_eq!(theirs.len(), ours.len(), "{from}: tip cycles");
        for (n, (was, now)) in ours.iter().zip(&theirs).enumerate() {
            assert_eq!(now.tipbox, was.tipbox, "{from}: cycle {n} tipbox");
            let at = |c: &Cycle| {
                c.moves
                    .iter()
                    .map(|m| (m.plate.clone(), m.row, m.column))
                    .collect::<Vec<_>>()
            };
            assert_eq!(at(now), at(was), "{from}: cycle {n}");
            seen += 1;
        }
    }
    assert!(seen >= 4, "no quadrant pass installed");
}
