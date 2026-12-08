//! Tests for Unix config functions and UI functions

#[cfg(unix)]
use lynxer::app::config::{Config, ConfigError, ConfigValue};
#[cfg(unix)]
use std::fs;
#[cfg(unix)]
use std::path::PathBuf;
#[cfg(unix)]
use tempfile::tempdir;
#[cfg(unix)]
use url::Url;

#[cfg(unix)]
#[test]
fn test_get_user_path() {
    use lynxer::app::config::unix::get_user_path;

    let user_path = get_user_path();
    assert!(user_path.is_absolute());

    // Should contain some recognizable home directory pattern
    let path_str = user_path.to_string_lossy();
    assert!(path_str.contains("/") || path_str.contains("home") || path_str.contains("Users"));
}

#[cfg(unix)]
#[test]
fn test_save_config_unix() {
    use lynxer::app::config::unix::save_config;

    let temp_dir = tempdir().unwrap();
    let config_path = temp_dir.path().join("test_config.toml");

    // Create a test config
    let mut config = Config::new();
    config.set_instrument(
        "test_instrument".to_string(),
        ConfigValue::Path(PathBuf::from("/test/path")),
    );
    config.set_setting(
        "test_setting".to_string(),
        ConfigValue::Url(Url::parse("https://example.com").unwrap()),
    );

    // Save config using unix function
    let result = save_config(&config, &config_path);
    assert!(result.is_ok(), "Failed to save config: {:?}", result.err());

    // Verify file was created
    assert!(config_path.exists());

    // Verify content
    let content = fs::read_to_string(&config_path).unwrap();
    assert!(content.contains("test_instrument"));
    assert!(content.contains("test_setting"));
}

#[cfg(unix)]
#[test]
fn test_load_config_unix() {
    use lynxer::app::config::unix::{load_config, save_config};

    let temp_dir = tempdir().unwrap();
    let config_path = temp_dir.path().join("test_config.toml");

    // Create and save a test config
    let mut original_config = Config::new();
    original_config.set_instrument(
        "test_instrument".to_string(),
        ConfigValue::Path(PathBuf::from("/test/path")),
    );
    original_config.set_setting(
        "test_setting".to_string(),
        ConfigValue::Url(Url::parse("https://example.com").unwrap()),
    );

    save_config(&original_config, &config_path).unwrap();

    // Load the config using unix function
    let loaded_config = load_config(&config_path).unwrap();

    // Verify loaded config matches original
    assert_eq!(
        loaded_config
            .get_instrument("test_instrument")
            .unwrap()
            .as_path(),
        Some(&PathBuf::from("/test/path"))
    );
    assert_eq!(
        loaded_config
            .get_setting("test_setting")
            .unwrap()
            .as_url()
            .unwrap()
            .as_str(),
        "https://example.com/"
    );
}

#[cfg(unix)]
#[test]
fn test_load_config_unix_not_found() {
    use lynxer::app::config::unix::load_config;

    let temp_dir = tempdir().unwrap();
    let nonexistent_path = temp_dir.path().join("nonexistent.toml");

    let result = load_config(&nonexistent_path);
    assert!(result.is_err());
    assert!(matches!(result.unwrap_err(), ConfigError::Io(_)));
}

#[cfg(unix)]
#[test]
fn test_save_config_unix_creates_directories() {
    use lynxer::app::config::unix::save_config;

    let temp_dir = tempdir().unwrap();
    let nested_path = temp_dir
        .path()
        .join("nested")
        .join("deep")
        .join("config.toml");

    let config = Config::new();
    let result = save_config(&config, &nested_path);
    assert!(result.is_ok());
    assert!(nested_path.exists());
    assert!(nested_path.parent().unwrap().exists());
}

#[cfg(unix)]
#[test]
fn test_unix_config_roundtrip() {
    use lynxer::app::config::unix::{load_config, save_config};

    let temp_dir = tempdir().unwrap();
    let config_path = temp_dir.path().join("roundtrip.toml");

    // Create a complex config
    let mut config = Config::new();
    config.set_instrument(
        "instrument1".to_string(),
        ConfigValue::Path(PathBuf::from("/instrument/path")),
    );
    config.set_instrument(
        "instrument2".to_string(),
        ConfigValue::Url(Url::parse("https://instrument.example.com").unwrap()),
    );
    config.set_setting(
        "setting1".to_string(),
        ConfigValue::String("setting_value".to_string()),
    );
    config.set_setting(
        "setting2".to_string(),
        ConfigValue::Url(Url::parse("https://setting.example.com").unwrap()),
    );

    // Save and load using unix functions
    save_config(&config, &config_path).unwrap();
    let loaded_config = load_config(&config_path).unwrap();

    // Verify all values are preserved
    assert_eq!(
        loaded_config
            .get_instrument("instrument1")
            .unwrap()
            .as_path(),
        Some(&PathBuf::from("/instrument/path"))
    );
    assert_eq!(
        loaded_config
            .get_instrument("instrument2")
            .unwrap()
            .as_url()
            .unwrap()
            .as_str(),
        "https://instrument.example.com/"
    );
    assert_eq!(
        loaded_config.get_setting("setting1").unwrap().as_string(),
        Some(&"setting_value".to_string())
    );
    assert_eq!(
        loaded_config
            .get_setting("setting2")
            .unwrap()
            .as_url()
            .unwrap()
            .as_str(),
        "https://setting.example.com/"
    );
}

// UI function tests
#[test]
fn test_print_error_no_panic() {
    // Test that print_error doesn't panic when called
    // We can't easily test the actual output, but we can ensure it doesn't crash
    lynxer::cli::ui::print_error("Test error message");
    lynxer::cli::ui::print_error("Another error message with special chars: !@#$%^&*()");
    lynxer::cli::ui::print_error("");
}

#[test]
fn test_print_success_no_panic() {
    // Test that print_success doesn't panic when called
    lynxer::cli::ui::print_success("Operation successful");
    lynxer::cli::ui::print_success("Another success message");
    lynxer::cli::ui::print_success("");
}

#[test]
fn test_print_info_no_panic() {
    // Test that print_info doesn't panic when called
    lynxer::cli::ui::print_info("Information message");
    lynxer::cli::ui::print_info("Another info message");
    lynxer::cli::ui::print_info("");
}

#[test]
fn test_print_warning_no_panic() {
    // Test that print_warning doesn't panic when called
    lynxer::cli::ui::print_warning("Warning message");
    lynxer::cli::ui::print_warning("Another warning message");
    lynxer::cli::ui::print_warning("");
}

#[test]
fn test_print_banner_no_panic() {
    // Test that print_banner doesn't panic when called
    lynxer::print_banner();
}

#[test]
fn test_print_section_header_no_panic() {
    // Test that print_section_header doesn't panic when called
    lynxer::cli::ui::print_section_header("Test Section");
    lynxer::cli::ui::print_section_header("Another Section");
    lynxer::cli::ui::print_section_header("");
}

#[test]
fn test_print_completion_no_panic() {
    // Test that print_completion doesn't panic when called
    lynxer::cli::ui::print_completion();
}
