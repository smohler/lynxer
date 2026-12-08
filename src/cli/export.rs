//! `lynxer export` and `lynxer alias`: the commands that name a workspace.
use crate::app::config::{Config, ConfigValue};
use crate::cli::ui;
use crate::export::ExportError;
use console::style;
use std::path::{Path, PathBuf};

/// A workspace path as given, or the path an instrument alias names.
pub fn instrument_path(name: &str) -> Result<PathBuf, ExportError> {
    let path = PathBuf::from(name);
    if path.exists() {
        return Ok(path);
    }
    Config::load()
        .ok()
        .and_then(|config| {
            config
                .get_instrument(name)
                .and_then(|v| v.as_path())
                .cloned()
        })
        .filter(|p| p.exists())
        .ok_or_else(|| ExportError::InstrumentNotFound(name.to_string()))
}

/// The bundle's file name: the method's, whitespace as underscores.
pub fn bundle_name(method: &str) -> String {
    let stem = Path::new(method)
        .file_stem()
        .unwrap_or_default()
        .to_string_lossy();
    let name: String = stem
        .chars()
        .map(|c| if c.is_whitespace() { '_' } else { c })
        .collect();
    format!("{name}.bdl")
}

/// Write the bundle of `method` from `instrument` to `out` (a file, a folder,
/// or the current folder when absent); exit 1 on failure.
pub fn export(method: &str, instrument: &str, out: Option<&Path>) {
    let out = match out {
        Some(dir) if dir.is_dir() || ends_in_separator(dir) => dir.join(bundle_name(method)),
        Some(file) => file.to_path_buf(),
        None => PathBuf::from(bundle_name(method)),
    };
    let out = out.as_path();
    ui::print_section_header("📦 EXPORT METHOD");
    let written = instrument_path(instrument).and_then(|path| {
        let (bytes, manifest) = crate::export::export(&path, method)?;
        let tree = manifest.tree;
        if let Some(parent) = out.parent().filter(|p| !p.as_os_str().is_empty()) {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::write(out, bytes)?;
        Ok(tree)
    });
    let tree = match written {
        Ok(tree) => tree,
        Err(ExportError::Blocking(findings)) => {
            for finding in &findings {
                println!("  [{}] {finding}", style("BLOCKING").red().bold());
            }
            ui::print_error("Export blocked; nothing written");
            std::process::exit(1);
        }
        Err(e) => {
            ui::print_error(&e.to_string());
            std::process::exit(1);
        }
    };
    for path in tree.methods.iter().chain(&tree.scripts) {
        println!("  + {path}");
    }
    for file in &tree.missing {
        ui::print_warning(&format!("Run Sub or Run Script target not found: {file}"));
    }
    ui::print_success(&format!(
        "{} methods, {} scripts -> {}",
        tree.methods.len(),
        tree.scripts.len(),
        style(out.display()).cyan()
    ));
}

/// Save `name` for a workspace path in the lynxer config.
pub fn alias(name: &str, path: &Path) {
    ui::print_section_header("🔖 CREATE ALIAS");
    ui::print_info(&format!("Creating alias: {}", style(name).cyan()));
    let mut config = Config::load().unwrap_or_default();
    let absolute = std::path::absolute(path).unwrap_or_else(|_| path.to_path_buf());
    ui::print_info(&format!("For instrument: {}", style(path.display()).cyan()));
    config.set_instrument(name.to_string(), ConfigValue::Path(absolute));
    if let Err(e) = config.save() {
        ui::print_error(&format!("Could not save alias '{name}': {e}"));
        std::process::exit(1);
    }
    ui::print_success(&format!("Instrument alias '{name}' created successfully!"));
}

/// `out/` or `out\`: a folder the bundle goes in, created if missing.
fn ends_in_separator(path: &Path) -> bool {
    path.to_string_lossy().ends_with(['/', '\\'])
}
