use super::{Key, Names};

/// What rewrites values: the names to hash and the key that hashes them.
pub struct Mapper<'a> {
    pub names: &'a Names,
    pub key: &'a mut Key,
}
