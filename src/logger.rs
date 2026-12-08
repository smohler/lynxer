//! Logger initialization
//!
//! Simple logger setup for the lynxer application

use std::io::Write;

/// Initialize the logger for the application
pub fn init() -> Result<(), Box<dyn std::error::Error>> {
    // Simple logger that outputs to stdout
    env_logger::Builder::from_default_env()
        .format(|buf, record| {
            writeln!(
                buf,
                "{} [{}] {}",
                chrono::Utc::now().format("%Y-%m-%d %H:%M:%S"),
                record.level(),
                record.args()
            )
        })
        .init();

    Ok(())
}
