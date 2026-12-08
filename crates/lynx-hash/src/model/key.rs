use std::collections::BTreeMap;

/// The secret every replacement is made from, and the replacements made so
/// far (replacement to the lowercase name it stands for). Anyone holding
/// the salt can test a guessed name, so it never goes in the output.
#[derive(Debug, Clone, Default)]
pub struct Key {
    pub salt: String,
    pub made: BTreeMap<String, String>,
    /// Two names that hashed alike: (replacement, one, other).
    pub clashes: Vec<(String, String, String)>,
}
