//! lynx-hash: a Lynx workspace with every name its lab chose (method,
//! script and folder names, variables, nests, labware, tip types, profiles)
//! replaced by a keyed hash of letters and digits, the same name the same
//! way in every input, so the copy still loads, exports, imports and runs
//! (#32). What MM4 defines stays. MM4 password files (`.brk`) are dropped.
pub mod audit;
pub mod collect;
pub mod cut;
pub mod disk;
pub mod key;
pub mod method;
pub mod model;
pub mod pattern;
pub mod script;
pub mod stop;
pub mod text;
pub mod value;
pub mod xml;

use model::{Entry, Key, Mapper, Report, Tree};

/// `trees` hashed with `key`, and what the run found.
pub fn hash(trees: &[Tree], key: &mut Key) -> (Vec<Tree>, Report) {
    let names = collect::names(trees);
    let mut report = Report {
        hashed: (names.variables.len(), names.names.len(), names.files.len()),
        kept: names.kept.iter().cloned().collect(),
        ..Report::default()
    };
    let mut map = Mapper { names: &names, key };
    let mut out = Vec::new();
    for tree in trees {
        let mut entries = Vec::new();
        for entry in &tree.entries {
            if entry.path.to_lowercase().ends_with(".brk") {
                report.dropped.push(format!("{}/{}", tree.name, entry.path));
                continue;
            }
            entries.push(one(entry, &mut map, &mut report));
        }
        out.push(Tree {
            entries,
            ..tree.clone()
        });
    }
    report.leaks = audit::leaks(&out, key, &names.kept);
    let (words, traces) = audit::traces(&out, &names)
        .into_iter()
        .partition(|n| audit::plain(n));
    (report.traces, report.words) = (traces, words);
    let clash = |(t, a, b): &(String, String, String)| format!("{a} and {b} both hash to {t}");
    report.clashes = key.clashes.iter().map(clash).collect();
    (out, report)
}

/// One file renamed and rewritten by what it is.
fn one(entry: &Entry, map: &mut Mapper, report: &mut Report) -> Entry {
    let code = entry
        .path
        .to_lowercase()
        .split('/')
        .any(|p| p == "methods" || p == "scripts");
    let path = map.entry(&entry.path, code);
    let Some(file) = text::decode(&entry.bytes) else {
        return Entry {
            path,
            bytes: entry.bytes.clone(),
        };
    };
    let low = entry.path.to_lowercase();
    let new = if low.ends_with(".met") {
        match method::parse(&file.text) {
            Some(mut m) => {
                method::rewrite(&mut m, map);
                m.to_xml_string()
            }
            None => {
                report.unread.push(entry.path.clone());
                file.text
            }
        }
    } else if low.ends_with(".cs") {
        script::rewrite(&file.text, map)
    } else if file.text.trim_start().starts_with('<') {
        xml::rewrite(&file.text, map)
    } else {
        map.words(&file.text)
    };
    let bytes = text::encode(&new, file.encoding);
    Entry { path, bytes }
}
