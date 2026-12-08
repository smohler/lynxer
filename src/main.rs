// src/main.rs
use clap::Parser;
use lynxer::cli::{execute_command, ui::print_banner, Cli};

fn main() {
    // Check if we're just showing help or version
    let args: Vec<String> = std::env::args().collect();
    if args.len() > 1
        && (args[1] == "--help" || args[1] == "-h" || args[1] == "--version" || args[1] == "-V")
    {
        // Let clap handle it normally
    } else {
        // Print our custom banner for normal operation
        print_banner();
    }

    // Parse command line arguments
    let cli = Cli::parse();

    // Execute the appropriate command
    execute_command(&cli);
}
