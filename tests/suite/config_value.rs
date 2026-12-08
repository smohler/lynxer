//! Tests for ConfigValue methods and functionality

use lynxer::app::config::{ConfigError, ConfigValue};
use std::path::PathBuf;
use url::Url;

#[test]
fn test_config_value_as_path() {
    // Test path value
    let path_val = ConfigValue::Path(PathBuf::from("/test/path"));
    assert_eq!(path_val.as_path(), Some(&PathBuf::from("/test/path")));

    // Test non-path values
    let string_val = ConfigValue::String("test".to_string());
    assert_eq!(string_val.as_path(), None);

    let url_val = ConfigValue::Url(Url::parse("https://example.com").unwrap());
    assert_eq!(url_val.as_path(), None);
}

#[test]
fn test_config_value_as_string() {
    // Test string value
    let string_val = ConfigValue::String("test_string".to_string());
    assert_eq!(string_val.as_string(), Some(&"test_string".to_string()));

    // Test non-string values
    let path_val = ConfigValue::Path(PathBuf::from("/test/path"));
    assert_eq!(path_val.as_string(), None);

    let url_val = ConfigValue::Url(Url::parse("https://example.com").unwrap());
    assert_eq!(url_val.as_string(), None);
}

#[test]
fn test_config_value_as_url() {
    // Test URL value
    let url = Url::parse("https://example.com").unwrap();
    let url_val = ConfigValue::Url(url.clone());
    assert_eq!(url_val.as_url(), Some(&url));

    // Test non-URL values
    let string_val = ConfigValue::String("test".to_string());
    assert_eq!(string_val.as_url(), None);

    let path_val = ConfigValue::Path(PathBuf::from("/test/path"));
    assert_eq!(path_val.as_url(), None);
}

#[test]
fn test_config_value_try_into_path() {
    // Test path value
    let path_val = ConfigValue::Path(PathBuf::from("/test/path"));
    let result = path_val.try_into_path().unwrap();
    assert_eq!(result, PathBuf::from("/test/path"));

    // Test string value conversion
    let string_val = ConfigValue::String("/another/path".to_string());
    let result = string_val.try_into_path().unwrap();
    assert_eq!(result, PathBuf::from("/another/path"));

    // Test URL value (should fail)
    let url_val = ConfigValue::Url(Url::parse("https://example.com").unwrap());
    let result = url_val.try_into_path();
    assert!(result.is_err());
    assert!(matches!(result.unwrap_err(), ConfigError::InvalidValue(_)));
}

#[test]
fn test_config_value_try_into_url() {
    // Test URL value
    let url = Url::parse("https://example.com").unwrap();
    let url_val = ConfigValue::Url(url.clone());
    let result = url_val.try_into_url().unwrap();
    assert_eq!(result, url);

    // Test string value conversion (valid URL)
    let string_val = ConfigValue::String("https://github.com".to_string());
    let result = string_val.try_into_url().unwrap();
    assert_eq!(result.as_str(), "https://github.com/");

    // Test string value conversion (invalid URL)
    let invalid_string = ConfigValue::String("not-a-url".to_string());
    let result = invalid_string.try_into_url();
    assert!(result.is_err());
    assert!(matches!(result.unwrap_err(), ConfigError::InvalidValue(_)));

    // Test path value (should fail)
    let path_val = ConfigValue::Path(PathBuf::from("/test/path"));
    let result = path_val.try_into_url();
    assert!(result.is_err());
    assert!(matches!(result.unwrap_err(), ConfigError::InvalidValue(_)));
}

#[test]
fn test_config_value_from_string() {
    // Test URL conversion
    let url_string = "https://example.com".to_string();
    let config_val = ConfigValue::from(url_string);
    assert!(matches!(config_val, ConfigValue::Url(_)));

    // Test path conversion (Unix style)
    let path_string = "/home/user/file.txt".to_string();
    let config_val = ConfigValue::from(path_string);
    assert!(matches!(config_val, ConfigValue::Path(_)));

    // Test path conversion (Windows style) - only on Windows
    #[cfg(windows)]
    {
        let path_string = "C:\\Users\\test\\file.txt".to_string();
        let config_val = ConfigValue::from(path_string);
        assert!(matches!(config_val, ConfigValue::Path(_)));
    }

    // Test string value
    let string_val = "simple_string".to_string();
    let config_val = ConfigValue::from(string_val);
    assert!(matches!(config_val, ConfigValue::String(_)));
}

#[test]
fn test_config_error_display() {
    let io_error = std::io::Error::new(std::io::ErrorKind::NotFound, "file not found");
    let config_error = ConfigError::Io(io_error);
    assert!(format!("{}", config_error).contains("IO error"));

    let parse_error = ConfigError::Parse("invalid format".to_string());
    assert!(format!("{}", parse_error).contains("Parse error"));

    let invalid_value_error = ConfigError::InvalidValue("bad value".to_string());
    assert!(format!("{}", invalid_value_error).contains("Invalid value"));

    let not_found_error = ConfigError::NotFound;
    assert!(format!("{}", not_found_error).contains("Config file not found"));
}

#[test]
fn test_config_error_from_io_error() {
    let io_error = std::io::Error::new(std::io::ErrorKind::PermissionDenied, "access denied");
    let config_error = ConfigError::from(io_error);
    assert!(matches!(config_error, ConfigError::Io(_)));
}
