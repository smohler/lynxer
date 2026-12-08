// src/cli/ui.rs
use console::style;

/// Get the version from compile-time environment variables
const fn get_version() -> &'static str {
    env!("CARGO_PKG_VERSION")
}

/// The ASCII banner loaded at compile time
const BANNER: &str = include_str!("../cli/banner.txt");

/// Print the application banner
pub fn print_banner() {
    println!();
    let lines = BANNER.lines();
    for line in lines {
        // Use different colors for different parts of the banner
        if line.contains("BIOTECH LIQUID HANDLING") {
            println!("{}", style(line).bright().yellow());
        } else if line.contains("╔═╗┬┌─┐┌─┐┌┬┐┌┬┐┌─┐")
            || line.contains("╠═╝│├─┘├┤")
            || line.contains("╩  ┴┴  └─┘")
        {
            println!("{}", style(line).green());
        } else if line.contains("██") {
            println!("{}", style(line).cyan().bold());
        } else {
            println!("{}", style(line).blue());
        }
    }
    println!();
    println!(
        "{}",
        style("A tool for deploying methods across Dynamic Devices Lynx liquid handlers").italic()
    );
    println!("{}", style(format!("Version: {}", get_version())).dim());
    println!();
}

/// Print a section header
pub fn print_section_header(title: &str) {
    println!("\n{}\n", style("LYNXER").cyan().bold().underlined());
    println!("{}", style(title).cyan().bold());
}

// Print a success message
pub fn print_success(message: &str) {
    println!("{} {}", style("✓").green().bold(), style(message).green());
}

// Print an info message
pub fn print_info(message: &str) {
    println!("{} {}", style("i").cyan().bold(), message);
}

// Print a warning message
pub fn print_warning(message: &str) {
    println!("{} {}", style("!").yellow().bold(), style(message).yellow());
}

// Print an error message
pub fn print_error(message: &str) {
    eprintln!("{} {}", style("✗").red().bold(), style(message).red());
}

// Print the operation completion message
pub fn print_completion() {
    println!("\n{}", style("Operation completed!").cyan());
}
