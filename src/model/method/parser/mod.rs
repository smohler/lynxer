//! XML parsing for method files
//!
//! This module provides functionality for parsing .met files using
//! a manual XML parsing approach with quick-xml.

mod maps;
mod reader;
mod state;
mod steps;

pub use reader::MethodReader;

use super::*;
use reader::{Buffered, InPlace};
use std::io::BufRead;

/// Parse a method file using manual XML parsing
pub fn parse_method_manual<R: BufRead>(reader: R) -> Result<MM4Method, String> {
    MethodReader::new().parse(&mut Buffered::new(reader))
}

/// Parse a method already in memory, reading the text in place.
pub fn parse_method_str(text: &str) -> Result<MM4Method, String> {
    MethodReader::new().parse(&mut InPlace::new(text))
}
