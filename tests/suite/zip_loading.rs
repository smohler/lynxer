//! Tests for zip loading functionality using real test data

use lynxer::model::loader::{load_workspace, LoaderError};
use lynxer::model::zip::ZipLoader;
use std::path::PathBuf;

fn get_test_zip_path() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("data")
        .join("instruments")
        .join("LM400.zip")
}

#[test]
fn test_zip_loader_creation() {
    let zip_path = get_test_zip_path();
    let loader = ZipLoader::new(&zip_path);
    assert!(
        loader.is_ok(),
        "Failed to create ZipLoader: {:?}",
        loader.err()
    );
}

#[test]
fn test_load_workspace_from_zip() {
    let zip_path = get_test_zip_path();
    let mut loader = ZipLoader::new(&zip_path).expect("Failed to create ZipLoader");

    let workspace = loader.load_workspace();
    assert!(
        workspace.is_ok(),
        "Failed to load workspace: {:?}",
        workspace.err()
    );

    let workspace = workspace.unwrap();
    assert_eq!(workspace.name, "LM400");
    assert!(!workspace.devices.device.is_empty());
}

#[test]
fn test_load_workspace_via_loader() {
    let zip_path = get_test_zip_path();
    let workspace = load_workspace(&zip_path);
    assert!(
        workspace.is_ok(),
        "Failed to load workspace via loader: {:?}",
        workspace.err()
    );

    let workspace = workspace.unwrap();
    assert_eq!(workspace.name, "LM400");
}

#[test]
fn test_load_nonexistent_zip() {
    let fake_path = PathBuf::from("nonexistent.zip");
    let result = ZipLoader::new(&fake_path);
    assert!(result.is_err());
}

#[test]
fn test_zip_detection() {
    use lynxer::model::loader::load_workspace;

    // Test with zip file
    let zip_path = get_test_zip_path();
    let result = load_workspace(&zip_path);
    assert!(result.is_ok());

    // Verify it detected as zip by checking the result type
    match result {
        Ok(workspace) => assert_eq!(workspace.name, "LM400"),
        Err(LoaderError::Zip(_)) => panic!("Got zip error, but file should exist"),
        Err(LoaderError::MM4File(_)) => panic!("Should have used zip loader, not file loader"),
    }
}
