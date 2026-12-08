// src/lib.rs
pub mod app;
pub mod cli;
pub mod export;
pub mod import;
pub mod logger;
pub mod mock;
pub mod model;

// Re-export commonly used items from cli
pub use cli::{execute_command, ui::print_banner, Cli, Commands};
