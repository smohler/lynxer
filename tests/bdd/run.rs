//! Running the lynxer binary and checking its exit status and output.
use crate::LynxerWorld;
use cucumber::{given, then, when};
use std::io::Write;
use std::process::{Command, Stdio};

#[given(regex = r#"^I have run "lynxer (.*)"$"#)]
#[when(regex = r#"^I run "lynxer (.*)"$"#)]
fn run_lynxer(world: &mut LynxerWorld, args: String) {
    lynxer(world, &args, "");
}

/// Run lynxer with `args` (`~/` paths under the home), feeding it `stdin`.
pub fn lynxer(world: &mut LynxerWorld, args: &str, stdin: &str) {
    let args: Vec<String> = words(args)
        .iter()
        .map(|a| world.path(a).to_string_lossy().to_string())
        .collect();
    let mut child = Command::new(env!("CARGO_BIN_EXE_lynxer"))
        .args(&args)
        .env("HOME", world.home())
        .env(
            "LYNX_CONFIG_PATH",
            world.home().join(".config/lynx/config.ini"),
        )
        .current_dir(world.home())
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("run lynxer");
    // A closed pipe only means lynxer read all it wanted.
    let _ = child
        .stdin
        .take()
        .expect("stdin")
        .write_all(stdin.as_bytes());
    world.output = Some(child.wait_with_output().expect("lynxer output"));
}

/// Split on whitespace, keeping `'quoted words'` together without the quotes.
fn words(args: &str) -> Vec<String> {
    let mut out = Vec::new();
    for (i, part) in args.split('\'').enumerate() {
        match i % 2 {
            1 => out.push(part.to_string()),
            _ => out.extend(part.split_whitespace().map(str::to_string)),
        }
    }
    out
}

#[then(regex = r"^the exit status is (\d+)$")]
fn exit_status(world: &mut LynxerWorld, code: i32) {
    let output = world.output();
    assert_eq!(
        output.status.code(),
        Some(code),
        "stdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}

#[then(regex = r#"^stdout contains a coverage table with no "missing" row$"#)]
fn coverage_complete(world: &mut LynxerWorld) {
    let stdout = String::from_utf8_lossy(&world.output().stdout);
    assert!(
        stdout.contains("coverage ("),
        "no coverage table:\n{stdout}"
    );
    assert!(
        !stdout.lines().any(|l| l.contains("missing")),
        "missing rows:\n{stdout}"
    );
}

#[then(regex = r#"^stdout contains "([^"]*)"$"#)]
fn stdout_contains(world: &mut LynxerWorld, text: String) {
    let stdout = String::from_utf8_lossy(&world.output().stdout);
    assert!(stdout.contains(&text), "stdout lacks {text:?}:\n{stdout}");
}

#[then(regex = r#"^stderr contains "([^"]*)"$"#)]
fn stderr_contains(world: &mut LynxerWorld, text: String) {
    let stderr = String::from_utf8_lossy(&world.output().stderr);
    assert!(stderr.contains(&text), "stderr lacks {text:?}:\n{stderr}");
}
