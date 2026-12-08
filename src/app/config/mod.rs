// app/config/mod.rs
use once_cell::sync::Lazy;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use url::Url;

#[cfg(unix)]
pub mod unix;
#[cfg(windows)]
pub mod windows;

/// The lynx config file format is a simple INI file (for windows compatibility)
/// and TOML (for unix compatibility) with the following structure:
/// [instruments]
/// instrument_name = "path/to/instrument"
/// instrument_by_repo_url = "https://github.com/mycoolrepo/Lynxs/Workspaces/LM799"
///
/// [settings]
/// setting_name = "setting_value"
#[derive(Debug, Clone, PartialEq)]
pub enum ConfigValue {
    String(String),
    Path(PathBuf),
    Url(Url),
}

// Custom serialization for ConfigValue
impl Serialize for ConfigValue {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        // Convert all types to strings for serialization
        match self {
            ConfigValue::String(s) => serializer.serialize_str(s),
            ConfigValue::Path(p) => serializer.serialize_str(&p.to_string_lossy()),
            ConfigValue::Url(u) => serializer.serialize_str(u.as_str()),
        }
    }
}

// Custom deserialization for ConfigValue
impl<'de> Deserialize<'de> for ConfigValue {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        Ok(ConfigValue::from(String::deserialize(deserializer)?))
    }
}

#[derive(Debug)]
pub enum ConfigError {
    Io(io::Error),
    Parse(String),
    InvalidValue(String),
    NotFound,
}

// Add From implementation for io::Error
impl From<io::Error> for ConfigError {
    fn from(error: io::Error) -> Self {
        ConfigError::Io(error)
    }
}

impl std::fmt::Display for ConfigError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ConfigError::Io(err) => write!(f, "IO error: {}", err),
            ConfigError::Parse(err) => write!(f, "Parse error: {}", err),
            ConfigError::InvalidValue(err) => write!(f, "Invalid value: {}", err),
            ConfigError::NotFound => write!(f, "Config file not found"),
        }
    }
}

impl std::error::Error for ConfigError {}

impl ConfigValue {
    pub fn as_path(&self) -> Option<&PathBuf> {
        match self {
            ConfigValue::Path(p) => Some(p),
            _ => None,
        }
    }

    pub fn as_string(&self) -> Option<&String> {
        match self {
            ConfigValue::String(s) => Some(s),
            _ => None,
        }
    }

    pub fn as_url(&self) -> Option<&Url> {
        match self {
            ConfigValue::Url(u) => Some(u),
            _ => None,
        }
    }

    pub fn try_into_path(self) -> Result<PathBuf, ConfigError> {
        match self {
            ConfigValue::Path(p) => Ok(p),
            ConfigValue::String(s) => Ok(PathBuf::from(s)),
            _ => Err(ConfigError::InvalidValue("Cannot convert to path".into())),
        }
    }

    pub fn try_into_url(self) -> Result<Url, ConfigError> {
        match self {
            ConfigValue::Url(u) => Ok(u),
            ConfigValue::String(s) => {
                Url::parse(&s).map_err(|e| ConfigError::InvalidValue(format!("Invalid URL: {}", e)))
            }
            _ => Err(ConfigError::InvalidValue("Cannot convert to URL".into())),
        }
    }
}

impl From<String> for ConfigValue {
    /// Classify a raw config string. A Windows drive path such as `C:\\x`
    /// parses as a URL with the one-letter scheme `c`, so only multi-letter
    /// schemes count as URLs; anything else with a separator is a path.
    fn from(s: String) -> Self {
        if let Ok(url) = Url::parse(&s) {
            if url.scheme().len() > 1 {
                return ConfigValue::Url(url);
            }
        }
        if s.contains('/') || s.contains('\\') {
            return ConfigValue::Path(PathBuf::from(s));
        }
        ConfigValue::String(s)
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct Config {
    #[serde(default)]
    pub instruments: HashMap<String, Option<ConfigValue>>,
    #[serde(default)]
    pub settings: HashMap<String, Option<ConfigValue>>,
}

impl Config {
    pub fn new() -> Self {
        Self::default()
    }

    // Add load_from_file method
    pub fn load_from_file(path: &Path) -> Result<Self, ConfigError> {
        if !path.exists() {
            return Err(ConfigError::NotFound);
        }

        if cfg!(windows) {
            #[cfg(windows)]
            {
                windows::load_config(path)
            }
            #[cfg(unix)]
            unreachable!()
        } else {
            #[cfg(unix)]
            {
                unix::load_config(path)
            }
            #[cfg(windows)]
            unreachable!()
        }
    }

    // Keep original load method that uses CONFIG_FILE
    pub fn load() -> Result<Self, ConfigError> {
        Self::load_from_file(&CONFIG_FILE)
    }

    // Add save_to_file method
    pub fn save_to_file(&self, path: &Path) -> Result<(), ConfigError> {
        // Ensure parent directories exist
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }

        if cfg!(windows) {
            #[cfg(windows)]
            {
                windows::save_config(self, path)
            }
            #[cfg(unix)]
            unreachable!()
        } else {
            #[cfg(unix)]
            {
                unix::save_config(self, path)
            }
            #[cfg(windows)]
            unreachable!()
        }
    }

    // Keep original save method that uses CONFIG_FILE
    pub fn save(&self) -> Result<(), ConfigError> {
        self.save_to_file(&CONFIG_FILE)
    }

    pub fn get_instrument(&self, key: &str) -> Option<&ConfigValue> {
        self.instruments.get(key).and_then(|v| v.as_ref())
    }

    pub fn get_setting(&self, key: &str) -> Option<&ConfigValue> {
        self.settings.get(key).and_then(|v| v.as_ref())
    }

    pub fn set_instrument(&mut self, key: String, value: ConfigValue) {
        self.instruments.insert(key, Some(value));
    }

    pub fn set_setting(&mut self, key: String, value: ConfigValue) {
        self.settings.insert(key, Some(value));
    }
}

const CONFIG_PATH_ENV: &str = "LYNX_CONFIG_PATH";

pub static CONFIG_FILE: Lazy<PathBuf> = Lazy::new(|| {
    if let Ok(path) = std::env::var(CONFIG_PATH_ENV) {
        PathBuf::from(path)
    } else {
        let mut path = if cfg!(windows) {
            #[cfg(windows)]
            {
                windows::get_user_path()
            }
            #[cfg(unix)]
            {
                unix::get_user_path()
            }
        } else {
            #[cfg(unix)]
            {
                unix::get_user_path()
            }
            #[cfg(windows)]
            {
                windows::get_user_path()
            }
        };
        path.push(".config");
        path.push("lynx");
        path.push("config.ini");
        path
    }
});

// Note: load_config and save_config are available but not re-exported to avoid warnings
// They can be accessed via unix::load_config and windows::load_config when needed

#[cfg(test)]
mod tests {
    use super::*;
    use std::env;
    use tempfile::tempdir;

    #[test]
    fn test_config_value_serialization() {
        // Create a test wrapper struct
        #[derive(Serialize, Deserialize)]
        struct TestWrapper {
            value: ConfigValue,
        }

        // Create test values
        let string_val = TestWrapper {
            value: ConfigValue::String("test".to_string()),
        };
        let path_val = TestWrapper {
            value: ConfigValue::Path(PathBuf::from("/test/path")),
        };
        let url_val = TestWrapper {
            value: ConfigValue::Url(Url::parse("https://example.com").unwrap()),
        };

        // Serialize to string
        let string_ser = toml::to_string(&string_val).unwrap();
        let path_ser = toml::to_string(&path_val).unwrap();
        let url_ser = toml::to_string(&url_val).unwrap();

        // Deserialize back
        let string_de: TestWrapper = toml::from_str(&string_ser).unwrap();
        let path_de: TestWrapper = toml::from_str(&path_ser).unwrap();
        let url_de: TestWrapper = toml::from_str(&url_ser).unwrap();

        // Verify roundtrip
        assert_eq!(string_val.value, string_de.value);
        assert_eq!(path_val.value, path_de.value);
        assert_eq!(url_val.value, url_de.value);

        // Print serialized format for debugging
        println!("String serialized: {}", string_ser);
        println!("Path serialized: {}", path_ser);
        println!("URL serialized: {}", url_ser);
    }

    #[test]
    fn test_config_value_conversions() {
        let classify = |s: &str| ConfigValue::from(s.to_string());
        for url in [
            "https://example.com",
            "s3://bucket/key.zip",
            "smb://nas/share/x",
        ] {
            assert!(matches!(classify(url), ConfigValue::Url(_)), "{url}");
        }
        for path in [
            "/path/to/something",
            r"C:\test\path",
            r"D:/exports/LM100.zip",
            r"\\LM100\MethodManager4\Workspace",
        ] {
            assert!(matches!(classify(path), ConfigValue::Path(_)), "{path}");
        }
        assert!(matches!(classify("just a string"), ConfigValue::String(_)));
    }

    #[test]
    fn test_config_operations() {
        let mut config = Config::new();

        // Test setting and getting values
        let value = ConfigValue::String("test_value".to_string());
        config.set_instrument("test_key".to_string(), value.clone());

        assert_eq!(config.get_instrument("test_key"), Some(&value));
        assert_eq!(config.get_instrument("nonexistent"), None);
    }

    #[test]
    fn test_config_env_override() {
        let temp_dir = tempdir().unwrap();
        let temp_path = temp_dir.path().join("test_config.ini");

        env::set_var(CONFIG_PATH_ENV, temp_path.to_str().unwrap());

        assert_eq!(*CONFIG_FILE, temp_path);

        env::remove_var(CONFIG_PATH_ENV);
    }
}
