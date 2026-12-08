// src/model/traits.rs
use crate::model::errors::MM4FileError;
use arbitrary::{Arbitrary, Unstructured};
use quick_xml::de::from_reader;
use rand::Rng;
use serde::de::DeserializeOwned;
use std::path::Path;

/// Strip indentation before tags. Hand-edited files indent with non-breaking
/// spaces, which quick-xml does not treat as ignorable whitespace.
fn dedent_tags(content: &str) -> String {
    content
        .lines()
        .map(|line| {
            let trimmed = line.trim_start();
            if trimmed.starts_with('<') {
                trimmed
            } else {
                line
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
}

pub trait MM4File: for<'a> Arbitrary<'a> + DeserializeOwned + Sized + Default {
    fn from_str<S: AsRef<str>>(s: S) -> Result<Self, MM4FileError> {
        let content = s.as_ref().trim_start_matches('\u{feff}').trim();

        // Drop the XML declaration: serde doesn't need it, and real fixtures
        // sometimes mislabel the encoding (a utf-16 decl on utf-8 bytes).
        let content = if content.starts_with("<?") {
            content
                .split_once("?>")
                .map(|(_, rest)| rest.trim())
                .unwrap_or(content)
        } else {
            content
        };

        let content = dedent_tags(content);

        match from_reader(content.as_bytes()) {
            Ok(value) => Ok(value),
            Err(err) => {
                // Empty collection files (`<ArrayOfX />` or `<ArrayOfX></ArrayOfX>`)
                // legitimately lack the child fields serde requires.
                let is_empty_collection =
                    content.starts_with("<ArrayOf") && content.matches('<').count() <= 2;
                if is_empty_collection {
                    Ok(Self::default())
                } else {
                    Err(MM4FileError::from(err))
                }
            }
        }
    }

    fn from_file<P: AsRef<Path>>(file: P) -> Result<Self, MM4FileError> {
        let content = std::fs::read_to_string(&file)?;
        Self::from_str(content)
    }

    fn random() -> Self {
        let mut raw_data = vec![0u8; 100];
        rand::thread_rng().fill(&mut raw_data[..]);
        let mut unstructured = Unstructured::new(&raw_data);
        Self::arbitrary(&mut unstructured).expect("Failed to generate random instance")
    }
}
