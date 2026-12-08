// tests/suite/config.rs
use lynxer::app::config::{Config, ConfigError, ConfigValue};
use rstest::rstest;
use std::path::PathBuf;

fn test_config_file(path_components: &[&str], file_name: &str) -> Result<Config, ConfigError> {
    let mut file_path = PathBuf::from(env!("CARGO_MANIFEST_DIR")) // This gets us to the project root
        .join("tests"); // Now we're at the tests directory
    for component in path_components {
        file_path = file_path.join(component);
    }
    file_path = file_path.join(file_name);

    println!("Trying to load config from: {:?}", file_path); // Debug print
    Config::load_from_file(&file_path)
}

#[rstest]
#[case(&["data", "config", "unix"], "all-empty.lynxer")]
fn test_empty_config(#[case] path_components: &[&str], #[case] file_name: &str) {
    let config = test_config_file(path_components, file_name).expect("Failed to load empty config");
    assert!(config.instruments.is_empty());
    assert!(config.settings.is_empty());
}

#[rstest]
#[case(&["data", "config", "unix"], "one-value.lynxer")]
fn test_single_value_config(#[case] path_components: &[&str], #[case] file_name: &str) {
    let config =
        test_config_file(path_components, file_name).expect("Failed to load single value config");

    assert!(!config.instruments.is_empty(), "Should have instruments");

    // Check that instrument values are Paths
    for value in config.instruments.values() {
        assert!(
            matches!(value, Some(ConfigValue::Path(_))),
            "Instrument value should be a Path"
        );
    }
}

#[rstest]
#[case(&["data", "config", "unix"], "multi-value.lynxer")]
fn test_multi_value_config(#[case] path_components: &[&str], #[case] file_name: &str) {
    let config =
        test_config_file(path_components, file_name).expect("Failed to load multi value config");

    // Verify we have multiple entries
    assert!(
        config.instruments.len() > 1,
        "Should have multiple instruments"
    );

    // Check that all instrument values are Paths
    for value in config.instruments.values() {
        assert!(
            matches!(value, Some(ConfigValue::Path(_))),
            "Instrument value should be a Path"
        );
    }
}

#[rstest]
#[case(&["data", "config", "unix"], "invalid.lynxer")]
fn test_invalid_config(#[case] path_components: &[&str], #[case] file_name: &str) {
    let result = test_config_file(path_components, file_name);
    assert!(matches!(result, Err(ConfigError::Parse(_))));
}

#[test]
fn test_config_creation_and_roundtrip() {
    let mut config = Config::new();

    // Add test data
    config.set_instrument(
        "test_instrument".into(),
        ConfigValue::Path("/some/other/path".into()),
    );

    // Save to temporary file
    let temp_dir = tempfile::tempdir().expect("Failed to create temp directory");
    let config_path = temp_dir.path().join("test.lynxer");

    config
        .save_to_file(&config_path)
        .expect("Failed to save config");

    // Load and verify
    let loaded_config = Config::load_from_file(&config_path).expect("Failed to load saved config");
    assert_eq!(config, loaded_config);
}
