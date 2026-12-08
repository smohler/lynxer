//! Sensible methods: real command ids and schemas from the catalog, every
//! named entity resolving on the instrument, shapes from fleet templates.
mod blocks;
mod build;
pub mod calls;
mod capacity;
mod context;
mod fill;
mod quadrant;
mod refs;
mod sieve;
mod spread;
pub mod stems;
mod steps;
mod templates;
pub mod tool;
pub mod tour;
mod wild;

pub use build::generate;
pub use templates::Template;
