//! Steps about quadrant passes of a 96-channel head folding into one
//! 384SV stamp (tests/features/import/heads.feature, "Quadrants"): what
//! the installed method no longer holds, the stamps that do not fold, and
//! a bundle written before the manifest recorded passes.
use crate::binding::params;
use crate::bundles::workspace;
use crate::heads::{base, catalog_step, installed, read};
use crate::installs::top_method;
use crate::run::lynxer;
use crate::LynxerWorld;
use cucumber::{given, then, when};
use lynxer::model::method::{MM4Method, Step};
use std::io::{Read, Write};

/// What a quadrant loop is made of beside its tip cycle.
const STEPPING: [&str; 8] = [
    "Begin Loop",
    "Loop Until",
    "If",
    "Else If",
    "Else",
    "End If",
    "Expression",
    "String Builder",
];
const LIQUID: [&str; 3] = ["Aspirate", "Dispense", "Mix"];
/// The offsets that pick a quadrant, as literals or variables.
const QUADRANT: [&str; 2] = ["rowOffset", "columnOffset"];

fn verb(step: &Step) -> String {
    base(&step.command_name().unwrap_or_default()).to_string()
}

#[then(
    regex = r#"^no loop, If or assignment that only stepped the quadrants is left in the method installed on "([^"]+)"$"#
)]
fn no_stepping(world: &mut LynxerWorld, name: String) {
    for (from, method) in installed(world, &name) {
        let left = method.steps().iter().map(verb);
        let left: Vec<String> = left.filter(|v| STEPPING.contains(&v.as_str())).collect();
        assert!(left.is_empty(), "{from}: {left:?}");
        for step in method
            .steps()
            .iter()
            .filter(|s| LIQUID.contains(&verb(s).as_str()))
        {
            let offsets = params(step).into_iter();
            let set: Vec<_> = offsets
                .filter(|(key, value)| {
                    QUADRANT.iter().any(|axis| key.starts_with(axis)) && !value.is_empty()
                })
                .collect();
            assert!(set.is_empty(), "{from}: {} {set:?}", verb(step));
        }
    }
}

/// Rewrite the top method of the workspace `name`.
fn edit(world: &LynxerWorld, name: &str, change: impl FnOnce(&mut Vec<Step>)) {
    let dir = workspace(world, name);
    let path = dir.join("Methods").join(top_method(&dir));
    let mut method: MM4Method = read(&path);
    change(method.steps_mut());
    std::fs::write(&path, format!("\u{feff}{}", method.to_xml_string())).expect("write method");
}

fn set(step: &mut Step, key: &str, value: &str) {
    let items = step.properties.parameters.iter_mut();
    for item in items.flat_map(|p| &mut p.items.items) {
        if item.simple[0].value == key {
            item.simple[1].value = value.to_string();
        }
    }
}

/// The index of the `n`th step (from 0) whose verb is `name`.
fn nth(steps: &[Step], name: &str, n: usize) -> usize {
    let found = (0..steps.len()).filter(|i| verb(&steps[*i]) == name);
    { found }.nth(n).unwrap_or_else(|| panic!("no {name} {n}"))
}

#[given(regex = r#"^the method of "([^"]+)" stamps only three quadrants$"#)]
fn three(world: &mut LynxerWorld, name: String) {
    edit(world, &name, |steps| {
        let (load, eject) = (nth(steps, "Load Tips", 3), nth(steps, "Eject Tips", 3));
        steps.drain(load..=eject);
    });
}

#[given(
    regex = r#"^the method of "([^"]+)" moves (\d+) uL in three quadrants and (\d+) in the fourth$"#
)]
fn uneven(world: &mut LynxerWorld, name: String, most: String, last: String) {
    edit(world, &name, |steps| {
        let fourth = nth(steps, "Load Tips", 3);
        for (n, step) in steps.iter_mut().enumerate() {
            if LIQUID.contains(&verb(step).as_str()) {
                set(step, "A01.volume", if n > fourth { &last } else { &most });
            }
        }
    });
}

#[given(regex = r#"^the method of "([^"]+)" moves (\d+) uL per channel in one transfer$"#)]
fn large(world: &mut LynxerWorld, name: String, volume: String) {
    edit(world, &name, |steps| {
        let liquid = |s: &&mut Step| LIQUID.contains(&verb(s).as_str());
        for step in steps.iter_mut().filter(liquid) {
            // Every channel alike: a VVP96 step lists each.
            let items = step.properties.parameters.iter_mut();
            for item in items.flat_map(|p| &mut p.items.items) {
                if item.simple[0].value.ends_with(".volume") {
                    item.simple[1].value = volume.clone();
                }
            }
        }
    });
}

/// A User Input asks for the row offset before the first tip cycle, and
/// every liquid step reads its row offset from what was typed.
#[given(regex = r#"^the method of "([^"]+)" reads its offsets from a User Input$"#)]
fn asked(world: &mut LynxerWorld, name: String) {
    edit(world, &name, |steps| {
        for step in steps.iter_mut() {
            let liquid = LIQUID.contains(&verb(step).as_str());
            let items = step.properties.parameters.iter_mut();
            for item in items.flat_map(|p| &mut p.items.items).filter(|_| liquid) {
                if item.simple[0].value == "rowOffset" {
                    item.simple[0].value = "rowOffsetVariable".to_string();
                    item.simple[1].value = "asked.row".to_string();
                    item.simple[1].param_type = Some("System.String, mscorlib".to_string());
                }
            }
        }
        let first = nth(steps, "Load Tips", 0);
        let mut input = catalog_step(&steps[first], "User Input");
        set(&mut input, "VariableName", "asked.row");
        steps.insert(first, input);
    });
}

/// The bundle with `format = 1` and no record of passes, as a lynxer
/// before manifest format 2 wrote it.
fn downgrade(bundle: &std::path::Path) {
    let file = std::fs::File::open(bundle).expect("the bundle");
    let mut zip = zip::ZipArchive::new(file).expect("a zip");
    let mut out = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    for n in 0..zip.len() {
        let mut entry = zip.by_index(n).expect("an entry");
        let mut bytes = Vec::new();
        entry.read_to_end(&mut bytes).expect("read entry");
        if entry.name().ends_with("manifest.toml") {
            let text = String::from_utf8(bytes).expect("utf-8");
            let mut manifest: toml::Table = text.parse().expect("manifest.toml is TOML");
            assert!(manifest.remove("passes").is_some(), "no passes to remove");
            manifest.insert("format".to_string(), toml::Value::Integer(1));
            bytes = toml::to_string(&manifest).expect("toml").into_bytes();
        }
        let plain = zip::write::SimpleFileOptions::default();
        out.start_file(entry.name(), plain).expect("start entry");
        out.write_all(&bytes).expect("write entry");
    }
    let bytes = out.finish().expect("finish zip").into_inner();
    std::fs::write(bundle, bytes).expect("write bundle");
}

#[given("a bundle of a quadrant stamp whose manifest is format 1")]
fn old_bundle(world: &mut LynxerWorld) {
    let with = "runnable,template=stamp,plates=384,tools=96SV,sibling-tools=384SV";
    let mock = format!("mock --seed 81 --instruments 2 --methods 1 --with {with} --out ~/pair");
    lynxer(world, &mock, "");
    assert!(world.output().status.success(), "{:?}", world.output());
    let source = workspace(world, "MK100");
    let method = top_method(&source);
    let (bytes, _) = lynxer::export::export(&source, &method).expect("export");
    let bundle = world.home().join("bundle.bdl");
    std::fs::write(&bundle, bytes).expect("write bundle");
    downgrade(&bundle);
}

#[when("I import it into a workspace that carries only 384SV")]
fn import_old(world: &mut LynxerWorld) {
    let dest = workspace(world, "MK200");
    let import = format!(
        "import --bundle ~/bundle.bdl --instrument {} --yes",
        dest.display()
    );
    lynxer(world, &import, "");
}

/// Each transfer of the installed top-level method (the one the Given
/// edits) runs as passes of `pass` uL a channel, after a split note.
#[then(
    regex = r#"^every Aspirate installed on "([^"]+)" moves (\d+) uL per channel, in passes after a Comment starting "([^"]+)"$"#
)]
fn passes(world: &mut LynxerWorld, name: String, pass: String, note: String) {
    let mut seen = false;
    let top = |from: &String| !from.trim_start_matches("Methods/").contains('/');
    for (from, method) in installed(world, &name).into_iter().filter(|(f, _)| top(f)) {
        let steps = method.steps();
        let verb = |s: &Step| base(&s.command_name().unwrap_or_default()).to_string();
        for (n, step) in steps
            .iter()
            .enumerate()
            .filter(|(_, s)| verb(s) == "Aspirate")
        {
            seen = true;
            let moved = step.get_parameter("A01.volume").unwrap_or_default();
            assert_eq!(moved, pass, "{from} step {n}");
            let back = steps[..n]
                .iter()
                .rev()
                .find(|s| verb(s) != "Aspirate" && verb(s) != "Dispense");
            let text = back
                .and_then(|s| s.get_parameter("Comment"))
                .unwrap_or_default();
            assert!(text.starts_with(&note), "{from} step {n}: {text}");
        }
    }
    assert!(seen, "no Aspirate installed on {name}");
}
