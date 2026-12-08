//! Two checks of the output. `leaks` reads it again the way the input was
//! read: every name a lab could have chosen must now be a replacement the
//! key made, or the vendor's. `traces` does not trust that reading: it
//! looks for each original name anywhere in the output's text and paths.
use crate::model::{Key, Names, Tree};
use crate::value::wordy;
use crate::{collect, script, text, xml};
use std::collections::BTreeSet;

/// The names `trees` hold that `key` did not make and the input did not
/// keep on purpose, by kind.
pub fn leaks(trees: &[Tree], key: &Key, kept: &BTreeSet<String>) -> Vec<String> {
    let found = collect::names(trees);
    let made = |part: &str| {
        part.is_empty() || key.made(part) || found.stop.contains(part) || kept.contains(part)
    };
    let mut out = Vec::new();
    for v in &found.variables {
        if !made(v) {
            out.push(format!("variable {v}"));
        }
    }
    out.extend(found.coded.iter().map(|n| format!("file {n}")));
    for (kind, set) in [("name", &found.names), ("file", &found.files)] {
        out.extend(
            set.iter()
                .filter(|n| !made(n))
                .map(|n| format!("{kind} {n}")),
        );
    }
    out
}

/// Each of `names` (the input's) still found in `trees`: as a run of name
/// characters, or, for a name with spaces, as text.
pub fn traces(trees: &[Tree], names: &Names) -> Vec<String> {
    let mut words = BTreeSet::new();
    let mut texts = Vec::new();
    for entry in trees.iter().flat_map(|t| &t.entries) {
        let low = entry.path.to_lowercase();
        let vendor = |line: &&str| names.stop.contains(&line.to_lowercase());
        let said = |t: crate::model::Text| match low.rsplit_once('.').map(|p| p.1) {
            Some("cs") => script::text(&t.text),
            _ if t.text.trim_start().starts_with('<') => {
                let values = xml::values(&t.text);
                let lines = values.lines().filter(|l| !vendor(l));
                lines.collect::<Vec<_>>().join("\n")
            }
            _ => t.text,
        };
        let file = text::decode(&entry.bytes).map(|t| said(t).to_lowercase());
        for text in [Some(low), file].into_iter().flatten() {
            runs(&text, &mut words);
            texts.push(text);
        }
    }
    let sets = [&names.variables, &names.names, &names.files];
    let all = sets.into_iter().flatten();
    let found = |n: &&String| match n.contains(' ') {
        false => words.contains(n.as_str()),
        true => {
            let parts = n.split(' ').filter(|p| !p.is_empty());
            parts.clone().all(|p| words.contains(p)) && texts.iter().any(|t| standalone(t, n))
        }
    };
    all.filter(found)
        .cloned()
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect()
}

/// Whether `name` stands in `text` between characters that are not name
/// characters (`bench feed`, not `bench feeder`).
fn standalone(text: &str, name: &str) -> bool {
    let edge = |c: Option<char>| !c.is_some_and(wordy);
    text.match_indices(name).any(|(at, _)| {
        let end = at + name.len();
        edge(text[..at].chars().last()) && edge(text[end..].chars().next())
    })
}

/// Every run of name characters in `text`, also without closing dots and
/// split at `-`, as the rewrite reads them.
fn runs(text: &str, into: &mut BTreeSet<String>) {
    for run in text.split(|c: char| !wordy(c)).filter(|r| !r.is_empty()) {
        let trimmed = run.trim_end_matches('.');
        into.insert(run.to_string());
        into.insert(trimmed.to_string());
        into.extend(trimmed.split('-').map(str::to_string));
        into.extend(trimmed.split('.').map(str::to_string));
    }
}

/// Whether `name` is letters alone, as an ordinary word is.
pub fn plain(name: &str) -> bool {
    name.chars().all(char::is_alphabetic)
}
