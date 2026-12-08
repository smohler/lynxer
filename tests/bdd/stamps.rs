//! Steps about the stamp template under `--with plates=` (mock.feature):
//! which labware a stamp works and where its tips come from.
use crate::binding::methods;
use crate::bundles::load;
use crate::passes::{cycles, Cycle};
use crate::LynxerWorld;
use cucumber::then;
use lynxer::model::method::MM4Method;
use lynxer::model::zip::InstrumentData;
use std::collections::BTreeSet;
use std::path::PathBuf;

/// A `Stamp ...` method of a workspace and the tip cycles it runs.
pub struct Stamp {
    pub path: PathBuf,
    pub method: MM4Method,
    pub cycles: Vec<Cycle>,
}

/// The workspace at `inst` and every stamp under its `Methods/`.
pub fn stamps(world: &LynxerWorld, inst: &str) -> (InstrumentData, Vec<Stamp>) {
    let inst = world.path(inst);
    let dir = inst.join("Methods");
    let found: Vec<Stamp> = methods(&dir)
        .into_iter()
        .filter(|(path, _)| {
            let stem = path.file_stem().unwrap().to_string_lossy();
            stem.starts_with("Stamp ") && !stem.ends_with(" Pass")
        })
        .map(|(path, method)| Stamp {
            cycles: cycles(&dir, &method),
            path,
            method,
        })
        .collect();
    assert!(!found.is_empty(), "no stamp under {}", dir.display());
    (load(&inst), found)
}

/// (category, rows, columns, nest, labware beside it on the nest) of an instance.
pub fn placed(
    data: &InstrumentData,
    stamp: &Stamp,
    instance: &str,
) -> (String, u32, u32, String, usize) {
    let stacks = stamp.method.resource_maps.iter().flat_map(|m| &m.stacks);
    let (stack, elem) = stacks
        .flat_map(|s| s.elements.iter().map(move |e| (s, e)))
        .find(|(_, e)| e.name == instance)
        .unwrap_or_else(|| panic!("{}: {instance} is not placed", stamp.path.display()));
    let def = data
        .plate(&elem.labware_id)
        .or(data.tipbox(&elem.labware_id));
    let def = def.unwrap_or_else(|| panic!("{instance}: {} undefined", elem.labware_name));
    let nest = stack.location_name.clone();
    (
        elem.category.clone(),
        def.rows,
        def.cols,
        nest,
        stack.elements.len(),
    )
}

pub fn wells(data: &InstrumentData, stamp: &Stamp, instance: &str) -> u32 {
    let (_, rows, cols, _, _) = placed(data, stamp, instance);
    rows * cols
}

#[then(
    regex = r#"^every stamp under "([^"]+)" aspirates from a (384-well plate|single-well reservoir) and dispenses to a 384-well plate$"#
)]
fn ends(world: &mut LynxerWorld, inst: String, source: String) {
    let source = if source.starts_with("384") { 384 } else { 1 };
    let (data, stamps) = stamps(world, &inst);
    for stamp in &stamps {
        let moves: Vec<_> = stamp.cycles.iter().flat_map(|c| &c.moves).collect();
        assert!(moves.iter().any(|m| m.verb == "Aspirate"), "no aspirate");
        assert!(moves.iter().any(|m| m.verb == "Dispense"), "no dispense");
        for m in moves {
            let want = if m.verb == "Aspirate" { source } else { 384 };
            let got = wells(&data, stamp, &m.plate);
            let at = stamp.path.display();
            assert_eq!(got, want, "{at}: {} on {}", m.verb, m.plate);
        }
    }
}

#[then(
    regex = r#"^every stamp under "([^"]+)" loads tips from (\d+) of (\d+)x(\d+) tips, each on a nest of its own$"#
)]
fn boxes(world: &mut LynxerWorld, inst: String, count: usize, rows: u32, cols: u32) {
    let (data, stamps) = stamps(world, &inst);
    for stamp in &stamps {
        let at = stamp.path.display();
        let names: BTreeSet<&String> = stamp.cycles.iter().map(|c| &c.tipbox).collect();
        assert_eq!(names.len(), count, "{at}: tipboxes {names:?}");
        let mut nests = BTreeSet::new();
        for name in names {
            let (category, r, c, nest, stacked) = placed(&data, stamp, name);
            assert_eq!(
                (category.as_str(), r, c),
                ("Tipbox", rows, cols),
                "{at}: {name}"
            );
            assert_eq!(stacked, 1, "{at}: {name} shares {nest}");
            assert!(nests.insert(nest), "{at}: {name} shares a nest");
        }
    }
}

#[then(regex = r#"^every stamp under "([^"]+)" runs (\d+) tip cycles?$"#)]
fn cycle_count(world: &mut LynxerWorld, inst: String, count: usize) {
    for stamp in stamps(world, &inst).1 {
        let at = stamp.path.display();
        assert_eq!(stamp.cycles.len(), count, "{at}: {:?}", stamp.cycles);
    }
}

#[then(regex = r#"^no liquid step of a stamp under "([^"]+)" carries a row or column offset$"#)]
fn no_offsets(world: &mut LynxerWorld, inst: String) {
    for stamp in stamps(world, &inst).1 {
        for m in stamp.cycles.iter().flat_map(|c| &c.moves) {
            assert!(!m.offset, "{}: {m:?}", stamp.path.display());
        }
    }
}
