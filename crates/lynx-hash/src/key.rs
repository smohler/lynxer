//! A name's replacement: a keyed SHA-256 of the lowercase name, as one
//! lowercase letter and eleven letters or digits.
use crate::model::Key;
use sha2::{Digest, Sha256};

const DIGITS: &[u8] = b"0123456789abcdefghijklmnopqrstuvwxyz";
const LENGTH: usize = 11;

impl Key {
    pub fn new(salt: &str) -> Key {
        Key {
            salt: salt.to_string(),
            ..Key::default()
        }
    }

    /// The replacement for `name`, the same for every case of it.
    pub fn token(&mut self, name: &str) -> String {
        let low = name.to_lowercase();
        let digest = Sha256::new()
            .chain_update(self.salt.as_bytes())
            .chain_update([0])
            .chain_update(low.as_bytes())
            .finalize();
        let mut n = u128::from_be_bytes(digest[..16].try_into().unwrap_or_default());
        let mut out = String::from(char::from(b'a' + digest[16] % 26));
        for _ in 0..LENGTH {
            out.push(char::from(DIGITS[(n % 36) as usize]));
            n /= 36;
        }
        match self.made.get(&out) {
            Some(was) if *was != low => self.clashes.push((out.clone(), was.clone(), low)),
            Some(_) => {}
            None => {
                self.made.insert(out.clone(), low);
            }
        }
        out
    }

    /// Whether `part` is a replacement this key made.
    pub fn made(&self, part: &str) -> bool {
        self.made.contains_key(part)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_name_hashes_alike_in_any_case_and_only_to_letters_and_digits() {
        let mut key = Key::new("pepper");
        let one = key.token("MY TEST");
        assert_eq!(one, key.token("my test"));
        assert_eq!(one.len(), 12);
        assert!(one
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit()));
        assert!(one.starts_with(|c: char| c.is_ascii_lowercase()));
        assert_ne!(one, Key::new("salt").token("MY TEST"));
        assert!(key.clashes.is_empty());
    }

    #[test]
    fn a_long_dotted_name_hashes_whole_to_the_same_length() {
        let mut key = Key::new("pepper");
        let long = "STAGE.input.plate.with.a.very.long.name.an.engineer.chose";
        let token = key.token(long);
        assert_eq!(token.len(), 12);
        assert!(!token.contains('.'));
        assert_ne!(token, key.token("STAGE"));
    }
}
