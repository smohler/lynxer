use lynxer::model::traits::MM4File;
use rstest::rstest;
use std::fmt::Debug;
use std::path::PathBuf;

fn test_mm4file_specific_file<T>(path_components: &[&str], file_name: &str)
where
    T: MM4File + Debug,
{
    let mut file_path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("data");
    for component in path_components {
        file_path = file_path.join(component);
    }
    file_path = file_path.join(file_name);
    assert!(file_path.exists(), "fixture missing: {file_path:?}");

    // Here, you can use your existing function to parse the file and perform assertions
    match T::from_file(&file_path) {
        Ok(_instance) => {
            println!("Successfully parsed file: {:?}", file_path);
            // Perform additional assertions if needed
        }
        Err(e) => {
            panic!("Failed to parse file {:?}: {}", file_path, e);
        }
    }
}

#[rstest]
#[case(&["workspaces", "LM400"], "User.Labware.config")]
#[case(&["workspaces", "LM500"], "User.Labware.config")]
fn test_plates_files(#[case] path_components: &[&str], #[case] file_name: &str) {
    use lynxer::model::user::plate::Plates;
    test_mm4file_specific_file::<Plates>(path_components, file_name);
}

#[rstest]
#[case(&["workspaces", "LM400"], "User.PipetteScheme.config")]
#[case(&["workspaces", "LM500"], "User.PipetteScheme.config")]
fn test_pipette_scheme_files(#[case] path_components: &[&str], #[case] file_name: &str) {
    use lynxer::model::user::pipette::PipetteSchemeCollection;
    test_mm4file_specific_file::<PipetteSchemeCollection>(path_components, file_name);
}

#[rstest]
#[case(&["workspaces", "LM400"], "User.AxisSpeed.config")]
#[case(&["workspaces", "LM500"], "User.AxisSpeed.config")]
fn test_axisspeed_scheme_files(#[case] path_components: &[&str], #[case] file_name: &str) {
    use lynxer::model::user::motion::AxisSpeedCollection;
    test_mm4file_specific_file::<AxisSpeedCollection>(path_components, file_name);
}

#[rstest]
#[case(&["workspaces", "LM400"], "User.GripperSpeed.config")]
#[case(&["workspaces", "LM500"], "User.GripperSpeed.config")]
fn test_gripperspeed_scheme_files(#[case] path_components: &[&str], #[case] file_name: &str) {
    use lynxer::model::user::motion::GripperSpeedCollection;
    test_mm4file_specific_file::<GripperSpeedCollection>(path_components, file_name);
}

#[rstest]
#[case(&["workspaces", "LM400"], "User.MotionProfile.config")]
#[case(&["workspaces", "LM500"], "User.MotionProfile.config")]
fn test_motionprofile_scheme_files(#[case] path_components: &[&str], #[case] file_name: &str) {
    use lynxer::model::user::motion::MotionProfileCollection;
    test_mm4file_specific_file::<MotionProfileCollection>(path_components, file_name);
}

#[rstest]
#[case(&["workspaces", "LM400"], "User.Labware.config")]
#[case(&["workspaces", "LM500"], "User.Labware.config")]
fn test_plate_scheme_files(#[case] path_components: &[&str], #[case] file_name: &str) {
    use lynxer::model::user::plate::Plates;
    test_mm4file_specific_file::<Plates>(path_components, file_name);
}

#[rstest]
#[case(&["workspaces", "LM400"], "User.TipboxType.config")]
#[case(&["workspaces", "LM500"], "User.TipboxType.config")]
fn test_tipbox_scheme_files(#[case] path_components: &[&str], #[case] file_name: &str) {
    use lynxer::model::user::tips::TipboxCollection;
    test_mm4file_specific_file::<TipboxCollection>(path_components, file_name);
}

// System tip definitions live in tests/data/system
#[rstest]
#[case("DDX.TipType.config")]
#[case("DDI.TipType.config")]
#[case("DDX.TipType.old.config")]
#[case("DDI.TipType.old.config")]
fn test_tipdefinition_files(#[case] file_name: &str) {
    use lynxer::model::user::tips::TipCollection;
    test_mm4file_specific_file::<TipCollection>(&["system"], file_name);
}

// VVPPressure
#[rstest]
#[case(&["workspaces", "LM400"], "User.VVPPressure.config")]
#[case(&["workspaces", "LM500"], "User.VVPPressure.config")]
fn test_vvppressure_scheme_files(#[case] path_components: &[&str], #[case] file_name: &str) {
    use lynxer::model::user::pressure::VVPPressureCollection;
    test_mm4file_specific_file::<VVPPressureCollection>(path_components, file_name);
}

// WasteType
#[rstest]
#[case(&["workspaces", "LM400"], "User.WasteType.config")]
#[case(&["workspaces", "LM500"], "User.WasteType.config")]
fn test_wastetype_scheme_files(#[case] path_components: &[&str], #[case] file_name: &str) {
    use lynxer::model::user::plate::Plates;
    test_mm4file_specific_file::<Plates>(path_components, file_name);
}

// In sv/configuration now parse LM400.96 Head.xml, LM400.384 Head.xml, LM500.96 Head.xml,
// LM500.384 Head.xml
#[rstest]
#[case(&["workspaces", "LM400", "Configuration"], "96 Head.xml")]
#[case(&["workspaces", "LM400", "Configuration"], "384 Head.xml")]
#[case(&["workspaces", "LM500", "Configuration"], "384 Head.xml")]
fn test_head_files(#[case] path_components: &[&str], #[case] file_name: &str) {
    use lynxer::model::configuration::warp3::Warp3Config;
    test_mm4file_specific_file::<Warp3Config>(path_components, file_name);
}

// MultiTool.xml is the same Warp3Configuration shape
#[rstest]
#[case(&["workspaces", "LM400", "Configuration"], "MultiTool.xml")]
#[case(&["workspaces", "LM500", "Configuration"], "MultiTool.xml")]
fn test_multitool_files(#[case] path_components: &[&str], #[case] file_name: &str) {
    use lynxer::model::configuration::warp3::Warp3Config;
    test_mm4file_specific_file::<Warp3Config>(path_components, file_name);
}

// Per-axis Warp3 files: LM400/LM500 [XL|YL|ZL] Axis.xml and BarCode Z.xml

#[rstest]
#[case(&["workspaces", "LM400", "Configuration"], "XL Axis.xml")]
#[case(&["workspaces", "LM400", "Configuration"], "YL Axis.xml")]
#[case(&["workspaces", "LM400", "Configuration"], "ZL Axis.xml")]
#[case(&["workspaces", "LM400", "Configuration"], "BarCode Z.xml")]
#[case(&["workspaces", "LM500", "Configuration"], "XL Axis.xml")]
#[case(&["workspaces", "LM500", "Configuration"], "YL Axis.xml")]
#[case(&["workspaces", "LM500", "Configuration"], "ZL Axis.xml")]
#[case(&["workspaces", "LM500", "Configuration"], "BarCode Z.xml")]
fn test_axis_files(#[case] path_components: &[&str], #[case] file_name: &str) {
    use lynxer::model::configuration::warp3::Warp3Config;
    test_mm4file_specific_file::<Warp3Config>(path_components, file_name);
}

// Now for worktable::Worktable and [LM400|LM500].Lynx.Left.Worktable.xml
#[rstest]
#[case(&["workspaces", "LM400", "Configuration"], "Lynx.Left.Worktable.config")]
#[case(&["workspaces", "LM500", "Configuration"], "Lynx.Left.Worktable.config")]
fn test_worktable_files(#[case] path_components: &[&str], #[case] file_name: &str) {
    use lynxer::model::configuration::worktable::Worktable;
    test_mm4file_specific_file::<Worktable>(path_components, file_name);
}
//
// Now for worktable::Worktable and [LM400|LM500].Lynx.Left.Worktable.ToolFilter.config
#[rstest]
#[case(&["workspaces", "LM400", "Configuration"], "Lynx.Left.Worktable.ToolFilter.config")]
#[case(&["workspaces", "LM500", "Configuration"], "Lynx.Left.Worktable.ToolFilter.config")]
fn test_worktable_toolfilter_files(#[case] path_components: &[&str], #[case] file_name: &str) {
    use lynxer::model::configuration::worktable::ToolFilter;
    test_mm4file_specific_file::<ToolFilter>(path_components, file_name);
}

// Now for hardware::TipLoadingDepths for [LM400|LM500].TipLoadingDepths.txt

#[rstest]
#[case(&["workspaces", "LM400", "Configuration"], "Lynx.TipLoadDepthFile.txt")]
#[case(&["workspaces", "LM500", "Configuration"], "Lynx.TipLoadDepthFile.txt")]
fn test_tiploadingdepths_files(#[case] path_components: &[&str], #[case] file_name: &str) {
    use lynxer::model::configuration::hardware::TipLoadingDepths;
    test_mm4file_specific_file::<TipLoadingDepths>(path_components, file_name);
}

// Now for [LM400|LM500].Lynx.config use configuration::hardware::Hardware
#[rstest]
#[case(&["workspaces", "LM400", "Configuration"], "Lynx.config")]
#[case(&["workspaces", "LM500", "Configuration"], "Lynx.config")]
fn test_hardware_files(#[case] path_components: &[&str], #[case] file_name: &str) {
    use lynxer::model::configuration::hardware::Hardware;
    test_mm4file_specific_file::<Hardware>(path_components, file_name);
}

// tests/data/system/methodmanager.server.config
#[rstest]
#[case("methodmanager.server.config")]
fn test_methodmanager_files(#[case] file_name: &str) {
    use lynxer::model::configuration::ServerConfig;
    test_mm4file_specific_file::<ServerConfig>(&["system"], file_name);
}

// Test all workspace variables files
#[rstest]
#[case(&["workspaces", "LM500"], "WorkspaceVariables.config")]
fn test_workspace_variables_files(#[case] path_components: &[&str], #[case] file_name: &str) {
    use lynxer::model::workspace::variables::WorkspaceVariables;
    test_mm4file_specific_file::<WorkspaceVariables>(path_components, file_name);
}

// Test WorkspaceIoLabels in same folder
#[rstest]
#[case(&["workspaces", "LM400"], "WorkspaceIoLabels.config")]
#[case(&["workspaces", "LM500"], "WorkspaceIoLabels.config")]
fn test_workspace_iolabels_files(#[case] path_components: &[&str], #[case] file_name: &str) {
    use lynxer::model::workspace::iolabels::IoLabels;
    test_mm4file_specific_file::<IoLabels>(path_components, file_name);
}

// Test WorkspaceSettings in same folder
#[rstest]
#[case(&["workspaces", "LM400"], "WorkspaceSettings.config")]
#[case(&["workspaces", "LM500"], "WorkspaceSettings.config")]
fn test_workspace_settings_files(#[case] path_components: &[&str], #[case] file_name: &str) {
    use lynxer::model::workspace::settings::WorkspaceSettings;
    test_mm4file_specific_file::<WorkspaceSettings>(path_components, file_name);
}

// Test all the Workspace.config files
#[rstest]
#[case(&["workspaces", "LM400"], "Workspace.config")]
#[case(&["workspaces", "LM500"], "Workspace.config")]
fn test_workspace_files(#[case] path_components: &[&str], #[case] file_name: &str) {
    use lynxer::model::workspace::MM4Workspace;
    test_mm4file_specific_file::<MM4Workspace>(path_components, file_name);
}
