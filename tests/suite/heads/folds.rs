//! Quadrant passes of a 96-channel head folding into one 384SV cycle
//! (tests/features/import/heads.feature, "Quadrants" and "Volumes"): the
//! three ways a method writes its passes, the stamps that are not one
//! whole 384 stamp, and a 384SV stamp taken down to 96SV and back.
use super::quadrants::{cycles, held, name, nest, value};
use super::tips::wrote;
use super::{edit, planned, stamped};
use lynxer::export::export;
use lynxer::import::bundle::{apply, plan};
use lynxer::model::install::{Decision, Install};
use lynxer::model::method::{MM4Method, Step};
use std::path::Path;

const STEPPING: [&str; 6] = [
    "Begin Loop",
    "Loop Until",
    "If",
    "End If",
    "Expression",
    "String Builder",
];

/// A quadrant stamp of `from` written `how`, and a sibling with a 384SV.
fn quadrants(how: &str, from: &str) -> (tempfile::TempDir, std::path::PathBuf) {
    stamped(81, &format!("plates=384,quadrants={how},"), from, "384SV")
}

/// One 384SV cycle with no offset, tips from a 384-tip box, and nothing
/// left of what stepped the quadrants.
fn folded(after: &MM4Method, what: &str) {
    let names: Vec<String> = after.steps().iter().map(name).collect();
    let left = names.iter().filter(|n| STEPPING.contains(&n.as_str()));
    assert_eq!(left.count(), 0, "{what}: {names:?}");
    let old = names
        .iter()
        .filter(|n| n.ends_with("SV)") || n.ends_with("96)"));
    let old: Vec<_> = old.filter(|n| !n.ends_with("(384SV)")).collect();
    assert!(old.is_empty(), "{what}: {old:?}");
    let passes = cycles(after);
    assert_eq!(passes.len(), 1, "{what}: {names:?}");
    let (tips, liquid) = &passes[0];
    assert!(nest(after, tips).1.contains("-384-"), "{what}: {tips}");
    assert!(liquid.len() >= 2, "{what}: {liquid:?}");
    for step in after.steps().iter().filter(|s| name(s).contains('(')) {
        let offsets = held(step).into_iter();
        let set = offsets.filter(|(k, v)| k.contains("Offset") && !v.is_empty());
        let set: Vec<_> = set.filter(|(k, _)| !k.starts_with(['x', 'y'])).collect();
        assert_eq!(set, Vec::new(), "{what}: {}", name(step));
    }
    let back = MM4Method::from_str(after.to_xml_string()).unwrap();
    assert_eq!(&back, after, "{what}");
}

/// The tipboxes a method still places.
fn tipboxes(method: &MM4Method) -> usize {
    let stacks = method.resource_maps.iter().flat_map(|m| &m.stacks);
    let elems = stacks.flat_map(|s| &s.elements);
    elems.filter(|e| e.category == "Tipbox").count()
}

#[test]
fn passes_written_out_or_looped_fold_into_one_cycle() {
    for (how, from) in [
        ("one-after-other", "96SV"),
        ("one-after-other", "VVP96"),
        ("looped", "96SV"),
        ("looped", "VVP96"),
    ] {
        let what = format!("{from} {how}");
        let (out, method) = quadrants(how, from);
        let before = MM4Method::from_file(&method).unwrap();
        let install = planned(&out, &method);
        assert_eq!(install.blocking, Vec::<String>::new(), "{what}");
        let after = wrote(&install, &format!("Stamp {from} 01.met"));
        folded(&after, &what);
        assert_eq!(tipboxes(&before), tipboxes(&after) + 3, "{what}");
        let opening = value(&after.steps()[0], "Comment").unwrap();
        let start = format!("lynxer:revalidate:: {from} steps rewritten for 384SV");
        assert!(opening.starts_with(&start), "{what}: {opening}");
        let asked = install.decisions.iter().map(|d| d.prompt());
        let asked: Vec<_> = asked.filter(|p| p.starts_with("Translate")).collect();
        assert_eq!(asked.len(), 1, "{what}: {asked:?}");
    }
}

#[test]
fn a_loop_around_a_run_sub_goes_and_the_sub_is_one_cycle() {
    for from in ["96SV", "VVP96"] {
        let (out, method) = quadrants("loop-around-sub", from);
        let install = planned(&out, &method);
        assert_eq!(install.blocking, Vec::<String>::new(), "{from}");
        let caller = wrote(&install, &format!("Stamp {from} 01.met"));
        let names: Vec<String> = caller.steps().iter().map(name).collect();
        let left = names.iter().filter(|n| STEPPING.contains(&n.as_str()));
        assert_eq!(left.count(), 0, "{from}: {names:?}");
        let calls = caller.steps().iter().filter(|s| {
            let file = value(s, "Filename").unwrap_or_default();
            name(s) == "Run Sub" && file.starts_with("Quadrants")
        });
        assert_eq!(calls.count(), 1, "{from}: {names:?}");
        assert_eq!(names[..2], ["Comment", "Show Message"], "{from}");
        folded(&wrote(&install, &format!("Stamp {from} 01 Pass.met")), from);
        // The variables that only stepped the quadrants are not installed.
        let stepped = install.decisions.iter().map(|d| d.prompt());
        let stepped: Vec<_> = stepped.filter(|p| p.contains("variable 'MK.")).collect();
        assert_eq!(stepped, Vec::<&String>::new(), "{from}");
    }
}

/// The record answers for where a pass lands and what it moves; anything
/// else the passes say differently is kept from the first, and told.
#[test]
fn passes_that_say_other_things_fold_with_a_note() {
    let (out, method) = quadrants("one-after-other", "96SV");
    edit(&method, |steps| {
        let last = steps.iter().rposition(|s| name(s) == "Load Tips(96SV)");
        super::set(&mut steps[last.unwrap()], "loadZForceFraction", "0.9");
    });
    let install = planned(&out, &method);
    assert_eq!(install.blocking, Vec::<String>::new());
    let told = install
        .notes
        .iter()
        .filter(|n| n.contains("quadrant passes differ in"));
    let told: Vec<_> = told
        .filter(|n| n.starts_with("Stamp 96SV 01.met step"))
        .collect();
    assert_eq!(told.len(), 1, "{:?}", install.notes);
    assert!(told[0].contains("loadZForceFraction"), "{told:?}");
}

/// (command without its head, plate, first-channel volume) of every
/// Aspirate, Dispense and Mix.
fn liquid(method: &MM4Method) -> Vec<(String, String, Option<String>)> {
    let steps = method.steps().iter();
    let verb = |s: &Step| name(s).split('(').next().unwrap().to_string();
    let liquid = steps.filter(|s| ["Aspirate", "Dispense", "Mix"].contains(&verb(s).as_str()));
    liquid
        .map(|s| {
            let volume = value(s, "A01.volume").filter(|v| !v.is_empty());
            (verb(s), value(s, "plate").unwrap_or_default(), volume)
        })
        .collect()
}

/// Apply every edit the import confirms by default; the methods written.
fn install(dest: &Path, install: &Install) -> Vec<std::path::PathBuf> {
    let edits = install.decisions.iter().flat_map(|d| match d {
        Decision::Confirm { edits, .. } => edits.clone(),
        _ => Vec::new(),
    });
    let edits: Vec<_> = edits.collect();
    let written = apply(dest, &edits).unwrap();
    let met = |p: &std::path::PathBuf| p.extension().is_some_and(|e| e == "met");
    written.into_iter().filter(met).collect()
}

#[test]
fn a_384sv_stamp_goes_down_to_96sv_and_back_up_unchanged() {
    let (out, method) = stamped(80, "plates=384,", "384SV", "96SV");
    let (source, dest) = (out.path().join("MK100"), out.path().join("MK200"));
    let name = method.file_name().unwrap().to_string_lossy().to_string();
    let original = MM4Method::from_file(&method).unwrap();
    let down = planned(&out, &method);
    assert_eq!(down.blocking, Vec::<String>::new());
    for path in install(&dest, &down) {
        // Whoever revalidates the method removes the header.
        edit(&path, |steps| {
            assert_eq!(name_of(&steps[1]), "Show Message");
            steps.drain(..2);
        });
        // The destination no longer holds the methods coming back.
        let rel = path.strip_prefix(&dest).unwrap();
        std::fs::remove_file(source.join(rel)).unwrap();
    }
    let (bytes, _) = export(&dest, &name).unwrap();
    let bundle = out.path().join("back.bdl");
    std::fs::write(&bundle, bytes).unwrap();
    let up = plan(&bundle, &source).unwrap();
    assert_eq!(up.blocking, Vec::<String>::new());
    let back = wrote(&up, &name);
    assert_eq!(liquid(&back), liquid(&original));
    assert_eq!(cycles(&back).len(), cycles(&original).len());
    let names = |m: &MM4Method| -> Vec<String> {
        let heads = m.steps().iter().map(name_of);
        heads.filter(|n| n.ends_with("(384SV)")).collect()
    };
    assert_eq!(names(&back), names(&original));
}

fn name_of(step: &Step) -> String {
    name(step)
}
