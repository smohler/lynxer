//! Phase 0: validate that every instrument fixture can be loaded in full, not
//! just its `Workspace.config` device list. A parse failure here is a real
//! data-model gap to fix, since these models were only ever validated
//! against the original 730i fixture set (LM400/LM500/LM200/LM300).

use lynxer::model::configuration::hardware::{Hardware, TipLoadingDepths};
use lynxer::model::configuration::warp3::Warp3Config;
use lynxer::model::configuration::worktable::{ToolFilter, Worktable};
use lynxer::model::traits::MM4File;
use lynxer::model::user::motion::{
    AxisSpeedCollection, GripperSpeedCollection, MotionProfileCollection,
};
use lynxer::model::user::pipette::PipetteSchemeCollection;
use lynxer::model::user::plate::Plates;
use lynxer::model::user::pressure::VVPPressureCollection;
use lynxer::model::user::tips::{TipCollection, TipboxCollection};
use lynxer::model::workspace::iolabels::IoLabels;
use lynxer::model::workspace::scripts::CustomScriptDependencies;
use lynxer::model::workspace::settings::WorkspaceSettings;
use lynxer::model::workspace::variables::WorkspaceVariables;
use lynxer::model::workspace::MM4Workspace;
use std::fmt::Debug;
use std::fs::File;
use std::io::{BufReader, Read};
use std::path::PathBuf;
use zip::ZipArchive;

const FIXTURES: [&str; 7] = [
    "instruments/LM400.zip",
    "instruments/LM500.zip",
    "instruments/LM200.zip",
    "instruments/LM300.zip",
    "instruments/LM1800.zip",
    "instruments/LM100.zip",
    "instruments/LO1000.zip",
];

type Check = fn(&str, &str, &str, &mut Vec<String>);

#[test]
fn test_full_load_all_instruments() {
    let mut failures = Vec::new();
    for fixture in FIXTURES {
        load_fixture(fixture, &mut failures);
    }
    assert!(
        failures.is_empty(),
        "Load failures:\n{}",
        failures.join("\n")
    );
}

/// Open a fixture zip and check every entry against the known type table.
fn load_fixture(relative_path: &str, failures: &mut Vec<String>) {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/data")
        .join(relative_path);
    let file = File::open(&path).unwrap_or_else(|e| panic!("open {}: {}", relative_path, e));
    let mut archive = ZipArchive::new(BufReader::new(file)).expect("valid zip archive");

    for i in 0..archive.len() {
        let mut entry = archive.by_index(i).expect("readable zip entry");
        if !entry.is_file() {
            continue;
        }
        let name = entry.name().to_string();
        let mut contents = String::new();
        if entry.read_to_string(&mut contents).is_err() {
            continue; // binary/non-UTF8 file (csv, nested zip, etc.) - not a config type
        }
        check_entry(relative_path, &name, &contents, failures);
    }
}

fn check_entry(fixture: &str, name: &str, contents: &str, failures: &mut Vec<String>) {
    dispatch(fixture, name, contents, workspace_checks(), failures);
    dispatch(fixture, name, contents, user_checks(), failures);
    dispatch(fixture, name, contents, configuration_checks(), failures);
}

fn dispatch(
    fixture: &str,
    name: &str,
    contents: &str,
    checks: &[(&str, Check)],
    failures: &mut Vec<String>,
) {
    let lower = name.to_lowercase();
    for (suffix, check) in checks {
        if lower.ends_with(suffix) {
            check(fixture, name, contents, failures);
            return;
        }
    }
}

fn workspace_checks() -> &'static [(&'static str, Check)] {
    &[
        ("workspacevariables.config", try_parse::<WorkspaceVariables>),
        ("workspaceiolabels.config", try_parse::<IoLabels>),
        ("workspacesettings.config", try_parse::<WorkspaceSettings>),
        (
            "customscriptreferences.config",
            try_parse::<CustomScriptDependencies>,
        ),
        ("workspace.config", try_parse::<MM4Workspace>),
    ]
}

fn user_checks() -> &'static [(&'static str, Check)] {
    &[
        ("user.labware.config", try_parse::<Plates>),
        ("user.wastetype.config", try_parse::<Plates>),
        (
            "user.pipettescheme.config",
            try_parse::<PipetteSchemeCollection>,
        ),
        ("user.axisspeed.config", try_parse::<AxisSpeedCollection>),
        (
            "user.gripperspeed.config",
            try_parse::<GripperSpeedCollection>,
        ),
        (
            "user.motionprofile.config",
            try_parse::<MotionProfileCollection>,
        ),
        ("user.tipboxtype.config", try_parse::<TipboxCollection>),
        ("user.tiptype.config", try_parse::<TipCollection>),
        (
            "user.vvppressure.config",
            try_parse::<VVPPressureCollection>,
        ),
    ]
}

fn configuration_checks() -> &'static [(&'static str, Check)] {
    &[
        ("lynx.config", try_parse::<Hardware>),
        ("worktable.config", try_parse::<Worktable>),
        ("toolfilter.config", try_parse::<ToolFilter>),
        ("tiploaddepthfile.txt", try_parse::<TipLoadingDepths>),
        ("multitool.xml", try_parse::<Warp3Config>),
        ("head.xml", try_parse::<Warp3Config>),
        ("axis.xml", try_parse::<Warp3Config>),
        ("barcode z.xml", try_parse::<Warp3Config>),
        ("barcode z mid.xml", try_parse::<Warp3Config>),
    ]
}

/// Attempt to parse `contents` as `T`, recording a failure message on error.
fn try_parse<T: MM4File + Debug>(
    fixture: &str,
    name: &str,
    contents: &str,
    failures: &mut Vec<String>,
) {
    if let Err(e) = T::from_str(contents) {
        failures.push(format!("{fixture}: {name}: {e}"));
    }
}
