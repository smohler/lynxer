//! Every fast integration suite in one binary: each separately linked test
//! executable is another full copy of the crate in target/. Run one suite with
//! `cargo test --test suite heads::`.

mod allmm4files;
mod basic_method;
mod config;
mod config_methods;
mod config_value;
mod heads;
mod loading;
mod method_roundtrip;
mod mm4files;
mod scans;
mod stamps;
mod unix_config_ui;
mod variable_extraction;
mod zip_loading;
