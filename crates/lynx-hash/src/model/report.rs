/// What a run did and what it could not do.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Report {
    /// How many names of each kind were hashed: variables, names, files.
    pub hashed: (usize, usize, usize),
    /// Files left out of the output (MM4 password files).
    pub dropped: Vec<String>,
    /// Methods lynxer could not read, copied unchanged.
    pub unread: Vec<String>,
    /// Names the output still holds unhashed, by the same collection run
    /// over it.
    pub leaks: Vec<String>,
    /// Names of the input still found anywhere in the output text.
    pub traces: Vec<String>,
    /// Names of the input that are plain words (`source`, `test`) still
    /// found in the output: most likely the word, not the name.
    pub words: Vec<String>,
    /// Two names that hashed alike.
    pub clashes: Vec<String>,
    /// Names kept as they are: ones the methods use that no input defines,
    /// and ones a method finds by part (`pattern.rs`).
    pub kept: Vec<String>,
}

impl Report {
    /// Nothing left unhashed and no two names alike.
    pub fn clean(&self) -> bool {
        self.leaks.is_empty() && self.traces.is_empty() && self.clashes.is_empty()
    }
}
