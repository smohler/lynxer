//! Steps about the command catalog.
use crate::LynxerWorld;
use cucumber::then;
use lynxer::mock::catalog::{command, COMMANDS};
use std::path::PathBuf;

#[then(regex = r#"^the file "([^"]+)" lists at least (\d+) commands$"#)]
fn catalog_lists(_: &mut LynxerWorld, path: String, min: usize) {
    let source = std::fs::read_to_string(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(&path))
        .unwrap_or_else(|e| panic!("{path}: {e}"));
    assert!(
        source.contains("pub static COMMANDS"),
        "{path} is not the catalog"
    );
    assert!(COMMANDS.len() >= min, "{} commands", COMMANDS.len());
}

#[then("every catalog entry has a CommandId, a device class, and a parameter schema")]
fn catalog_entries_complete(_: &mut LynxerWorld) {
    for c in COMMANDS {
        assert!(
            uuid::Uuid::parse_str(c.id).is_ok(),
            "{}: id {:?}",
            c.name,
            c.id
        );
        assert!(!c.device.is_empty(), "{}: no device", c.name);
        for (name, p) in c.expanded_params() {
            assert!(
                !name.contains("{ch}") && !p.ty.is_empty(),
                "{}: {name} {p:?}",
                c.name
            );
        }
    }
}

#[then(regex = r#"^the catalog contains (.+)$"#)]
fn catalog_contains(_: &mut LynxerWorld, list: String) {
    for name in list.split(", ").map(|s| s.trim_matches('"')) {
        assert!(command(name).is_some(), "catalog lacks {name}");
    }
}
