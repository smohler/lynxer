//! Steps for tests/features/import/mir.feature, rule "Import reports where
//! the installed tree does other work than the export": the bundle's MIR
//! against the one an import keeps.
use crate::bundles::workspace;
use crate::programs::{carried, kept, rewrite};
use crate::LynxerWorld;
use cucumber::{given, then};

/// Every bundle in these steps is exported from MK100.
const SOURCE: &str = "MK100";

fn differences(world: &LynxerWorld, name: &str, bundle: &str) -> Vec<lynx_mir::Difference> {
    let (_, program) = kept(world, name);
    lynx_mir::compare(&carried(world, bundle, SOURCE), &program)
}

fn stdout(world: &LynxerWorld) -> String {
    String::from_utf8_lossy(&world.output().stdout).to_string()
}

#[then(
    regex = r#"^the MIR of the bundle's method on "([^"]+)" is like the one "([^"]+)" carries$"#
)]
fn like_on_source(world: &mut LynxerWorld, name: String, bundle: String) {
    let source = carried(world, &bundle, SOURCE);
    let method = source
        .method
        .strip_prefix("Methods/")
        .unwrap_or(&source.method);
    let again = lynxer::export::mir(&workspace(world, &name), method).unwrap();
    assert!(!source.ops.is_empty(), "the bundle's MIR has no ops");
    assert_eq!(lynx_mir::compare(&source, &again), vec![]);
}

#[then(regex = r#"^the MIR kept on "([^"]+)" is like the one "([^"]+)" carries$"#)]
fn like_kept(world: &mut LynxerWorld, name: String, bundle: String) {
    assert_eq!(differences(world, &name, &bundle), vec![]);
    let out = stdout(world);
    assert!(
        !out.contains("the export"),
        "a difference was printed\n{out}"
    );
}

#[then(regex = r#"^the MIR kept on "([^"]+)" puts the labware of "([^"]+)" on other nests$"#)]
fn other_nests(world: &mut LynxerWorld, name: String, bundle: String) {
    let split = |p: &lynx_mir::Program| -> Vec<(String, String)> {
        let keys = p
            .deck
            .labware
            .iter()
            .filter_map(|l| l.name.rsplit_once('@'));
        keys.map(|(n, nest)| (n.to_string(), nest.to_string()))
            .collect()
    };
    let was = split(&carried(world, &bundle, SOURCE));
    let now = split(&kept(world, &name).1);
    let moved = was
        .iter()
        .any(|(n, nest)| now.iter().any(|(m, other)| m == n && other != nest));
    assert!(moved, "no labware changed nest: {was:?} -> {now:?}");
}

#[given(regex = r#"^the exported method in "([^"]+)" moves twice its volumes$"#)]
fn doubled(world: &mut LynxerWorld, bundle: String) {
    rewrite(world, &bundle, |method| {
        let dicts = method.steps_mut().iter_mut();
        let dicts = dicts.flat_map(|s| s.properties.parameters.iter_mut());
        let items = dicts.flat_map(|d| d.items.items.iter_mut());
        for item in items.filter(|i| i.simple.len() > 1) {
            let volume = item.simple[0].value.ends_with(".volume");
            let value = item.simple[1].value.parse::<f64>().ok();
            if let Some(v) = value.filter(|_| volume) {
                item.simple[1].value = (v * 2.0).to_string();
            }
        }
    });
}

#[then(
    regex = r#"^the output names every difference of the MIR kept on "([^"]+)" from the one "([^"]+)" carries, a volume among them$"#
)]
fn differences_reported(world: &mut LynxerWorld, name: String, bundle: String) {
    let found = differences(world, &name, &bundle);
    let volume = found
        .iter()
        .any(|d| d.kind == lynx_mir::Change::VolumeDiffers);
    assert!(volume, "no volume difference: {found:?}");
    let out = stdout(world);
    for d in found {
        let at = d.destination.or(d.source).unwrap();
        let line = format!("MIR {} step {}: {}", at.method, at.step, d.message);
        assert!(out.contains(&line), "missing {line}\n{out}");
    }
}
