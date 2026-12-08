//! Hardware schemas for `src/mock/parts.rs`: every `Lynx.config` component
//! and Warp3 file in the fixtures, grouped by role and reduced to the most
//! frequent key set, each key carrying its most frequent value.
use super::common::{zip_path, ZIPS};
use super::{bump, top, Counter};
use lynxer::model::configuration::hardware::{Component, Hardware};
use lynxer::model::configuration::warp3::Warp3Config;
use lynxer::model::traits::MM4File;
use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::io::Read as _;

#[derive(Default)]
struct Tally {
    schemas: BTreeMap<Vec<String>, usize>,
    values: BTreeMap<String, Counter>,
}

impl Tally {
    fn add(&mut self, record: &BTreeMap<String, String>) {
        *self
            .schemas
            .entry(record.keys().cloned().collect())
            .or_insert(0) += 1;
        for (k, v) in record {
            bump(self.values.entry(k.clone()).or_default(), v.clone());
        }
    }

    fn reduce(&self) -> Vec<(String, String)> {
        let max = self.schemas.values().max().copied().unwrap_or(0);
        let keys = self.schemas.iter().find(|(_, n)| **n == max).unwrap().0;
        keys.iter()
            .map(|k| (k.clone(), top(&self.values[k]).unwrap()))
            .collect()
    }
}

pub type Schemas = Vec<(String, Vec<(String, String)>)>;

pub struct Parts {
    pub components: Schemas,
    pub warp3: Schemas,
    pub config_dir: String,
    pub delay: String,
}

/// Warp3 role of a `Configuration/*.xml` file name; backups and copies drop out.
pub fn warp3_role(file: &str) -> Option<String> {
    let stem = file.strip_suffix(".xml")?;
    if stem.contains(".bak") || stem.contains("Copy") || stem.contains(".old") {
        return None;
    }
    let axis = stem.strip_suffix(" Axis").filter(|a| a.len() == 2);
    match axis {
        Some(a) => Some(format!("{} Axis", &a[..1])),
        None if stem.starts_with("BarCode Z") || stem == "MultiTool" || stem.ends_with(" Head") => {
            Some(stem.to_string())
        }
        None => None,
    }
}

fn component_roles(hw: &Hardware) -> Vec<(String, &Component)> {
    let mut out: Vec<(String, &Component)> = Vec::new();
    let field = |c: &Component, k: &str| c.get(k).cloned().unwrap_or_default();
    out.extend(
        hw.gantry_robot_arms
            .iter()
            .map(|c| ("GantryRobotArm".into(), c)),
    );
    for axis in &hw.axes {
        let role = warp3_role(&field(axis, "IniFile")).unwrap_or_else(|| "?".into());
        out.push((format!("Axis:{role}"), axis));
    }
    for tool in &hw.pipette_tools {
        let name = field(tool, "Name");
        let base = name.split('_').next().unwrap_or(&name).to_string();
        let known = lynxer::model::mock::Head::parse(&base).is_some()
            || lynxer::model::rig::Rod::parse(&base).is_some();
        if known {
            out.push((format!("PipetteTool:{base}"), tool));
        }
    }
    out.extend(hw.grippers.iter().map(|c| ("Gripper".into(), c)));
    out.extend(
        hw.barcode_reader
            .iter()
            .map(|c| ("BarcodeReader".into(), c)),
    );
    out.extend(hw.io_board.iter().map(|c| ("IOBoard".into(), c)));
    out.push(("LightTower".into(), &hw.light_tower));
    out
}

/// File stem of an integration device's config (`LiCONiC.config`,
/// `Lunatic.config`, `Bioshake.config`): component records beside Lynx.config.
fn device_stem<'a>(path: &str, file: &'a str, text: &str) -> Option<&'a str> {
    let stem = file.strip_suffix(".config")?;
    let copy = stem.contains(".bak") || stem.contains("Copy") || stem.contains(".old");
    (path.contains("/Configuration/") && !stem.starts_with("Lynx.") && !copy)
        .then_some(stem)
        .filter(|_| text.contains("<Component>"))
}

/// Each `<Component>` record of a device config as its simple child elements.
fn device_components(text: &str) -> Vec<BTreeMap<String, String>> {
    let bodies = text.split("<Component>").skip(1);
    bodies
        .filter_map(|c| c.split("</Component>").next())
        .map(|body| {
            let mut out = BTreeMap::new();
            let mut rest = body;
            while let Some((name, tail)) = rest.split_once('<').and_then(|(_, t)| t.split_once('>'))
            {
                let name = name.trim();
                match tail.split_once(&format!("</{name}")) {
                    Some((value, after)) if !name.starts_with('/') => {
                        out.insert(name.to_string(), value.trim().to_string());
                        rest = after.split_once('>').map_or("", |(_, r)| r);
                    }
                    _ => rest = tail,
                }
            }
            out
        })
        .collect()
}

pub fn extract() -> Parts {
    let mut components: BTreeMap<String, Tally> = BTreeMap::new();
    let mut warp3: BTreeMap<String, Tally> = BTreeMap::new();
    let (mut dirs, mut delays) = (Counter::new(), Counter::new());
    for name in ZIPS {
        let file = std::fs::File::open(zip_path(name)).unwrap();
        let mut archive = zip::ZipArchive::new(file).unwrap();
        for i in 0..archive.len() {
            let mut entry = archive.by_index(i).unwrap();
            let path = entry.name().to_string();
            let mut bytes = Vec::new();
            entry.read_to_end(&mut bytes).unwrap();
            let text = String::from_utf8_lossy(&bytes).to_string();
            let file = path.rsplit('/').next().unwrap_or_default();
            if path.ends_with("/ConcurrentDelay.txt") {
                bump(&mut delays, text);
            } else if path.ends_with("/Configuration/Lynx.config") {
                let hw = Hardware::from_str(&text).expect("Lynx.config parses");
                bump(&mut dirs, hw.config_dir.clone());
                for (role, c) in component_roles(&hw) {
                    components.entry(role).or_default().add(c);
                }
            } else if let Some(stem) = device_stem(&path, file, &text) {
                for record in device_components(&text) {
                    components
                        .entry(format!("Device:{stem}"))
                        .or_default()
                        .add(&record);
                }
            } else if path.contains("/Configuration/") {
                if let Some(role) = warp3_role(file) {
                    let w = Warp3Config::from_str(&text).expect("Warp3 parses");
                    warp3.entry(role).or_default().add(&w.0);
                }
            }
        }
    }
    let reduce = |m: BTreeMap<String, Tally>| m.into_iter().map(|(r, t)| (r, t.reduce())).collect();
    Parts {
        components: reduce(components),
        warp3: reduce(warp3),
        config_dir: top(&dirs).unwrap(),
        delay: top(&delays).unwrap(),
    }
}

const HEADER: &str = "//! Generated from tests/data/instruments by tests/catalog. Do not edit;
//! run `cargo test --test catalog regenerate_catalog -- --ignored`.
//!
//! Hardware schemas: every `Lynx.config` component role and Warp3 file role
//! in the fleet, with each key's most frequent value.
use crate::model::catalog::Part;

pub fn component(role: &str) -> Option<&'static Part> {
    COMPONENTS.iter().find(|p| p.role == role)
}

pub fn warp3(role: &str) -> Option<&'static Part> {
    WARP3.iter().find(|p| p.role == role)
}

";

fn table(s: &mut String, name: &str, schemas: &Schemas) {
    let _ = writeln!(s, "#[rustfmt::skip]\npub static {name}: &[Part] = &[");
    for (role, keys) in schemas {
        let _ = writeln!(s, "    Part {{ role: {role:?}, keys: &[");
        for (k, v) in keys {
            let _ = writeln!(s, "        ({k:?}, {v:?}),");
        }
        s.push_str("    ] },\n");
    }
    s.push_str("];\n");
}

pub fn render(parts: &Parts) -> String {
    let mut s = HEADER.to_string();
    let _ = writeln!(s, "pub static CONFIG_DIR: &str = {:?};", parts.config_dir);
    let _ = writeln!(
        s,
        "pub static CONCURRENT_DELAY: &str = {:?};\n",
        parts.delay
    );
    table(&mut s, "COMPONENTS", &parts.components);
    s.push('\n');
    table(&mut s, "WARP3", &parts.warp3);
    s
}

fn parts_path() -> std::path::PathBuf {
    std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("src/mock/parts.rs")
}

pub fn regenerate() {
    std::fs::write(parts_path(), render(&extract())).expect("write src/mock/parts.rs");
}

#[test]
fn parts_match_fixtures() {
    let committed = std::fs::read_to_string(parts_path()).expect("read src/mock/parts.rs");
    assert!(
        committed == render(&extract()),
        "src/mock/parts.rs drifted from the fixtures; run `cargo test --test catalog regenerate_catalog -- --ignored`"
    );
}
