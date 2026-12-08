// windows.rs
// src/app/config/windows.rs
#[cfg(windows)]
use crate::app::config::{Config, ConfigError};
#[cfg(windows)]
use std::fs;
#[cfg(windows)]
use std::path::{Path, PathBuf};

#[cfg(windows)]
pub(crate) fn get_user_path() -> PathBuf {
    std::env::var("APPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(|_| {
            let mut path = PathBuf::from(r"C:\Users");
            if let Ok(username) = std::env::var("USERNAME") {
                path.push(username);
                path.push("AppData");
                path.push("Roaming");
            }
            path
        })
}

#[cfg(windows)]
pub fn save_config(config: &Config, path: &Path) -> Result<(), ConfigError> {
    let contents = toml::to_string_pretty(config).map_err(|e| ConfigError::Parse(e.to_string()))?;

    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }

    fs::write(path, contents).map_err(ConfigError::Io)
}

#[cfg(windows)]
pub fn load_config(path: &Path) -> Result<Config, ConfigError> {
    let contents = fs::read_to_string(path).map_err(ConfigError::Io)?;

    toml::from_str(&contents).map_err(|e| ConfigError::Parse(e.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::config::ConfigValue;
    use tempfile::tempdir;

    #[test]
    fn test_windows_config_roundtrip() {
        let temp_dir = tempdir().unwrap();
        let config_path = temp_dir.path().join("config.ini");

        let mut config = Config::new();
        config.set_instrument(
            "test_instrument".to_string(),
            ConfigValue::Path(PathBuf::from(r"C:\test\path")),
        );
        config.set_setting(
            "test_setting".to_string(),
            ConfigValue::Url("https://example.com".parse().unwrap()),
        );

        // Save config
        save_config(&config, &config_path).unwrap();

        // Load config
        let loaded_config = load_config(&config_path).unwrap();

        // Compare
        assert_eq!(config, loaded_config);
    }
}
