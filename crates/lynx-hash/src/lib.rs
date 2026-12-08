//! lynx-hash: a Lynx workspace with every name its lab chose (method,
//! script and folder names, variables, nests, labware, tip types, profiles)
//! replaced by a keyed hash of letters and digits, the same name the same
//! way in every input, so the copy still loads, exports, imports and runs
//! (#32). What MM4 defines stays. MM4 password files (`.brk`) are dropped.
//! `--strip` also replaces the lab's code, prose and data files (#34).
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
pub mod strip;
pub mod text;
pub mod value;
pub mod xml;

use model::{Entry, Key, Mapper, Report, Tree};

/// `trees` hashed with `key`, and what the run found.
pub fn hash(trees: &[Tree], key: &mut Key, strip: bool) -> (Vec<Tree>, Report) {
    let names = collect::names(trees);
    let mut report = Report {
        hashed: (names.variables.len(), names.names.len(), names.files.len()),
        kept: names.kept.iter().cloned().collect(),
        ..Report::default()
    };
    let mut map = Mapper {
        names: &names,
        key,
        strip,
    };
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
    let low = entry.path.to_lowercase();
    let folders: Vec<&str> = low.split('/').collect();
    let code = folders.iter().any(|p| *p == "methods" || *p == "scripts");
    let path = map.entry(&entry.path, code);
    let Some(file) = text::decode(&entry.bytes) else {
        return Entry {
            path,
            bytes: entry.bytes.clone(),
        };
    };
    // A file in a folder the lab made (under Methods/ or Scripts/, or one
    // like Worklists/) is the lab's data.
    let folders = &folders[..folders.len() - 1];
    let lab = code || folders.iter().any(|f| map.names.files.contains(*f));
    let new = match rewrite(&low, &file.text, map, lab) {
        Some(new) => new,
        None => {
            report.unread.push(entry.path.clone());
            file.text
        }
    };
    let bytes = text::encode(&new, file.encoding);
    Entry { path, bytes }
}

/// `text` (of the file at `low`) rewritten by what the file is; `None` for
/// a method lynxer cannot read.
fn rewrite(low: &str, text: &str, map: &mut Mapper, lab: bool) -> Option<String> {
    Some(if low.ends_with(".met") {
        let mut m = method::parse(text)?;
        method::rewrite(&mut m, map);
        m.to_xml_string()
    } else if low.ends_with(".cs") && map.strip {
        strip::script(text, map)
    } else if low.ends_with(".cs") {
        script::rewrite(text, map)
    } else if text.trim_start().starts_with('<') {
        xml::rewrite(text, map)
    } else if map.strip && lab {
        strip::data(low)
    } else {
        map.words(text)
    })
}
