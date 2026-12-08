use crate::model::{Cut, Mapper};

/// Extensions a method or script path ends in.
const CODE: &[&str] = &["met", "cs"];

impl Mapper<'_> {
    /// `value` with every name it holds hashed; `None` when it holds none.
    pub fn value(&mut self, value: &str) -> Option<String> {
        if value.trim().is_empty() {
            return None;
        }
        if let Some(whole) = self.whole(value) {
            return Some(whole);
        }
        let low = value.to_lowercase();
        let mut out = value.to_string();
        let code = CODE.iter().any(|e| low.ends_with(&format!(".{e}")));
        if out.contains(['\\', '/']) || code {
            let last = low.rsplit(['\\', '/']).next().unwrap_or_default();
            let method = self.names.files.contains(last);
            out = self.path(&out, code || method);
        }
        out = self.words(&out);
        (out != value).then_some(out)
    }

    /// The replacement of `name` when it is one of the lab's names, or a
    /// piece a method finds names by.
    pub(crate) fn whole(&mut self, name: &str) -> Option<String> {
        let low = name.to_lowercase();
        let names = self.names;
        if let Some(cuts) = names.parted.get(&low) {
            let built = names.built.contains(&low);
            return Some(self.made(name, |map| map.cut(name, cuts, built)));
        }
        let rest = self.strip && names.rests.contains(&low);
        if rest || names.pieces.contains(&low) {
            return Some(self.made(name, |map| map.fixed(name)));
        }
        let named = [&names.variables, &names.names, &names.files];
        let named = named.iter().any(|set| set.contains(&low));
        named.then(|| self.key.token(name))
    }

    /// `make`'s replacement of `name`, recorded with the key so it reads
    /// back as the name.
    fn made(&mut self, name: &str, make: impl FnOnce(&mut Self) -> String) -> String {
        let out = make(self);
        let made = (out.to_lowercase(), name.to_lowercase());
        self.key.made.insert(made.0, made.1);
        out
    }

    /// A name a method finds by part: each piece as `fixed` hashes it, and
    /// the rest too unless the method builds the name (then the rest is
    /// what the run put there: `_01`, a quadrant).
    fn cut(&mut self, name: &str, cuts: &[Cut], built: bool) -> String {
        let mut out = String::new();
        let mut at = 0;
        for c in cuts {
            out.push_str(&self.rest(&name[at..c.start], built));
            out.push_str(&self.fixed(&name[c.start..c.end]));
            at = c.end;
        }
        out.push_str(&self.rest(&name[at..], built));
        out
    }

    /// A stretch outside the pieces: the run's in a built name, kept unless
    /// `--strip` and it holds a word.
    fn rest(&mut self, rest: &str, built: bool) -> String {
        match built && !(self.strip && crate::cut::worded(rest)) {
            true => rest.to_string(),
            false => self.fixed(rest),
        }
    }

    /// `text` with every kept pattern text in it as written and each stretch
    /// between them that has a letter hashed (`rna_tips_200f_00` with
    /// `200f` kept: a token, `200f`, `_00`).
    fn fixed(&mut self, text: &str) -> String {
        let low = text.to_ascii_lowercase();
        let mut spans: Vec<(usize, usize)> = (self.names.fixed.iter())
            .flat_map(|f| {
                low.match_indices(f.as_str())
                    .map(|(at, t)| (at, at + t.len()))
            })
            .collect();
        spans.sort();
        let mut merged: Vec<(usize, usize)> = Vec::new();
        for (a, b) in spans {
            match merged.last_mut() {
                Some(last) if a <= last.1 => last.1 = last.1.max(b),
                _ => merged.push((a, b)),
            }
        }
        let (mut out, mut at) = (String::new(), 0);
        for (a, b) in merged.into_iter().chain([(text.len(), text.len())]) {
            let gap = &text[at..a];
            let lettered = gap.chars().any(char::is_alphabetic);
            out.push_str(&if lettered {
                self.key.token(gap)
            } else {
                gap.to_string()
            });
            out.push_str(&text[a..b]);
            at = b;
        }
        out
    }
}
