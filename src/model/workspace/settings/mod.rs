//! `WorkspaceSettings.config`: workspace behaviour, monitor and SMTP settings.
mod monitor;
mod workspace;

pub use monitor::{EStopMonitorConfig, HwMonitorConfig, IoMonitorConfig, SmtpSettings, StringList};
pub use workspace::{
    InitWorkspaceHardwareOptions, LogOutputSettings, UserMethodErrorConfig, WorkspaceSettings,
};
