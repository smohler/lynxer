// app/config/unix.rs
// src/app/config/unix.rs
#[cfg(unix)]
use crate::app::config::{Config, ConfigError};
#[cfg(unix)]
use std::fs;
#[cfg(unix)]
use std::path::{Path, PathBuf};

#[cfg(unix)]
pub fn get_user_path() -> PathBuf {
    let home = std::env::var("HOME").unwrap_or_else(|_| "~".into());
    PathBuf::from(home)
}

#[cfg(unix)]
pub fn save_config(config: &Config, path: &Path) -> Result<(), ConfigError> {
    let toml = toml::to_string_pretty(config).map_err(|e| ConfigError::Parse(e.to_string()))?;

    // Ensure parent directories exist
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }

    fs::write(path, toml).map_err(ConfigError::Io)
}

#[cfg(unix)]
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
    fn test_unix_config_roundtrip() {
        let temp_dir = tempdir().unwrap();
        let config_path = temp_dir.path().join("config.toml");

        let mut config = Config::new();
        config.set_instrument(
            "test_instrument".to_string(),
            ConfigValue::Path(PathBuf::from("/test/path")),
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
