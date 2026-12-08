use super::monitor::{
    EStopMonitorConfig, HwMonitorConfig, IoMonitorConfig, SmtpSettings, StringList,
};
use crate::model::traits::MM4File;
use arbitrary::Arbitrary;
use serde::{Deserialize, Serialize};

impl MM4File for WorkspaceSettings {}

/// `WorkspaceSettings.config`. Fields vary by instrument generation; every
/// field not present in all seven fixture exports is `Option`.
#[derive(Debug, Clone, Serialize, Deserialize, Arbitrary, Default)]
#[serde(rename = "Workspace")]
pub struct WorkspaceSettings {
    #[serde(rename = "StopSignalAfterCommandError")]
    pub stop_signal_after_command_error: bool,
    #[serde(rename = "RunConcurrentSubAsSequential")]
    pub run_concurrent_sub_as_sequential: bool,
    #[serde(rename = "ShowAllRuntimeMethods")]
    pub show_all_runtime_methods: bool,
    #[serde(rename = "ShowParameterlessCommandPrompts")]
    pub show_parameterless_command_prompts: bool,
    #[serde(rename = "ShowSummaryDialogAtEndOfMethod")]
    pub show_summary_dialog_at_end_of_method: bool,
    #[serde(rename = "CreateNewLogWhenStartingMethod")]
    pub create_new_log_when_starting_method: bool,
    #[serde(
        rename = "WorktablePersistModeStartup",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub worktable_persist_mode_startup: Option<bool>,
    #[serde(
        rename = "ShowWorktableModeButton",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub show_worktable_mode_button: Option<bool>,
    #[serde(rename = "CloseConcurrentMdiParentFormsAfterMethodCompletion")]
    pub close_concurrent_mdi_parent_forms_after_method_completion: bool,
    #[serde(
        rename = "SchedulerSupport",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub scheduler_support: Option<bool>,
    #[serde(rename = "CloseAllMethodsOnClientStart")]
    pub close_all_methods_on_client_start: bool,
    #[serde(
        rename = "ShowProgressDisplayForm",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub show_progress_display_form: Option<bool>,
    #[serde(
        rename = "LinkLocationsAcrossWorktables",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub link_locations_across_worktables: Option<bool>,
    #[serde(
        rename = "CustomMethodFolderPath",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub custom_method_folder_path: Option<String>,
    #[serde(
        rename = "CustomScriptFolderPath",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub custom_script_folder_path: Option<String>,
    #[serde(
        rename = "CustomUserConfigFolderPath",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub custom_user_config_folder_path: Option<String>,
    #[serde(
        rename = "CustomOutputFolderPath",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub custom_output_folder_path: Option<String>,
    #[serde(rename = "EStopMonitorConfig", skip_serializing_if = "Option::is_none")]
    pub estop_monitor_config: Option<EStopMonitorConfig>,
    #[serde(
        rename = "IOMonitorConfig",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub io_monitor_config: Option<IoMonitorConfig>,
    #[serde(
        rename = "HWMonitorConfig",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub hw_monitor_config: Option<HwMonitorConfig>,
    #[serde(rename = "LogOutputSettings", skip_serializing_if = "Option::is_none")]
    pub log_output_settings: Option<LogOutputSettings>,
    #[serde(
        rename = "DefaultSMTPSettings",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub default_smtp_settings: Option<SmtpSettings>,
    #[serde(
        rename = "InitWorkspaceHardwareOptions",
        skip_serializing_if = "Option::is_none"
    )]
    pub init_workspace_hardware_options: Option<InitWorkspaceHardwareOptions>,
    #[serde(
        rename = "UserMethodErrorConfig",
        skip_serializing_if = "Option::is_none"
    )]
    pub user_method_error_config: Option<UserMethodErrorConfig>,
    #[serde(rename = "HideToolboxGroups", skip_serializing_if = "Option::is_none")]
    pub hide_toolbox_groups: Option<StringList>,
    #[serde(
        rename = "InitialTraceMsgLevel",
        skip_serializing_if = "Option::is_none"
    )]
    pub initial_trace_msg_level: Option<String>,
    #[serde(rename = "AllowAxisVerboseTraceMsgLevel")]
    pub allow_axis_verbose_trace_msg_level: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, Arbitrary, Default)]
pub struct LogOutputSettings {
    #[serde(rename = "LogProcessStates")]
    pub log_process_states: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, Arbitrary, Default)]
pub struct InitWorkspaceHardwareOptions {
    #[serde(rename = "AlwaysReConnect")]
    pub always_reconnect: bool,
    #[serde(rename = "CloseOnSuccess")]
    pub close_on_success: bool,
    #[serde(rename = "ShowWhenOpeningWorkpace")]
    pub show_when_opening_workspace: bool,
    #[serde(rename = "TryToConnectAll")]
    pub try_to_connect_all: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, Arbitrary, Default)]
pub struct UserMethodErrorConfig {
    #[serde(rename = "ShowMethodTerminate")]
    pub show_method_terminate: bool,
    #[serde(rename = "ShowMethodError")]
    pub show_method_error: bool,
    #[serde(rename = "ShowMethodStop")]
    pub show_method_stop: bool,
    #[serde(rename = "AllowMethodStopContinue")]
    pub allow_method_stop_continue: bool,
}
