//! Plain data: the files of a workspace, the names it holds, the key that
//! hashes them and what a run found.
mod error;
mod key;
mod mapper;
mod names;
mod report;
mod tree;

pub use report::Report;

pub use error::Error;
pub use key::Key;
pub use mapper::Mapper;
pub use names::{Cut, Names, Pattern, Place};
pub use tree::{Encoding, Entry, Text, Tree};
