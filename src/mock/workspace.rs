//! Workspace-level files: device list, settings, I/O labels, script
//! references, initialise order, tip loading depths.
use crate::mock::catalog;
use crate::mock::labware::uuid;
use crate::mock::{XSD, XSI};
use crate::model::configuration::hardware::TipLoadingDepths;
use crate::model::mock::{Dimensions, Layout};
use crate::model::workspace::iolabels::{IoLabel, IoLabels};
use crate::model::workspace::order::{InitHardwareItem, InitializeOrder};
use crate::model::workspace::scripts::CustomScriptDependencies;
use crate::model::workspace::settings::{
    EStopMonitorConfig, InitWorkspaceHardwareOptions, IoMonitorConfig, LogOutputSettings,
    StringList, UserMethodErrorConfig, WorkspaceSettings,
};
use crate::model::workspace::{Device, Devices, MM4Workspace};
use rand::Rng;

/// Axis names the instrument's Lynx device drives.
pub fn axes(dims: &Dimensions) -> Vec<&'static str> {
    let mut axes = vec!["XL", "YL", "ZL", "Head Motor", "BarCodeZAxis"];
    if dims.layout == Layout::Dual {
        axes.extend(["XR", "YR", "ZR"]);
    }
    axes
}

fn device(name: &str) -> Device {
    let def = catalog::device(name).unwrap_or_else(|| panic!("catalog lacks device {name}"));
    Device {
        name: def.name.to_string(),
        id: def.id.to_string(),
        class_id: def.class_id.to_string(),
        class_name: def.class_name.to_string(),
        device_type: def.device_type.to_string(),
    }
}

/// Core and Lynx first, then the integration devices, all with their fleet ids.
pub fn workspace(dims: &Dimensions, root: &str) -> MM4Workspace {
    let device = ["Logic", "Lynx"]
        .into_iter()
        .chain(dims.devices.iter().map(String::as_str))
        .map(device)
        .collect();
    MM4Workspace {
        xmlns_xsi: Some(XSI.to_string()),
        xmlns_xsd: Some(XSD.to_string()),
        name: root.to_string(),
        devices: Devices { device },
    }
}

pub fn settings(rng: &mut impl Rng, dims: &Dimensions) -> WorkspaceSettings {
    let dual = dims.layout == Layout::Dual;
    let empty = || Some(StringList::default());
    WorkspaceSettings {
        stop_signal_after_command_error: true,
        run_concurrent_sub_as_sequential: rng.gen_bool(0.2),
        show_all_runtime_methods: false,
        show_parameterless_command_prompts: false,
        show_summary_dialog_at_end_of_method: rng.gen_bool(0.3),
        create_new_log_when_starting_method: true,
        worktable_persist_mode_startup: Some(false),
        show_worktable_mode_button: Some(false),
        scheduler_support: Some(false),
        close_concurrent_mdi_parent_forms_after_method_completion: true,
        close_all_methods_on_client_start: false,
        show_progress_display_form: dual.then_some(false),
        link_locations_across_worktables: dual.then_some(true),
        custom_method_folder_path: Some(String::new()),
        custom_script_folder_path: Some(String::new()),
        custom_user_config_folder_path: Some(String::new()),
        custom_output_folder_path: Some(String::new()),
        estop_monitor_config: Some(EStopMonitorConfig {
            axis_name: Some(String::new()),
            device_name: Some(String::new()),
            polling_interval_ms: 330,
            disable_outputs_on_estop: empty(),
        }),
        io_monitor_config: Some(IoMonitorConfig {
            polling_interval_ms: 330,
            ready_output_list: empty(),
            running_output_list: empty(),
            pause_output_list: empty(),
            error_output_list: empty(),
            init_output_list: dual.then(StringList::default),
            estop_output_list: dual.then(StringList::default),
            mm4_launched_output_list: dual.then(StringList::default),
            command_inputs_active_high: false,
            input_commands: empty(),
            input_enabled: false,
            output_enabled: false,
        }),
        hw_monitor_config: None,
        log_output_settings: Some(LogOutputSettings {
            log_process_states: true,
        }),
        default_smtp_settings: None,
        init_workspace_hardware_options: Some(InitWorkspaceHardwareOptions {
            always_reconnect: true,
            close_on_success: false,
            show_when_opening_workspace: true,
            try_to_connect_all: true,
        }),
        user_method_error_config: Some(UserMethodErrorConfig {
            show_method_terminate: true,
            show_method_error: true,
            show_method_stop: true,
            allow_method_stop_continue: true,
        }),
        hide_toolbox_groups: empty(),
        initial_trace_msg_level: Some("Verbose".to_string()),
        allow_axis_verbose_trace_msg_level: false,
    }
}

/// One output label per axis, the `OUTPUT.Lynx.<axis>.<n>|<name>` shape.
/// The Head Motor's core and plunger locks, which tool changes switch
/// (`OUTPUT.Lynx.Head Motor.0|CoreLock`, as LM400 labels them).
pub fn iolabels(dims: &Dimensions) -> IoLabels {
    let labels = crate::mock::rig::arms(dims)
        .into_iter()
        .filter(|arm| arm.has_motor())
        .flat_map(|arm| {
            ["CoreLock", "PlungerLock"]
                .into_iter()
                .enumerate()
                .map(move |(n, name)| IoLabel {
                    path: format!("OUTPUT.Lynx.{}.{n}", arm.motor),
                    name: name.to_string(),
                })
        })
        .collect();
    IoLabels { labels }
}

pub fn scripts() -> CustomScriptDependencies {
    CustomScriptDependencies {
        xmlns_xsi: Some(XSI.to_string()),
        xmlns_xsd: Some(XSD.to_string()),
        dependencies: Vec::new(),
    }
}

pub fn init_order(rng: &mut impl Rng, axes: &[&str]) -> InitializeOrder {
    let lynx = device("Lynx");
    let items = axes
        .iter()
        .map(|axis| InitHardwareItem {
            device_name: lynx.name.clone(),
            device_id: lynx.id.clone(),
            component_name: axis.to_string(),
            component_id: uuid(rng),
            initialize: true,
        })
        .collect();
    InitializeOrder {
        xmlns_xsi: Some(XSI.to_string()),
        xmlns_xsd: Some(XSD.to_string()),
        items,
    }
}

pub fn tip_load_depths() -> TipLoadingDepths {
    TipLoadingDepths {
        version: Some("1.00".to_string()),
        tip_load_depths: Some(Vec::new()),
    }
}
