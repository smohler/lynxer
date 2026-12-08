//! Steps about the receipt an import leaves in a workspace
//! (tests/features/import/update.feature). The oracle reads the receipt as
//! plain TOML and hashes the files itself.
use crate::run::lynxer;
use crate::LynxerWorld;
use cucumber::{given, then, when};
use sha2::{Digest, Sha256};

fn receipt(world: &LynxerWorld, workspace: &str) -> toml::Value {
    let path = world.path(workspace).join(".lynxer/receipt.toml");
    let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    text.parse().expect("receipt.toml is TOML")
}

#[then(regex = r#"^the receipt of "([^"]+)" names the source "([^"]+)" and the method "([^"]+)"$"#)]
fn names(world: &mut LynxerWorld, workspace: String, source: String, method: String) {
    let receipt = receipt(world, &workspace);
    let installs = receipt["install"].as_array().expect("install");
    assert!(
        installs.iter().any(|i| i["source"].as_str() == Some(&source)
            && i["method"].as_str() == Some(&method)),
        "{installs:?}"
    );
}

#[then(
    regex = r#"^every file the receipt of "([^"]+)" lists is on the workspace with the digest it records$"#
)]
fn digests(world: &mut LynxerWorld, workspace: String) {
    let receipt = receipt(world, &workspace);
    let mut seen = 0;
    for install in receipt["install"].as_array().expect("install") {
        for (from, landed) in install["files"].as_table().expect("files") {
            let at = world.path(&workspace).join(landed["at"].as_str().unwrap());
            let bytes = std::fs::read(&at).unwrap_or_else(|e| panic!("{from}: {e}"));
            let hex: String = Sha256::digest(&bytes)
                .iter()
                .map(|b| format!("{b:02x}"))
                .collect();
            assert_eq!(landed["digest"].as_str(), Some(hex.as_str()), "{from}");
            seen += 1;
        }
    }
    assert!(seen > 0, "the receipt lists no files");
}

#[given(regex = r#"^a step of the method "([^"]+)" is changed$"#)]
fn change_step(world: &mut LynxerWorld, method: String) {
    let path = world.path(&method);
    let text = std::fs::read_to_string(&path).unwrap();
    let (old, new) = (
        r#"name="EstimateTime" value="0""#,
        r#"name="EstimateTime" value="1""#,
    );
    assert!(text.contains(old), "{method} has no step to change");
    std::fs::write(&path, text.replacen(old, new, 1)).unwrap();
}

#[given(regex = r#"^the file "([^"]+)" is edited by hand$"#)]
fn edit_by_hand(world: &mut LynxerWorld, file: String) {
    let path = world.path(&file);
    let mut bytes = std::fs::read(&path).unwrap();
    bytes.extend_from_slice(b"\r\n");
    std::fs::write(&path, bytes).unwrap();
}

#[then(regex = r#"^there is no file "([^"]+)"$"#)]
fn no_file(world: &mut LynxerWorld, file: String) {
    assert!(!world.path(&file).exists(), "{file} exists");
}

#[given(regex = r#"^in "([^"]+)" the "([^"]+)" of "([^"]+)" changes from "([^"]+)" to "([^"]+)"$"#)]
fn change_field(
    world: &mut LynxerWorld,
    file: String,
    field: String,
    name: String,
    old: String,
    new: String,
) {
    let path = world.path(&file);
    let text = std::fs::read_to_string(&path).unwrap();
    let record = text.find(&format!("<Name>{name}</Name>"));
    let record = record.unwrap_or_else(|| panic!("no {name} in {file}"));
    let (before, after) = (
        format!("<{field}>{old}</{field}>"),
        format!("<{field}>{new}</{field}>"),
    );
    let at = text[record..].find(&before);
    let at = record + at.unwrap_or_else(|| panic!("{name} has no {before} in {file}"));
    let changed = format!("{}{after}{}", &text[..at], &text[at + before.len()..]);
    std::fs::write(&path, changed).unwrap();
}

#[then(regex = r#"^the file "([^"]+)" does not contain "([^"]+)"$"#)]
fn lacks(world: &mut LynxerWorld, file: String, text: String) {
    let held = std::fs::read_to_string(world.path(&file)).unwrap();
    assert!(!held.contains(&text), "{file} contains {text}");
}

#[given(regex = r#"^the method "([^"]+)" stops running "([^"]+)"$"#)]
fn stop_running(world: &mut LynxerWorld, method: String, sub: String) {
    let path = world.path(&method);
    let text = std::fs::read_to_string(&path).unwrap();
    let call = format!(r#"value="{sub}""#);
    assert!(text.contains(&call), "{method} does not run {sub}");
    std::fs::write(&path, text.replace(&call, r#"value="""#)).unwrap();
}

#[when(
    regex = r#"^I import "([^"]+)" into "([^"]+)" confirming every prompt and answering "([^"]+)" to the last$"#
)]
fn import_last(world: &mut LynxerWorld, bundle: String, into: String, last: String) {
    let args = format!("import --bundle {bundle} --instrument {into}");
    lynxer(world, &format!("{args} --dry-run"), "");
    let stdout = String::from_utf8_lossy(&world.output().stdout).to_string();
    let prompts = stdout.lines().filter(|l| l.starts_with("? ")).count();
    assert!(prompts > 0, "no prompts:\n{stdout}");
    let answers = format!("{}{last}\n", "y\n".repeat(prompts - 1));
    lynxer(world, &args, &answers);
}

/// The `Placed` notes of a dry-run import of `bundle` into `into`.
fn placed(world: &mut LynxerWorld, bundle: &str, into: &str) -> std::collections::BTreeSet<String> {
    let args = format!("import --bundle {bundle} --instrument {into} --dry-run");
    lynxer(world, &args, "");
    let stdout = String::from_utf8_lossy(&world.output().stdout).to_string();
    let lines = stdout.lines().map(str::trim);
    lines
        .filter(|l| l.starts_with("Placed "))
        .map(str::to_string)
        .collect()
}

#[then(regex = r#"^every nest "([^"]+)" moves on "([^"]+)" goes where "([^"]+)" put it$"#)]
fn nests_stay(world: &mut LynxerWorld, newer: String, into: String, older: String) {
    let before = placed(world, &older, &into);
    let now = placed(world, &newer, &into);
    assert!(!now.is_empty(), "the newer bundle moves no nest");
    let moved: Vec<&String> = now.difference(&before).collect();
    assert!(moved.is_empty(), "placed elsewhere: {moved:?}");
}
