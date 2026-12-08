//! Steps about method shape, resource maps, plate parameters, variables and
//! the files a method depends on.
use crate::{tree, LynxerWorld};
use cucumber::then;
use lynxer::model::configuration::worktable::Worktable;
use lynxer::model::method::{MM4Method, Step};
use lynxer::model::traits::MM4File;
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

pub fn methods(dir: &Path) -> Vec<(PathBuf, MM4Method)> {
    let mut out: Vec<(PathBuf, MM4Method)> = tree(dir)
        .into_iter()
        .filter(|(name, _)| name.ends_with(".met"))
        .map(|(name, bytes)| {
            (
                dir.join(&name),
                MM4Method::from_str(String::from_utf8_lossy(&bytes)).expect("method"),
            )
        })
        .collect();
    out.sort_by_key(|(p, _)| (p.components().count(), p.clone()));
    assert!(!out.is_empty(), "no methods under {}", dir.display());
    out
}

pub fn the_method(world: &mut LynxerWorld, dir: &str) -> MM4Method {
    let dir = world.path(dir);
    world.methods_dir = Some(dir.clone());
    methods(&dir).remove(0).1
}

pub fn remembered(world: &LynxerWorld) -> Vec<(PathBuf, MM4Method)> {
    methods(
        world
            .methods_dir
            .as_ref()
            .expect("a 'methods under' step first"),
    )
}

pub fn params(step: &Step) -> Vec<(String, String)> {
    step.properties
        .parameters
        .iter()
        .flat_map(|d| &d.items.items)
        .filter_map(|i| {
            Some((
                i.simple.first()?.value.clone(),
                i.simple.get(1)?.value.clone(),
            ))
        })
        .collect()
}

pub fn names(method: &MM4Method) -> Vec<String> {
    method
        .steps()
        .iter()
        .filter_map(|s| s.command_name())
        .map(|n| n.split('(').next().unwrap().to_string())
        .collect()
}

/// `needles` appear in `haystack` in order, not necessarily adjacent.
fn subsequence(haystack: &[String], needles: &[&str]) -> bool {
    let mut it = haystack.iter();
    needles.iter().all(|n| it.any(|h| h == n))
}

#[then(
    regex = r#"^the command sequence of the method under "([^"]+)" matches the "([^"]+)" shape$"#
)]
fn shape_matches(world: &mut LynxerWorld, dir: String, template: String) {
    let seq = names(&the_method(world, &dir));
    let ok = match template.as_str() {
        "transfer" => {
            subsequence(&seq, &["Load Tips", "Aspirate", "Dispense", "Eject Tips"])
                && !seq.contains(&"Begin Loop".to_string())
        }
        "stamp" => subsequence(
            &seq,
            &[
                "Begin Loop",
                "Aspirate",
                "Dispense",
                "Loop Until",
                "Run Script",
            ],
        ),
        "serial-dilution" => {
            seq.iter().filter(|n| *n == "Aspirate").count() >= 3 && seq.contains(&"Mix".to_string())
        }
        "tip-load-test" => {
            subsequence(
                &seq,
                &["Begin Loop", "Load Tips", "Eject Tips", "Loop Until"],
            ) && !seq.contains(&"Aspirate".to_string())
        }
        "workflow" => subsequence(
            &seq,
            &["Comment", "Load Tips", "Aspirate", "Dispense", "Eject Tips"],
        ),
        other => panic!("unknown template {other}"),
    };
    assert!(ok, "{template}: {seq:?}");
}

#[then(regex = r#"^the method contains at least one of "([^"]+)", "([^"]+)", "([^"]+)"$"#)]
fn contains_one_of(world: &mut LynxerWorld, a: String, b: String, c: String) {
    let seq = names(&remembered(world).remove(0).1);
    assert!([a, b, c].iter().any(|n| seq.contains(n)), "{seq:?}");
}

#[then(regex = r#"^the method under "([^"]+)" has exactly 1 resource map on worktable "([^"]+)"$"#)]
fn one_resource_map(world: &mut LynxerWorld, dir: String, worktable: String) {
    let method = the_method(world, &dir);
    assert_eq!(method.resource_maps.len(), 1);
    assert_eq!(method.resource_maps[0].worktable_name, worktable);
}

#[then(regex = r"^it has between (\d+) and (\d+) labware stacks$")]
fn stack_count(world: &mut LynxerWorld, lo: usize, hi: usize) {
    let n = remembered(world).remove(0).1.resource_maps[0].stacks.len();
    assert!((lo..=hi).contains(&n), "{n} stacks");
}

#[then(regex = r#"^stack categories include "([^"]+)" and "([^"]+)"$"#)]
fn stack_categories(world: &mut LynxerWorld, a: String, b: String) {
    let method = remembered(world).remove(0).1;
    let cats: BTreeSet<String> = method.resource_maps[0]
        .stacks
        .iter()
        .flat_map(|s| &s.elements)
        .map(|e| e.category.clone())
        .collect();
    assert!(cats.contains(&a) && cats.contains(&b), "{cats:?}");
}

#[then(regex = r#"^every stack LocationName exists on "([^"]+)"$"#)]
fn stack_locations(world: &mut LynxerWorld, worktable: String) {
    let wt = Worktable::from_file(world.path(&worktable)).expect("worktable");
    let names: BTreeSet<&str> = wt.locations.iter().map(|l| l.name.as_str()).collect();
    for stack in &remembered(world).remove(0).1.resource_maps[0].stacks {
        assert!(
            names.contains(stack.location_name.as_str()),
            "{}",
            stack.location_name
        );
    }
}

#[then(
    regex = r#"^every stack LabwareId exists in the user labware or the system tipbox definitions of "([^"]+)"$"#
)]
fn stack_labware(world: &mut LynxerWorld, instrument: String) {
    let ids = crate::methods::labware_ids(&world.path(&format!("~/out/{instrument}")));
    for id in remembered(world).remove(0).1.resource_maps[0].labware_ids() {
        assert!(ids.contains(id), "labware id {id} undefined");
    }
}

#[then(regex = r#"^about half the instance names follow "<LabwareName>_NN"$"#)]
fn instance_naming(world: &mut LynxerWorld) {
    let method = remembered(world).remove(0).1;
    let elems: Vec<_> = method.resource_maps[0]
        .stacks
        .iter()
        .flat_map(|s| &s.elements)
        .collect();
    let suffixed = elems
        .iter()
        .filter(|e| {
            e.name.strip_prefix(&e.labware_name).is_some_and(|rest| {
                rest.starts_with('_') && rest[1..].bytes().all(|b| b.is_ascii_digit())
            })
        })
        .count();
    let share = suffixed as f64 / elems.len().max(1) as f64;
    assert!(
        (0.2..=0.8).contains(&share),
        "{suffixed}/{} follow <LabwareName>_NN",
        elems.len()
    );
}
