//! Steps about the deck room four quadrant tipboxes need
//! (tests/features/import/heads.feature, "No tipbox the destination tool
//! can load, or no nest for it, blocks").
use crate::bundles::{load, unpack, workspace};
use crate::heads::read;
use crate::installs::top_method;
use crate::LynxerWorld;
use cucumber::given;
use lynxer::model::configuration::worktable::WorktableKind;
use lynxer::model::method::Step;
use std::path::Path;

/// Leave the deck `keep` nests, the waste and the export stamp.
fn shrink(file: &Path, keep: usize) {
    let text = std::fs::read_to_string(file).expect("a worktable");
    let (mut kept, mut left) = (String::new(), keep);
    for (n, record) in text.split("<MMLocation>").enumerate() {
        let nest = n > 0 && record.contains("<IsWaste>false") && !record.contains("SOURCETAG");
        if nest && left == 0 {
            // Keep what follows the record: the closing tags after the last.
            let after = record.split("</MMLocation>").nth(1).unwrap_or_default();
            kept.push_str(after.trim_start());
            continue;
        }
        left -= usize::from(nest);
        kept.push_str(if n > 0 { "<MMLocation>" } else { "" });
        kept.push_str(record);
    }
    std::fs::write(file, kept).expect("write worktable");
}

/// The nests of the Left worktable the bundle `bytes` asks for, as exported.
fn asked(world: &LynxerWorld, bytes: &[u8]) -> usize {
    std::fs::write(world.home().join("room.bdl"), bytes).expect("write bundle");
    let data = load(&unpack(world, "~/room.bdl"));
    let deck = data.worktable(WorktableKind::Left).expect("a Left deck");
    let marker = |name: &str| name.starts_with("WORKTABLESOURCETAG");
    let nests = deck.locations().iter();
    nests.filter(|l| !l.is_waste && !marker(&l.name)).count()
}

/// The source's method calls no other and lists only the nests it puts
/// labware on, so its tipbox nest becomes four new ones. The deck keeps
/// room for the bundle as it is exported, and two nests fewer than the
/// import places once the tip cycle has its three more tipboxes.
#[given(regex = r#"^"([^"]+)" has two nests fewer than the four tipboxes need$"#)]
fn cramped(world: &mut LynxerWorld, name: String) {
    let dir = workspace(world, &name);
    let source = dir.parent().expect("the pair").join("MK100");
    let path = source.join("Methods").join(top_method(&source));
    let mut method = read(&path);
    let maps = method.resource_maps.iter_mut();
    maps.for_each(|m| m.stacks.retain(|s| !s.elements.is_empty()));
    let calls = |s: &Step| s.command_name().as_deref() == Some("Run Sub");
    method.steps_mut().retain(|s| !calls(s));
    std::fs::write(&path, format!("\u{feff}{}", method.to_xml_string())).expect("write method");
    let (bytes, _) = lynxer::export::export(&source, &top_method(&source)).expect("export");
    let own = asked(world, &bytes);
    let bundle = world.home().join("room.bdl");
    let install = lynxer::import::bundle::plan(&bundle, &dir).expect("plan");
    assert_eq!(install.blocking, Vec::<String>::new());
    std::fs::remove_file(&bundle).expect("remove bundle");
    let keep = install.nests.len() - 2;
    assert!(
        own <= keep,
        "the bundle's own {own} nests fit a deck of {keep}"
    );
    shrink(&dir.join("Configuration/Lynx.Left.Worktable.config"), keep);
}
