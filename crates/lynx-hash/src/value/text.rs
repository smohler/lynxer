use crate::model::Mapper;

/// Characters a name in running text is made of.
pub fn wordy(c: char) -> bool {
    c.is_alphanumeric() || matches!(c, '_' | '.' | '-')
}

impl Mapper<'_> {
    /// `text` with each known name with a space in it, then each run of
    /// name characters that is a known name, hashed.
    pub fn words(&mut self, text: &str) -> String {
        let text = &self.spaced(text);
        let mut out = String::with_capacity(text.len());
        let mut run = String::new();
        for c in text.chars() {
            if wordy(c) {
                run.push(c);
                continue;
            }
            out.push_str(&self.word(&run));
            out.push(c);
            run.clear();
        }
        out.push_str(&self.word(&run));
        out
    }

    /// `text` with each name with a space in it hashed where it stands
    /// between characters that are not name characters.
    pub(crate) fn spaced(&mut self, text: &str) -> String {
        let mut text = text.to_string();
        if !text.contains(' ') {
            return text;
        }
        for name in &self.names.spaced {
            let mut from = 0;
            let mut low = text.to_ascii_lowercase();
            while let Some(at) = low[from..].find(name.as_str()) {
                let (at, end) = (from + at, from + at + name.len());
                let edge = |c: Option<char>| !c.is_some_and(wordy);
                let free = edge(text[..at].chars().last()) && edge(text[end..].chars().next());
                if free {
                    let found = text[at..end].to_string();
                    let token = self.whole(&found).unwrap_or_else(|| self.key.token(&found));
                    text.replace_range(at..end, &token);
                    low.replace_range(at..end, &token);
                    from = at + token.len();
                } else {
                    from = end;
                }
            }
        }
        text
    }

    /// One run: whole, without a sentence's closing dots, or by its
    /// `-`- or else `.`-separated pieces (`DDX-96-200F_01` keeps `DDX` and
    /// `96`; an exported worktable's `DW96.369`).
    pub(crate) fn word(&mut self, run: &str) -> String {
        if run.is_empty() {
            return String::new();
        }
        if let Some(whole) = self.whole(run) {
            return whole;
        }
        let trimmed = run.trim_end_matches('.');
        if trimmed.len() < run.len() && !trimmed.is_empty() {
            return format!("{}{}", self.word(trimmed), &run[trimmed.len()..]);
        }
        for at in ['-', '.'] {
            if run.contains(at) {
                let pieces = run.split(at).map(|p| self.word(p));
                return pieces.collect::<Vec<_>>().join(&at.to_string());
            }
        }
        run.to_string()
    }
}
