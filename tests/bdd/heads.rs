//! Steps about moving a method between 96-channel heads
//! (tests/features/import/heads.feature). The oracle reads the installed
//! methods through the receipt and compares them with the bundle's.
use crate::binding::params;
use crate::bundles::{unpack, workspace};
use crate::installs::top_method;
use crate::LynxerWorld;
use cucumber::{given, then};
use lynxer::mock::catalog::command;
use lynxer::model::method::{MM4Method, Step};
use std::path::Path;

const HEADS: [&str; 4] = ["VVP96", "96SV", "24SV", "384SV"];
const TOOL: [&str; 4] = [
    "Load Tool",
    "Unload Tool",
    "Initialize Tool",
    "Set Tool Type",
];

pub fn read(path: &Path) -> MM4Method {
    let bytes = std::fs::read(path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    MM4Method::from_str(String::from_utf8_lossy(&bytes)).expect("method")
}

/// (bundle path, installed method) of every method the receipt lists, the
/// exported method first.
pub fn installed(world: &LynxerWorld, name: &str) -> Vec<(String, MM4Method)> {
    let dir = workspace(world, name);
    let text = std::fs::read_to_string(dir.join(".lynxer/receipt.toml")).expect("a receipt");
    let receipt: toml::Value = text.parse().expect("receipt.toml is TOML");
    let install = &receipt["install"].as_array().expect("install")[0];
    let top = install["method"].as_str().expect("method").to_string();
    let mut out: Vec<(String, MM4Method)> = install["files"]
        .as_table()
        .expect("files")
        .iter()
        .filter(|(from, _)| from.to_lowercase().ends_with(".met"))
        .map(|(from, landed)| {
            (
                from.clone(),
                read(&dir.join(landed["at"].as_str().unwrap())),
            )
        })
        .collect();
    out.sort_by_key(|(from, _)| *from != top);
    assert!(!out.is_empty(), "the receipt lists no methods");
    out
}

fn names(method: &MM4Method) -> Vec<String> {
    let steps = method.steps().iter();
    steps
        .map(|s| s.command_name().unwrap_or_default())
        .collect()
}

/// The head a command name is written for, if any.
fn head(name: &str) -> Option<&'static str> {
    HEADS
        .into_iter()
        .find(|h| name.ends_with(&format!("({h})")))
}

pub fn base(name: &str) -> &str {
    name.split('(').next().unwrap_or_default()
}

/// (command, plate, volume) of every liquid step; every channel of a step
/// must ask for the same volume.
fn moves(method: &MM4Method) -> Vec<(String, String, String)> {
    let mut out = Vec::new();
    for step in method.steps() {
        let name = step.command_name().unwrap_or_default();
        if !matches!(base(&name), "Aspirate" | "Dispense" | "Mix") {
            continue;
        }
        let params = params(step);
        let of = |key: &str| {
            params
                .iter()
                .find(|(k, _)| k == key)
                .map(|(_, v)| v.clone())
        };
        let mut volumes: Vec<&String> = params
            .iter()
            .filter(|(k, _)| k.ends_with(".volume"))
            .map(|(_, v)| v)
            .collect();
        volumes.dedup();
        assert_eq!(volumes.len(), 1, "{name}: one volume on every channel");
        let plate = of("plate").unwrap_or_default();
        out.push((base(&name).to_string(), plate, volumes[0].clone()));
    }
    out
}

#[then(
    regex = r#"^every head step of the method installed on "([^"]+)" is written for "([^"]+)"$"#
)]
fn written_for(world: &mut LynxerWorld, name: String, to: String) {
    let mut seen = 0;
    for (from, method) in installed(world, &name) {
        for step in names(&method).iter().filter(|n| head(n).is_some()) {
            assert_eq!(head(step), Some(to.as_str()), "{from}: {step}");
            seen += 1;
        }
    }
    assert!(seen > 0, "no head steps installed");
}

#[then(
    regex = r#"^the method installed on "([^"]+)" moves the same volumes between the same plates as the bundle's$"#
)]
fn same_moves(world: &mut LynxerWorld, name: String) {
    let bundle = unpack(world, "~/bundle.bdl");
    let mut seen = 0;
    for (from, method) in installed(world, &name) {
        let ours = moves(&read(&bundle.join(&from)));
        assert_eq!(ours, moves(&method), "{from}");
        seen += ours.len();
    }
    assert!(seen > 0, "the bundle moves no liquid");
}

#[then(
    regex = r#"^the method installed on "([^"]+)" runs "([^"]+)" before its first head step and "([^"]+)" after its last$"#
)]
fn tool_around(world: &mut LynxerWorld, name: String, load: String, unload: String) {
    let (from, method) = installed(world, &name).remove(0);
    let on_head: Vec<String> = names(&method)
        .into_iter()
        .filter(|n| head(n).is_some())
        .collect();
    assert!(on_head.len() > 2, "{from}: {on_head:?}");
    assert_eq!(on_head.first(), Some(&load), "{from}: {on_head:?}");
    assert_eq!(on_head.last(), Some(&unload), "{from}: {on_head:?}");
    let inner = &on_head[1..on_head.len() - 1];
    assert!(inner.iter().all(|n| !TOOL.contains(&base(n))), "{inner:?}");
}

#[then(
    regex = r#"^the method installed on "([^"]+)" has no "Load Tool", "Unload Tool", "Initialize Tool", or "Set Tool Type" step$"#
)]
fn no_tool_steps(world: &mut LynxerWorld, name: String) {
    for (from, method) in installed(world, &name) {
        let tool: Vec<String> = names(&method)
            .into_iter()
            .filter(|n| TOOL.contains(&base(n)))
            .collect();
        assert!(tool.is_empty(), "{from}: {tool:?}");
    }
}

/// `like` as a step of the catalog command `name` with its usual values.
pub fn catalog_step(like: &Step, name: &str) -> Step {
    let cmd = command(name).unwrap_or_else(|| panic!("catalog lacks {name}"));
    let mut step = like.clone();
    for prop in &mut step.properties.simple_properties {
        match prop.name.as_str() {
            "CommandId" => prop.value = cmd.id.to_string(),
            "CommandName" => prop.value = cmd.name.to_string(),
            _ => {}
        }
    }
    let items = &mut step
        .properties
        .parameters
        .as_mut()
        .expect("parameters")
        .items
        .items;
    let template = items[0].clone();
    *items = cmd
        .expanded_params()
        .into_iter()
        .map(|(key, param)| {
            let mut item = template.clone();
            item.simple[0].value = key;
            item.simple[1].param_type = Some(param.ty.to_string());
            item.simple[1].is_null = param.ty == "Null";
            item.simple[1].value = match param.reference {
                Some("vid") => cmd.id.to_string(),
                _ => param.default.unwrap_or("").to_string(),
            };
            item
        })
        .collect();
    step
}

/// Put a step of `command` just before the method's Eject Tips.
#[given(regex = r#"^the method of "([^"]+)" has an? "([^"]+)" step$"#)]
fn has_step(world: &mut LynxerWorld, name: String, command: String) {
    let dir = workspace(world, &name);
    let path = dir.join("Methods").join(top_method(&dir));
    let mut method = read(&path);
    let steps = method.steps_mut();
    let eject = steps
        .iter()
        .position(|s| base(&s.command_name().unwrap_or_default()) == "Eject Tips")
        .expect("an Eject Tips step");
    let new = catalog_step(&steps[eject], &command);
    steps.insert(eject, new);
    std::fs::write(&path, format!("\u{feff}{}", method.to_xml_string())).expect("write method");
}

#[then(
    regex = r#"^the method installed on "([^"]+)" has a Comment starting "([^"]+)" where the Vent was$"#
)]
fn note_where(world: &mut LynxerWorld, name: String, start: String) {
    let (from, method) = installed(world, &name).remove(0);
    let steps = method.steps();
    let eject = steps
        .iter()
        .position(|s| base(&s.command_name().unwrap_or_default()) == "Eject Tips")
        .expect("an Eject Tips step");
    let note = &steps[eject - 1];
    assert_eq!(note.command_name().as_deref(), Some("Comment"), "{from}");
    let text = note.get_parameter("Comment").unwrap_or_default();
    assert!(text.starts_with(&start), "{from}: {text}");
}

#[then(regex = r#"^the method installed on "([^"]+)" has no "([^"]+)" step$"#)]
fn no_step(world: &mut LynxerWorld, name: String, command: String) {
    for (from, method) in installed(world, &name) {
        let found = names(&method).into_iter().any(|n| base(&n) == command);
        assert!(!found, "{from} still has a {command} step");
    }
}

#[then(
    regex = r#"^every method installed on "([^"]+)" opens with a Comment starting "([^"]+)" and a Show Message$"#
)]
fn flagged(world: &mut LynxerWorld, name: String, start: String) {
    for (from, method) in installed(world, &name) {
        let steps = method.steps();
        let opening = names(&method).into_iter().take(2).collect::<Vec<_>>();
        assert_eq!(opening, ["Comment", "Show Message"], "{from}");
        let text = steps[0].get_parameter("Comment").unwrap_or_default();
        assert!(text.starts_with(&start), "{from}: {text}");
        let shown = steps[1].get_parameter("Message").unwrap_or_default();
        assert!(shown.contains("Revalidate"), "{from}: {shown}");
    }
}
