use lynxer::model::{
    configuration::{
        hardware::{Hardware, TipLoadingDepths},
        warp3::Warp3Config,
        worktable::{ToolFilter, Worktable},
        ServerConfig,
    },
    traits::MM4File,
    user::{
        motion::{AxisSpeedCollection, GripperSpeedCollection, MotionProfileCollection},
        pipette::PipetteSchemeCollection,
        plate::Plates,
        pressure::VVPPressureCollection,
        tips::{TipCollection, TipboxCollection},
    },
    workspace::{
        iolabels::IoLabels, scripts::CustomScriptDependencies, settings::WorkspaceSettings,
        variables::WorkspaceVariables, MM4Workspace,
    },
};
use quote::ToTokens;
use std::path::{Path, PathBuf};
use syn::{parse_file, Item, ItemImpl};
use walkdir::WalkDir;

#[test]
fn test_discover_and_parse_all_configs() {
    let model_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("src/model");
    let mut mm4_types = Vec::new();
    visit_dir(&model_dir, &mut mm4_types);
    println!("Found {} MM4File types:", mm4_types.len());

    let test_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("data");
    for entry in WalkDir::new(&test_dir).into_iter().filter_map(Result::ok) {
        let path = entry.path();
        if !path.is_file() {
            continue;
        }

        let mut successful_types = Vec::new();
        let mut success_count = 0;

        for type_info in &mm4_types {
            if attempt_parse_dynamic(path, &type_info.module_path, &type_info.type_name).is_ok() {
                success_count += 1;
                successful_types.push(&type_info.type_name);
            }
        }

        println!("\nTrying file: {}", path.display());
        println!("- Successful parses: {}", success_count);
        if success_count > 1 {
            let types = successful_types
                .iter()
                .map(|s| s.as_str())
                .collect::<Vec<_>>()
                .join(", ");
            println!("- Successfully parsed as: {}", types);
        }
    }
}

fn visit_dir(dir: &Path, types: &mut Vec<TypeInfo>) {
    println!("Scanning directory: {}", dir.display());
    for entry in std::fs::read_dir(dir).unwrap() {
        let entry = entry.unwrap();
        let path = entry.path();

        if path.is_dir() {
            visit_dir(&path, types);
        } else if path.extension().is_some_and(|ext| ext == "rs") {
            println!("Checking Rust file: {}", path.display());
            if let Ok(content) = std::fs::read_to_string(&path) {
                if let Ok(file) = parse_file(&content) {
                    for item in file.items {
                        if let Item::Impl(impl_item) = item {
                            if has_mm4file_impl(&impl_item) {
                                let module_path = path
                                    .strip_prefix(dir)
                                    .unwrap()
                                    .to_string_lossy()
                                    .replace(".rs", "")
                                    .replace('/', "::");
                                if let Some(type_name) = get_impl_type_name(&impl_item) {
                                    println!("Found MM4File impl for {}", type_name);
                                    types.push(TypeInfo {
                                        type_name,
                                        module_path,
                                    });
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

fn has_mm4file_impl(impl_item: &ItemImpl) -> bool {
    if let Some((_, path, _)) = &impl_item.trait_ {
        path.segments.last().is_some_and(|s| s.ident == "MM4File")
    } else {
        false
    }
}

fn get_impl_type_name(impl_item: &ItemImpl) -> Option<String> {
    Some(impl_item.self_ty.to_token_stream().to_string())
}

macro_rules! impl_parse_dynamic {
    ($($type:ty),*) => {
        fn attempt_parse_dynamic(path: &Path, _module_path: &str, type_name: &str) -> Result<(), String> {
    match type_name {
        $(
            stringify!($type) => match <$type>::from_file(path) {
                Ok(_) => Ok(()),
                Err(e) => Err(format!("Failed to parse {} - {}", type_name, e))
            },
        )*
        _ => Err(format!("Unknown type: {}", type_name))
    }
}
    }
}

impl_parse_dynamic!(
    ServerConfig,
    Plates,
    PipetteSchemeCollection,
    AxisSpeedCollection,
    GripperSpeedCollection,
    MotionProfileCollection,
    TipboxCollection,
    TipCollection,
    VVPPressureCollection,
    Hardware,
    Worktable,
    ToolFilter,
    Warp3Config,
    TipLoadingDepths,
    WorkspaceVariables,
    IoLabels,
    WorkspaceSettings,
    CustomScriptDependencies,
    MM4Workspace
);

#[derive(Debug)]
struct TypeInfo {
    type_name: String,
    module_path: String,
}
