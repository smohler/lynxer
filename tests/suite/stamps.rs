//! `lynxer mock --with plates=..,quadrants=..` (tests/features/tool/mock.feature):
//! every head, labware and way of writing the passes generates a workspace
//! that loads, with the tip cycles the shape promises.
use lynxer::mock::run::{run, Args};
use lynxer::model::method::MM4Method;
use lynxer::model::traits::MM4File;
use lynxer::model::workspace::variables::WorkspaceVariables;
use lynxer::model::zip::ZipLoader;
use std::path::Path;

fn mock(out: &Path, with: String) {
    let args = Args {
        seed: 31,
        instruments: 1,
        methods: 1,
        out: out.to_path_buf(),
        zip: false,
        with: vec![with],
        cover: false,
        seed_name: false,
        fleet: false,
    };
    run(&args).unwrap();
}

fn count(method: &MM4Method, name: &str) -> usize {
    let named =
        |s: &&lynxer::model::method::Step| s.command_name().is_some_and(|n| n.starts_with(name));
    method.steps().iter().filter(named).count()
}

/// (Load Tips in the stamp, Load Tips in its pass method if it has one).
fn loads(out: &Path, head: &str) -> (usize, Option<usize>) {
    let methods = out.join("MK100/Methods");
    let stamp = MM4Method::from_file(methods.join(format!("Stamp {head} 01.met"))).unwrap();
    let pass = methods.join(format!("Quadrants/Stamp {head} 01 Pass.met"));
    let pass = pass.is_file().then(|| MM4Method::from_file(&pass).unwrap());
    (
        count(&stamp, "Load Tips("),
        pass.map(|p| count(&p, "Load Tips(")),
    )
}

#[test]
fn every_shape_generates_and_loads() {
    for head in ["96SV", "VVP96", "384SV", "24SV"] {
        for (written, wide) in [
            ("one-after-other", (4, None)),
            ("looped", (1, None)),
            ("loop-around-sub", (0, Some(1))),
        ] {
            for flags in ["runnable,", "", "runnable,references,dual-worktable,"] {
                let out = tempfile::tempdir().unwrap();
                let with = format!(
                    "{flags}template=stamp,plates=reservoir-to-384,quadrants={written},tools={head}"
                );
                mock(out.path(), with.clone());
                let mut loader = ZipLoader::new(out.path().join("MK100")).unwrap();
                loader.load_instrument().unwrap();
                // Only a 96-channel head needs quadrants; the others stamp once.
                let want = if head.contains("96") { wide } else { (1, None) };
                assert_eq!(loads(out.path(), head), want, "{with}");
            }
        }
    }
}

#[test]
fn a_stamp_defines_its_plates_on_a_deck_with_room() {
    let out = tempfile::tempdir().unwrap();
    mock(
        out.path(),
        "template=stamp,plates=reservoir-to-384,tools=96SV,locations=2".to_string(),
    );
    let mut loader = ZipLoader::new(out.path().join("MK100")).unwrap();
    let data = loader.load_instrument().unwrap();
    let wells: Vec<u32> = data
        .plates
        .plates
        .iter()
        .flatten()
        .map(|p| p.rows * p.cols)
        .collect();
    assert!(wells.contains(&384) && wells.contains(&1), "{wells:?}");
    let stamp = out.path().join("MK100/Methods/Stamp 96SV 01.met");
    let placed = MM4Method::from_file(stamp).unwrap().resource_maps[0]
        .stacks
        .iter()
        .filter(|s| !s.elements.is_empty())
        .count();
    assert_eq!(placed, 6, "source, destination and four tipboxes");
}

/// The value of `key` on the first step of `method` named `name`.
fn value(method: &MM4Method, name: &str, key: &str) -> String {
    let named = |s: &&lynxer::model::method::Step| s.command_name().is_some_and(|n| n == name);
    let step = method.steps().iter().find(named);
    let step = step.unwrap_or_else(|| panic!("no {name}"));
    let items = &step.properties.parameters.as_ref().unwrap().items.items;
    let item = items.iter().find(|i| i.simple[0].value == key);
    item.unwrap_or_else(|| panic!("{name}: no {key}")).simple[1]
        .value
        .clone()
}

/// Opened by itself the pass must have something to read: the offsets and
/// the tipbox its caller steps are workspace variables holding quadrant one.
#[test]
fn a_pass_method_reads_only_variables_the_workspace_defines() {
    for head in ["96SV", "VVP96"] {
        let out = tempfile::tempdir().unwrap();
        let with = "runnable,template=stamp,plates=384,quadrants=loop-around-sub";
        mock(out.path(), format!("{with},tools={head}"));
        let inst = out.path().join("MK100");
        let table = WorkspaceVariables::from_file(inst.join("WorkspaceVariables.config")).unwrap();
        let held = |var: &str| {
            let found = table.variables.variable.iter().find(|v| v.name == var);
            found.unwrap_or_else(|| panic!("{head}: {var} is not a workspace variable"))
        };
        let pass = inst.join(format!("Methods/Quadrants/Stamp {head} 01 Pass.met"));
        let pass = MM4Method::from_file(pass).unwrap();
        let read = |name: &str, key: &str| value(&pass, &format!("{name}({head})"), key);
        assert_eq!(held(&read("Dispense", "rowOffsetVariable")).value, "0");
        assert_eq!(held(&read("Dispense", "columnOffsetVariable")).value, "0");
        let tips = &held(&read("Load Tips", "plateVariable")).value;
        let stacks = pass.resource_maps.iter().flat_map(|m| &m.stacks);
        let mut boxes = stacks
            .flat_map(|s| &s.elements)
            .filter(|e| e.category == "Tipbox");
        assert!(
            boxes.any(|e| &e.name == tips),
            "{head}: {tips} is no tipbox"
        );
    }
}
