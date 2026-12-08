//! One value rewritten: a whole name, the file and folder parts of a path,
//! or each known name among its words (`#Tips.shift#`, a Comment that says
//! `Set STAGE.testing=1`, a JSON file naming a nest).
mod name;
mod path;
#[cfg(test)]
mod tests;
mod text;

pub use text::wordy;
