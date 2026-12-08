use super::{Key, Names};

/// What rewrites values: the names to hash, the key that hashes them, and
/// whether to strip what a lab wrote besides names (`--strip`: script code,
/// prose, data files, words in the run-filled part of built names).
pub struct Mapper<'a> {
    pub names: &'a Names,
    pub key: &'a mut Key,
    pub strip: bool,
}
