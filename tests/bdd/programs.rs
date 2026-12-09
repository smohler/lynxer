//! Steps for tests/features/import/mir.feature: the MIR a bundle carries
//! and the one an import keeps.
use crate::bundles::workspace;
use crate::installs::top_method;
use crate::run::lynxer;
use crate::LynxerWorld;
use cucumber::{given, then};
use lynxer::model::method::MM4Method;
use std::io::{Read, Write};
use std::path::PathBuf;

/// The one `.mir` an import kept in the workspace.
pub(crate) fn kept(world: &LynxerWorld, name: &str) -> (PathBuf, lynx_mir::Program) {
    let dir = workspace(world, name).join(".lynxer/mir");
    let files: Vec<PathBuf> = walkdir::WalkDir::new(&dir)
        .into_iter()
        .flatten()
        .map(|e| e.into_path())
        .filter(|p| p.extension().is_some_and(|e| e == "mir"))
        .collect();
    let [one] = files.as_slice() else {
        panic!("{} holds {files:?}", dir.display());
    };
    let text = std::fs::read_to_string(one).unwrap();
    (
        one.clone(),
        lynx_mir::from_json(&text).expect("a MIR program"),
    )
}

fn lowered(program: &lynx_mir::Program, on: &str) {
    assert_eq!(program.version, lynx_mir::VERSION);
    assert_eq!(program.vendor, "lynx");
    assert_eq!(program.workspace, on);
    assert!(!program.ops.is_empty(), "no ops");
    assert!(!program.deck.labware.is_empty(), "no labware");
    let names: Vec<&str> = program
        .deck
        .labware
        .iter()
        .map(|l| l.name.as_str())
        .collect();
    for node in &program.ops {
        if let lynx_mir::Op::Aspirate(l) | lynx_mir::Op::Dispense(l) = &node.op {
            let named = l.labware.as_deref().is_none_or(|n| names.contains(&n));
            assert!(named, "{:?} names labware off the deck", node.at);
        }
    }
}

#[then(regex = r#"^the bundle "([^"]+)" holds the MIR of its method on "([^"]+)"$"#)]
fn bundle_mir(world: &mut LynxerWorld, bundle: String, on: String) {
    let program = carried(world, &bundle, &on);
    lowered(&program, &on);
    assert!(program.method.starts_with("Methods/"), "{}", program.method);
}

#[then(regex = r#"^"([^"]+)" keeps the MIR of its installed method on "([^"]+)"$"#)]
fn kept_mir(world: &mut LynxerWorld, name: String, on: String) {
    let (path, program) = kept(world, &name);
    lowered(&program, &on);
    let stem = path.file_stem().unwrap().to_string_lossy().to_string();
    assert!(
        program.method.contains(&stem),
        "{} for {stem}",
        program.method
    );
}

#[then(
    regex = r#"^the output names every finding the check makes of the MIR kept on "([^"]+)", at least one$"#
)]
fn findings_reported(world: &mut LynxerWorld, name: String) {
    let (_, program) = kept(world, &name);
    let findings = lynx_mir::check(&program);
    assert!(!findings.is_empty(), "the check found nothing");
    let out = String::from_utf8_lossy(&world.output().stdout).to_string();
    for f in findings {
        let line = format!("MIR {} step {}: {}", f.at.method, f.at.step, f.message);
        assert!(out.contains(&line), "missing {line}\n{out}");
    }
}

#[then(regex = r#"^checking the MIR kept on "([^"]+)" a thousand times takes under a second$"#)]
fn check_is_fast(world: &mut LynxerWorld, name: String) {
    let (_, program) = kept(world, &name);
    let start = std::time::Instant::now();
    for _ in 0..1000 {
        std::hint::black_box(lynx_mir::check(&program));
    }
    let took = start.elapsed();
    assert!(
        took.as_secs_f64() < 1.0,
        "{took:?} for {} ops",
        program.ops.len()
    );
}

/// The MIR a bundle carries.
pub(crate) fn carried(world: &LynxerWorld, bundle: &str, on: &str) -> lynx_mir::Program {
    let file = std::fs::File::open(world.path(bundle)).unwrap();
    let mut archive = zip::ZipArchive::new(file).unwrap();
    let mut text = String::new();
    let name = format!("{on}/method.mir");
    let mut entry = archive.by_name(&name).expect(&name);
    entry.read_to_string(&mut text).unwrap();
    lynx_mir::from_json(&text).expect("a MIR program")
}

#[then(regex = r#"^every top-level method of "([^"]+)" checks clean as MIR$"#)]
fn checks_clean(world: &mut LynxerWorld, name: String) {
    let dir = workspace(world, &name);
    let methods = std::fs::read_dir(dir.join("Methods")).unwrap().flatten();
    let methods = methods.map(|e| e.file_name().to_string_lossy().to_string());
    let tops = methods
        .filter(|n| n.ends_with(".met") && !n.starts_with("Load") && !n.starts_with("Unload"));
    let mut checked = 0;
    for method in tops.collect::<Vec<_>>() {
        let args = format!("export --method '{method}' --instrument {name} --out ~/clean.bdl");
        lynxer(world, &args, "");
        assert!(world.output().status.success(), "export {method} failed");
        let findings = lynx_mir::check(&carried(world, "~/clean.bdl", &name));
        assert!(findings.is_empty(), "{method}: {findings:?}");
        checked += 1;
    }
    assert!(checked > 0, "no top-level method in {name}");
}

#[given(regex = r#"^the exported method in "([^"]+)" loses its Load Tips steps$"#)]
fn without_loads(world: &mut LynxerWorld, bundle: String) {
    rewrite(world, &bundle, |method| {
        let load = |s: &lynxer::model::method::Step| {
            s.command_name().is_some_and(|c| c.starts_with("Load Tips"))
        };
        method.steps_mut().retain(|s| !load(s));
    });
}

/// Edit the top-level method of MK100 as `bundle` carries it.
pub(crate) fn rewrite(world: &LynxerWorld, bundle: &str, edit: impl Fn(&mut MM4Method)) {
    let path = world.path(bundle);
    let mut archive = zip::ZipArchive::new(std::fs::File::open(&path).unwrap()).unwrap();
    let mut writer = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    let root = format!("/{}", top_method(&workspace(world, "MK100")));
    for i in 0..archive.len() {
        let mut file = archive.by_index(i).unwrap();
        if file.is_dir() {
            continue;
        }
        let mut bytes = Vec::new();
        file.read_to_end(&mut bytes).unwrap();
        if file.name().ends_with(&root) {
            let mut method = MM4Method::from_str(String::from_utf8_lossy(&bytes)).unwrap();
            edit(&mut method);
            bytes = method.to_xml_string().into_bytes();
        }
        let options = zip::write::SimpleFileOptions::default();
        writer.start_file(file.name(), options).unwrap();
        writer.write_all(&bytes).unwrap();
    }
    std::fs::write(&path, writer.finish().unwrap().into_inner()).unwrap();
}

/// Whether some method under `dir` aspirates twice in one tip cycle with no
/// Dispense between: the templates always dispense what they take up.
fn takes_up_twice(world: &LynxerWorld, dir: &str) -> bool {
    let methods = crate::methods::methods(&world.path(dir));
    methods.iter().any(|(_, method)| {
        let names = method.steps().iter().filter_map(|s| s.command_name());
        let mut held = false;
        for name in names {
            match name.split('(').next().unwrap_or_default() {
                "Aspirate" if held => return true,
                "Aspirate" => held = true,
                "Dispense" | "Load Tips" | "Eject Tips" => held = false,
                _ => {}
            }
        }
        false
    })
}

#[then(regex = r#"^(some|no) method under "([^"]+)" aspirates twice with no Dispense between$"#)]
fn aspirates_twice(world: &mut LynxerWorld, which: String, dir: String) {
    assert_eq!(takes_up_twice(world, &dir), which == "some", "{dir}");
}
