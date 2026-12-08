//! `--strip`: what a lab wrote besides names, replaced so a shared
//! workspace still loads, imports and runs, without the lab's text or code.
//! - prose in a method's text parameters becomes `Note`, keeping every
//!   `#variable#` it shows (hashed);
//! - a script becomes a stub on the fleet's entry point that sets the
//!   variables the script set (literal values kept, others empty) and
//!   lists in a comment the ones it read;
//! - a data file in a lab's folder (JSON input, CSV, notes) becomes empty.
use crate::model::Mapper;

/// The (command, parameter) pairs that hold prose.
pub const PROSE: &[(&str, &str)] = &[
    ("Comment", "Comment"),
    ("Show Message", "Message"),
    ("Abort Method", "Message"),
    ("User Input", "UserPrompt"),
    ("Run Sub", "MethodLabel"),
    ("Write To Output", "Output"),
    ("Section", "Data"),
    ("End Section", "Data"),
];

/// Whether `command`'s parameter `key` holds prose.
pub fn is_prose(command: &str, key: &str) -> bool {
    PROSE.iter().any(|(c, k)| *c == command && *k == key)
}

/// `text` as neutral prose: `Note` and each `#variable#` it shows. Empty
/// stays empty, and lynxer's own notes (`lynxer:note:: ...`) stay.
pub fn prose(text: &str, map: &mut Mapper) -> String {
    if text.trim().is_empty() || text.starts_with("lynxer:") {
        return map.value(text).unwrap_or_else(|| text.to_string());
    }
    let parts: Vec<&str> = text.split('#').collect();
    let shown = parts.iter().skip(1).step_by(2).take((parts.len() - 1) / 2);
    let shown: Vec<String> = shown.map(|v| format!("#{}#", map.words(v))).collect();
    std::iter::once("Note".to_string())
        .chain(shown)
        .collect::<Vec<_>>()
        .join(" ")
}

/// A data file's stripped text: an empty JSON object for `.json`, else
/// nothing.
pub fn data(path: &str) -> String {
    match path.to_lowercase().ends_with(".json") {
        true => "{}\n".to_string(),
        false => String::new(),
    }
}

/// `code` as a stub: on the fleet's entry point when it was a script MM4
/// runs, else a comment alone.
pub fn script(code: &str, map: &mut Mapper) -> String {
    let nl = if code.contains("\r\n") { "\r\n" } else { "\n" };
    let head = "// Stripped by lynx-hash: the lab's code is not shared.";
    if !code.contains("IMMScriptExecutor") {
        return format!("{head}{nl}");
    }
    let (sets, reads) = calls(code, map);
    let mut lines = vec![
        "using System;".to_string(),
        "using MethodManager.Core;".to_string(),
        "using MMScriptObjects;".to_string(),
        "using MethodManager.Interop;".to_string(),
        String::new(),
        head.to_string(),
    ];
    if !reads.is_empty() {
        lines.push(format!("// It read: {}", reads.join(", ")));
    }
    lines.push("public class MMScriptExecutor : IMMScriptExecutor".to_string());
    lines.extend(["{", "\tpublic void Execute(IMMApp app)", "\t{"].map(String::from));
    lines.extend(
        sets.iter()
            .map(|(n, v)| format!("\t\tapp.SetVariable(\"{n}\", {v});")),
    );
    lines.extend(["\t}", "}", ""].map(String::from));
    lines.join(nl)
}

/// The variables `code` sets (hashed name, value it sets when a literal,
/// else `""`) and the ones it only reads, each once, in order.
fn calls(code: &str, map: &mut Mapper) -> (Vec<(String, String)>, Vec<String>) {
    let mut sets: Vec<(String, String)> = Vec::new();
    let mut reads: Vec<String> = Vec::new();
    for (at, call) in code
        .match_indices("SetVariable(")
        .chain(code.match_indices("GetVariableValue("))
    {
        let Some((name, value)) = arguments(&code[at + call.len()..]) else {
            continue;
        };
        let name = map.value(&name).unwrap_or(name);
        match call.starts_with("Set") {
            true if !sets.iter().any(|(n, _)| *n == name) => {
                sets.push((name, literal(&value, map)))
            }
            false if !reads.contains(&name) => reads.push(name),
            _ => {}
        }
    }
    reads.retain(|r| !sets.iter().any(|(n, _)| n == r));
    (sets, reads)
}

/// The quoted first argument of a call and the raw text of its second, up
/// to the call's closing parenthesis.
fn arguments(rest: &str) -> Option<(String, String)> {
    let rest = rest.trim_start();
    let rest = rest.strip_prefix('@').unwrap_or(rest).strip_prefix('"')?;
    let (name, rest) = rest.split_once('"')?;
    let mut depth = 0;
    let end = rest.char_indices().find(|(_, c)| {
        depth += match c {
            '(' => 1,
            ')' => -1,
            _ => 0,
        };
        depth < 0
    });
    let second = rest[..end.map_or(rest.len(), |(i, _)| i)].trim_start_matches([',', ' ']);
    Some((name.to_string(), second.trim().to_string()))
}

/// `value` when it is a number or a one-word string literal (hashed if it
/// names something), else `""`.
fn literal(value: &str, map: &mut Mapper) -> String {
    if value.parse::<f64>().is_ok() || matches!(value, "true" | "false") {
        return value.to_string();
    }
    let plain = value.len() >= 2 && value.starts_with('"') && value.ends_with('"');
    let inner = &value[1.min(value.len())..value.len().saturating_sub(1)];
    match plain && !inner.contains(['"', '\\', ' ']) {
        true => format!("\"{}\"", map.value(inner).unwrap_or(inner.to_string())),
        false => "\"\"".to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{Key, Names};

    fn names() -> Names {
        let set = |s: &[&str]| s.iter().map(|v| v.to_string()).collect();
        Names {
            variables: set(&["stage.volume", "stage.ran", "stage.count"]),
            ..Names::default()
        }
    }

    #[test]
    fn prose_keeps_only_the_variables_it_shows() {
        let (names, mut key) = (names(), Key::new("pepper"));
        let mut map = Mapper {
            names: &names,
            key: &mut key,
            strip: true,
        };
        let volume = map.key.token("stage.volume");
        let said = prose("Add #STAGE.volume# uL of buffer to the plate", &mut map);
        assert_eq!(said, format!("Note #{volume}#"));
        assert_eq!(prose("Prime the lines first", &mut map), "Note");
        assert_eq!(prose("", &mut map), "");
        assert!(is_prose("Show Message", "Message") && !is_prose("Comment", "VID"));
    }

    #[test]
    fn a_script_becomes_a_stub_that_sets_what_it_set() {
        let (names, mut key) = (names(), Key::new("pepper"));
        let mut map = Mapper {
            names: &names,
            key: &mut key,
            strip: true,
        };
        let code = "using System;\r\npublic class MMScriptExecutor : IMMScriptExecutor\r\n{\r\n\tpublic void Execute(IMMApp app)\r\n\t{\r\n\t\tvar n = (int)app.GetVariableValue(\"STAGE.count\") * Secret(3);\r\n\t\tapp.SetVariable(\"STAGE.ran\", 1);\r\n\t\tapp.SetVariable(\"STAGE.volume\", n + Math.Max(2, 3));\r\n\t}\r\n}\r\n";
        let stub = script(code, &mut map);
        let (ran, volume, count) = (
            map.key.token("stage.ran"),
            map.key.token("stage.volume"),
            map.key.token("stage.count"),
        );
        assert!(
            stub.contains(&format!("app.SetVariable(\"{ran}\", 1);")),
            "{stub}"
        );
        assert!(
            stub.contains(&format!("app.SetVariable(\"{volume}\", \"\");")),
            "{stub}"
        );
        assert!(stub.contains(&format!("// It read: {count}")), "{stub}");
        assert!(stub.contains("public void Execute(IMMApp app)") && stub.contains("\r\n"));
        assert!(!stub.contains("Secret") && !stub.contains("Math"));
        let helper = script("class Program { static void Main() {} }", &mut map);
        assert!(helper.starts_with("// Stripped") && !helper.contains("Program"));
        assert_eq!(data("Worklists/plates.json"), "{}\n");
        assert_eq!(data("Scripts/x/report.csv"), "");
    }
}
