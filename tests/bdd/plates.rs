//! Steps about `plate`-like parameters: instance names, locations, variables.
use crate::binding::{params, remembered};
use crate::LynxerWorld;
use cucumber::then;
use lynxer::model::configuration::worktable::Worktable;
use lynxer::model::method::MM4Method;
use lynxer::model::traits::MM4File;
use std::collections::BTreeSet;
use std::path::PathBuf;

fn plate_values(methods: &[(PathBuf, MM4Method)], keys: &[&str]) -> Vec<String> {
    methods
        .iter()
        .flat_map(|(_, m)| m.steps().iter().flat_map(params).collect::<Vec<_>>())
        .filter(|(n, v)| keys.iter().any(|k| n == k) && !v.is_empty())
        .map(|(_, v)| v)
        .collect()
}

#[then(regex = r#"^some "plate" parameters equal a resource-map instance name$"#)]
fn plates_name_instances(world: &mut LynxerWorld) {
    let default_dir = world.path("~/out/MK100/Methods");
    world.methods_dir.get_or_insert(default_dir);
    let methods = remembered(world);
    let instances: BTreeSet<String> = methods
        .iter()
        .flat_map(|(_, m)| {
            m.resource_maps.iter().flat_map(|r| {
                r.stacks
                    .iter()
                    .flat_map(|s| s.elements.iter().map(|e| e.name.clone()))
            })
        })
        .collect();
    assert!(plate_values(&methods, &["plate"])
        .iter()
        .any(|v| instances.contains(v)));
}

#[then(
    regex = r#"^some "plate" or "_source" or "_destination" parameters equal a worktable location name$"#
)]
fn plates_name_locations(world: &mut LynxerWorld) {
    let methods = remembered(world);
    let configuration = world
        .methods_dir
        .as_ref()
        .unwrap()
        .parent()
        .unwrap()
        .join("Configuration");
    let locations: BTreeSet<String> = std::fs::read_dir(configuration)
        .expect("Configuration/")
        .flatten()
        .filter(|e| {
            e.file_name()
                .to_string_lossy()
                .ends_with(".Worktable.config")
        })
        .flat_map(|e| Worktable::from_file(e.path()).expect("worktable").locations)
        .map(|l| l.name)
        .collect();
    assert!(
        plate_values(&methods, &["plate", "_source", "_destination"])
            .iter()
            .any(|v| locations.contains(v))
    );
}

#[then(regex = r#"^some "plateVariable" parameters name a variable instead$"#)]
fn plate_variables(world: &mut LynxerWorld) {
    assert!(!plate_values(&remembered(world), &["plateVariable"]).is_empty());
}
