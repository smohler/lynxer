//! Monitor, I/O and mail blocks nested in `WorkspaceSettings.config`.
use arbitrary::Arbitrary;
use serde::{Deserialize, Serialize};

/// A .NET `List<string>` serialized as repeated `<string>` children.
#[derive(Debug, Clone, Serialize, Deserialize, Arbitrary, Default)]
pub struct StringList {
    #[serde(rename = "string", default)]
    pub items: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Arbitrary, Default)]
pub struct EStopMonitorConfig {
    #[serde(rename = "AxisName", default, skip_serializing_if = "Option::is_none")]
    pub axis_name: Option<String>,
    #[serde(
        rename = "DeviceName",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub device_name: Option<String>,
    #[serde(rename = "PollingIntervalMs")]
    pub polling_interval_ms: i32,
    #[serde(
        rename = "DisableOutputsOnEStop",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub disable_outputs_on_estop: Option<StringList>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Arbitrary, Default)]
pub struct IoMonitorConfig {
    #[serde(rename = "PollingIntervalMs")]
    pub polling_interval_ms: i32,
    #[serde(
        rename = "ReadyOutputList",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub ready_output_list: Option<StringList>,
    #[serde(
        rename = "RunningOutputList",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub running_output_list: Option<StringList>,
    #[serde(
        rename = "PauseOutputList",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub pause_output_list: Option<StringList>,
    #[serde(
        rename = "ErrorOutputList",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub error_output_list: Option<StringList>,
    #[serde(
        rename = "InitOutputList",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub init_output_list: Option<StringList>,
    #[serde(
        rename = "EStopOutputList",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub estop_output_list: Option<StringList>,
    #[serde(
        rename = "MM4LaunchedOutputList",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub mm4_launched_output_list: Option<StringList>,
    #[serde(rename = "CommandInputsActiveHigh")]
    pub command_inputs_active_high: bool,
    #[serde(
        rename = "InputCommands",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub input_commands: Option<StringList>,
    #[serde(rename = "InputEnabled")]
    pub input_enabled: bool,
    #[serde(rename = "OutputEnabled")]
    pub output_enabled: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, Arbitrary, Default)]
pub struct HwMonitorConfig {
    #[serde(rename = "PollingIntervalMs")]
    pub polling_interval_ms: i32,
    #[serde(rename = "IPAddress", default, skip_serializing_if = "Option::is_none")]
    pub ip_address: Option<String>,
    #[serde(rename = "AxisList", default, skip_serializing_if = "Option::is_none")]
    pub axis_list: Option<StringList>,
    #[serde(
        rename = "NotReadyOutputList",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub not_ready_output_list: Option<StringList>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Arbitrary, Default)]
pub struct SmtpSettings {
    #[serde(rename = "SMTPSender")]
    pub sender: String,
    #[serde(rename = "SMTPServer")]
    pub server: String,
    #[serde(rename = "SMTPPort")]
    pub port: u16,
    #[serde(rename = "SMTPUser")]
    pub user: String,
    #[serde(rename = "SMTPPassword")]
    pub password: String,
    #[serde(rename = "SMTPEnableSsl")]
    pub enable_ssl: bool,
}
