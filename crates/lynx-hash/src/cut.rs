//! Names a method finds by part, hashed piece by piece. A pattern's text
//! (`rna_tips_` of `rna_tips_#q#`, `Fine` of `BeginsWith "Fine"`) is
//! hashed alike in the method and in every name it finds, so the method
//! still finds them: the built name `rna_tips_1` becomes the piece's
//! replacement and `1`.
//!
//! A pattern that also finds a vendor name, or one no input defines, keeps
//! its text: it stays as written in every name (`Contains "200F"` still
//! finds `DDX-96-200F` and `rna_tips_200f_1`), and the lab's text around it
//! is hashed. A name a kept pattern builds (`plate_#n#`) stays whole, as
//! does a name where pieces overlap (kept and reported).
use crate::model::{Cut, Names, Pattern, Place};
use std::collections::BTreeMap;

impl Pattern {
    /// Where this pattern stands in `name` (lowercase) as a method finds it.
    pub fn cuts(&self, name: &str) -> Vec<Cut> {
        let (len, built) = (self.text.len(), self.built);
        let cut = |start: usize| Cut {
            start,
            end: start + len,
            built,
        };
        match self.place {
            Place::Begin if name.starts_with(&self.text) => vec![cut(0)],
            Place::End if name.ends_with(&self.text) => vec![cut(name.len() - len)],
            Place::Anywhere => name
                .match_indices(&self.text)
                .map(|(at, _)| cut(at))
                .collect(),
            _ => Vec::new(),
        }
    }
}

/// Split `patterns` into the hashed and the kept, and record how each name
/// they find is cut.
pub fn settle(found: &mut Names, patterns: Vec<Pattern>) {
    let lab: Vec<String> = found.names.union(&found.files).cloned().collect();
    let outside = |p: &Pattern| {
        let mut other = found.stop.iter().chain(&found.kept);
        !p.text.is_ascii() || other.any(|n| p.holds(n))
    };
    let (mut live, mut dead): (Vec<Pattern>, Vec<Pattern>) =
        patterns.into_iter().partition(|p| !outside(p));
    loop {
        let bad: Vec<&String> = lab.iter().filter(|n| !clean(n, &live, &dead)).collect();
        let (gone, kept): (Vec<Pattern>, Vec<Pattern>) = live
            .into_iter()
            .partition(|p| bad.iter().any(|n| p.holds(n)));
        live = kept;
        if gone.is_empty() {
            break;
        }
        dead.extend(gone);
    }
    record(found, &lab, &live, &dead);
}

/// Each name a pattern finds: kept whole when a kept pattern builds it,
/// else cut where the hashed pieces stand.
fn record(found: &mut Names, lab: &[String], live: &[Pattern], dead: &[Pattern]) {
    let mut parted: BTreeMap<String, Vec<Cut>> = BTreeMap::new();
    for name in lab {
        let mut holding = live.iter().chain(dead).filter(|p| p.holds(name)).peekable();
        if holding.peek().is_none() {
            continue;
        }
        let built = holding.any(|p| p.built);
        let mut cuts: Vec<Cut> = live.iter().flat_map(|p| p.cuts(name)).collect();
        cuts.sort();
        cuts.dedup();
        let builds = dead.iter().any(|p| p.built && p.holds(name));
        if builds || !hashes(name, &cuts, built, dead) {
            found.names.remove(name);
            found.files.remove(name);
            found.kept.insert(name.clone());
            continue;
        }
        if built {
            found.built.insert(name.clone());
            found.rests.extend(gaps(name, &cuts).filter(|g| worded(g)));
        }
        parted.insert(name.clone(), cuts);
    }
    let held = |p: &&Pattern| lab.iter().any(|n| p.holds(n));
    found.pieces = live.iter().filter(held).map(|p| p.text.clone()).collect();
    found.fixed = dead.iter().filter(held).map(|p| p.text.clone()).collect();
    found.parted = parted;
}

/// Whether cutting `name` changes a letter of it: one in a piece, or (when
/// the method does not build it) anywhere, that no kept text covers
/// (`ddx-96-200f_01` with `ddx-96-200` and `200f` kept is all the vendor's).
fn hashes(name: &str, cuts: &[Cut], built: bool, dead: &[Pattern]) -> bool {
    let fixed = |at: usize| {
        let mut spans = dead.iter().flat_map(|d| name.match_indices(&d.text));
        spans.any(|(a, t)| a <= at && at < a + t.len())
    };
    let cut = |at: usize| cuts.iter().any(|c| c.start <= at && at < c.end);
    let mut letters = name.char_indices().filter(|(_, c)| c.is_alphabetic());
    letters.any(|(at, _)| !fixed(at) && (cut(at) || !built))
}

/// The stretches of `name` between its cuts, as the mapper hashes them.
pub fn gaps<'a>(name: &'a str, cuts: &'a [Cut]) -> impl Iterator<Item = String> + 'a {
    let edges = cuts.iter().flat_map(|c| [c.start, c.end]);
    let bounds: Vec<usize> = [0].into_iter().chain(edges).chain([name.len()]).collect();
    let pairs: Vec<(usize, usize)> = bounds.chunks(2).map(|p| (p[0], p[1])).collect();
    pairs.into_iter().map(move |(a, b)| name[a..b].to_string())
}

/// Whether `text` holds a word: three letters in a row.
pub fn worded(text: &str) -> bool {
    let letters = text.split(|c: char| !c.is_alphabetic());
    letters.into_iter().any(|w| w.chars().count() >= 3)
}

/// Whether the live pieces can cut `name`: it is ASCII, no two overlap, and
/// no kept pattern's text straddles one's edge.
fn clean(name: &str, live: &[Pattern], dead: &[Pattern]) -> bool {
    let mut cuts: Vec<Cut> = live.iter().flat_map(|q| q.cuts(name)).collect();
    if cuts.is_empty() {
        return true;
    }
    cuts.sort();
    cuts.dedup();
    let apart = cuts.windows(2).all(|w| w[0].end <= w[1].start);
    let edge = |a: usize, b: usize| {
        let across = |c: &Cut| a < c.end && c.start < b && (a < c.start || b > c.end);
        cuts.iter().any(across)
    };
    let mut fixed = dead.iter().flat_map(|d| {
        name.match_indices(&d.text)
            .map(|(at, t)| (at, at + t.len()))
    });
    apart && name.is_ascii() && !fixed.any(|(a, b)| edge(a, b))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{Key, Mapper};

    fn pattern(text: &str, built: bool) -> Pattern {
        let text = text.to_string();
        let place = Place::Begin;
        Pattern { text, place, built }
    }

    #[test]
    fn a_name_found_by_part_hashes_by_part_and_a_vendor_pattern_keeps() {
        let set = |s: &[&str]| s.iter().map(|v| v.to_string()).collect();
        let mut names = Names {
            names: set(&[
                "rna_tips_01",
                "fine transfer",
                "ddx-96-35f_01",
                "dose_user_in",
            ]),
            stop: set(&["ddx-96-35f", "username"]),
            ..Names::default()
        };
        let user = Pattern {
            place: Place::Anywhere,
            ..pattern("user", false)
        };
        let patterns = vec![
            pattern("rna_tips_", true),
            pattern("fine", false),
            pattern("ddx-96-", true),
            user,
        ];
        settle(&mut names, patterns);
        assert!(names.kept.contains("ddx-96-35f_01"), "{:?}", names.kept);
        let mut key = Key::new("pepper");
        let mut map = Mapper {
            names: &names,
            key: &mut key,
            strip: false,
        };
        let piece = map.key.token("rna_tips_");
        assert_eq!(map.value("RNA_TIPS_01").unwrap(), format!("{piece}01"));
        assert_eq!(
            map.value("RNA_TIPS_#n,D2#").unwrap(),
            format!("{piece}#n,D2#")
        );
        let (fine, rest) = (map.key.token("fine"), map.key.token(" transfer"));
        assert_eq!(map.value("Fine Transfer").unwrap(), format!("{fine}{rest}"));
        assert_eq!(map.value("Fine").unwrap(), fine);
        assert_eq!(
            map.value("DDX-96-35F_01"),
            None,
            "a vendor pattern builds it"
        );
        let (dose, tail) = (map.key.token("dose_"), map.key.token("_in"));
        let found = map.value("DOSE_USER_IN").unwrap();
        assert_eq!(
            found,
            format!("{dose}USER{tail}"),
            "Contains \"user\" finds it"
        );
        assert!(map.key.made(&format!("{piece}01")), "reads back");
    }
}
