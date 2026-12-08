//! Tests for Config methods and functionality

use lynxer::app::config::{Config, ConfigError, ConfigValue, CONFIG_FILE};
use std::fs;
use std::path::PathBuf;
use tempfile::tempdir;
use url::Url;

#[test]
fn test_config_new() {
    let config = Config::new();
    assert_eq!(config.instruments.len(), 0);
    assert_eq!(config.settings.len(), 0);
}

#[test]
fn test_config_get_instrument() {
    let mut config = Config::new();

    // Test empty config
    assert_eq!(config.get_instrument("nonexistent"), None);

    // Add an instrument and test retrieval
    config.set_instrument(
        "test_instrument".to_string(),
        ConfigValue::Path(PathBuf::from("/test/path")),
    );
    let retrieved = config.get_instrument("test_instrument");
    assert!(retrieved.is_some());
    assert_eq!(
        retrieved.unwrap().as_path(),
        Some(&PathBuf::from("/test/path"))
    );

    // Test non-existent instrument
    assert_eq!(config.get_instrument("nonexistent"), None);
}

#[test]
fn test_config_get_setting() {
    let mut config = Config::new();

    // Test empty config
    assert_eq!(config.get_setting("nonexistent"), None);

    // Add a setting and test retrieval
    let url = Url::parse("https://example.com").unwrap();
    config.set_setting("test_setting".to_string(), ConfigValue::Url(url.clone()));
    let retrieved = config.get_setting("test_setting");
    assert!(retrieved.is_some());
    assert_eq!(retrieved.unwrap().as_url(), Some(&url));

    // Test non-existent setting
    assert_eq!(config.get_setting("nonexistent"), None);
}

#[test]
fn test_config_set_instrument() {
    let mut config = Config::new();

    // Set an instrument
    config.set_instrument(
        "instrument1".to_string(),
        ConfigValue::Path(PathBuf::from("/path1")),
    );
    assert_eq!(config.instruments.len(), 1);
    assert!(config.instruments.contains_key("instrument1"));

    // Override existing instrument
    config.set_instrument(
        "instrument1".to_string(),
        ConfigValue::Path(PathBuf::from("/path2")),
    );
    assert_eq!(config.instruments.len(), 1);
    let value = config.get_instrument("instrument1").unwrap();
    assert_eq!(value.as_path(), Some(&PathBuf::from("/path2")));
}

#[test]
fn test_config_set_setting() {
    let mut config = Config::new();

    // Set a setting
    let url1 = Url::parse("https://example1.com").unwrap();
    config.set_setting("setting1".to_string(), ConfigValue::Url(url1.clone()));
    assert_eq!(config.settings.len(), 1);
    assert!(config.settings.contains_key("setting1"));

    // Override existing setting
    let url2 = Url::parse("https://example2.com").unwrap();
    config.set_setting("setting1".to_string(), ConfigValue::Url(url2.clone()));
    assert_eq!(config.settings.len(), 1);
    let value = config.get_setting("setting1").unwrap();
    assert_eq!(value.as_url(), Some(&url2));
}

#[test]
fn test_config_load_from_file_not_found() {
    let temp_dir = tempdir().unwrap();
    let nonexistent_path = temp_dir.path().join("nonexistent.toml");

    let result = Config::load_from_file(&nonexistent_path);
    assert!(result.is_err());
    assert!(matches!(result.unwrap_err(), ConfigError::NotFound));
}

#[test]
fn test_config_save_to_file() {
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

    // Save config
    let result = config.save_to_file(&config_path);
    assert!(result.is_ok(), "Failed to save config: {:?}", result.err());

    // Verify file was created
    assert!(config_path.exists());

    // Verify content was written
    let content = fs::read_to_string(&config_path).unwrap();
    assert!(content.contains("test_instrument"));
    assert!(content.contains("test_setting"));
}

#[test]
fn test_config_load_from_file_success() {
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

    original_config.save_to_file(&config_path).unwrap();

    // Load the config
    let loaded_config = Config::load_from_file(&config_path).unwrap();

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

#[test]
fn test_config_save_creates_directories() {
    let temp_dir = tempdir().unwrap();
    let nested_path = temp_dir
        .path()
        .join("nested")
        .join("deep")
        .join("config.toml");

    let config = Config::new();
    let result = config.save_to_file(&nested_path);
    assert!(result.is_ok());
    assert!(nested_path.exists());
    assert!(nested_path.parent().unwrap().exists());
}

#[test]
fn test_config_file_constant() {
    // Test that CONFIG_FILE is accessible and returns a PathBuf
    let config_file = &*CONFIG_FILE;
    assert!(config_file.is_absolute() || config_file.to_string_lossy().contains("config"));
}

/// No test reads or writes the developer's real config: saving or loading
/// without a path uses the default location, so tests name a temp file
/// (`save_to_file`, `load_from_file`, or `LYNX_CONFIG_PATH` for the binary).
/// A test that saved there emptied a developer's aliases (#1).
#[test]
fn no_test_touches_the_real_config() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests");
    let needles = [format!(".{}()", "save"), format!("Config::{}()", "load")];
    let mut found = Vec::new();
    let mut dirs = vec![root];
    while let Some(dir) = dirs.pop() {
        for path in std::fs::read_dir(&dir).unwrap().flatten().map(|e| e.path()) {
            if path.is_dir() && !path.ends_with("data") {
                dirs.push(path);
            } else if path.extension().is_some_and(|e| e == "rs") {
                let text = std::fs::read_to_string(&path).unwrap_or_default();
                let hit = needles.iter().any(|n| text.contains(n.as_str()));
                found.extend(hit.then(|| path.display().to_string()));
            }
        }
    }
    assert!(found.is_empty(), "tests using the real config: {found:?}");
}

#[test]
fn test_config_roundtrip() {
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

    // Save and load
    config.save_to_file(&config_path).unwrap();
    let loaded_config = Config::load_from_file(&config_path).unwrap();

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
