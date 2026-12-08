//! Files of one instrument: XML with the fleet's preludes, laid out as a
//! live folder or a zip export, plus optional clutter.
use crate::mock::errors::MockError;
use crate::model::mock::Instrument;
use crate::model::user::plate::Plates;
use serde::Serialize;
use std::io::Write as _;
use std::path::{Path, PathBuf};
use zip::write::SimpleFileOptions;

/// The prelude real exports put before the root element.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Prelude {
    /// `<?xml version="1.0" encoding="utf-8"?>`: user and workspace configs.
    Utf8,
    /// `<?xml version="1.0" encoding="utf-16"?>` over utf-8 bytes: worktables, InitializeOrder.
    Utf16,
    /// No declaration, a byte order mark: methods.
    Method,
}

pub fn xml<T: Serialize>(value: &T, prelude: Prelude, quirks: bool) -> Result<Vec<u8>, MockError> {
    let mut body = String::new();
    let mut serializer = quick_xml::se::Serializer::new(&mut body);
    serializer.indent(' ', 2);
    value.serialize(serializer)?;
    let declaration = match prelude {
        Prelude::Utf8 => "<?xml version=\"1.0\" encoding=\"utf-8\"?>\n",
        Prelude::Utf16 => "<?xml version=\"1.0\" encoding=\"utf-16\"?>\n",
        Prelude::Method => "",
    };
    let bom = if quirks || prelude == Prelude::Method {
        "\u{feff}"
    } else {
        ""
    };
    Ok(format!("{bom}{declaration}{body}").into_bytes())
}

/// Every file of the instrument as (path inside the export, bytes), sorted.
pub fn files(inst: &Instrument) -> Result<Vec<(String, Vec<u8>)>, MockError> {
    let (q, r) = (inst.dims.quirks, &inst.root);
    let mut out = vec![
        (
            format!("{r}/Workspace.config"),
            xml(&inst.workspace, Prelude::Utf8, q)?,
        ),
        (
            format!("{r}/WorkspaceSettings.config"),
            xml(&inst.settings, Prelude::Utf8, q)?,
        ),
        (
            format!("{r}/WorkspaceVariables.config"),
            xml(&inst.variables, Prelude::Utf8, q)?,
        ),
        (
            format!("{r}/WorkspaceIoLabels.config"),
            xml(&inst.iolabels, Prelude::Utf8, q)?,
        ),
        (
            format!("{r}/WorkspaceRecentFiles.config"),
            xml(&inst.recent, Prelude::Utf8, q)?,
        ),
        (
            format!("{r}/CustomScriptReferences.config"),
            xml(&inst.scripts, Prelude::Utf8, q)?,
        ),
        (
            format!("{r}/InitializeOrder.xml"),
            xml(&inst.init_order, Prelude::Utf16, q)?,
        ),
        (
            format!("{r}/User.Labware.config"),
            xml(&inst.plates, Prelude::Utf8, q)?,
        ),
        (
            format!("{r}/User.TipboxType.config"),
            xml(&inst.tipboxes, Prelude::Utf8, q)?,
        ),
        (
            format!("{r}/User.TipType.config"),
            xml(&inst.tips, Prelude::Utf8, q)?,
        ),
        (
            format!("{r}/User.WasteType.config"),
            xml(&waste(), Prelude::Utf8, q)?,
        ),
        (
            format!("{r}/User.PipetteScheme.config"),
            xml(&inst.schemes, Prelude::Utf8, q)?,
        ),
        (
            format!("{r}/User.VVPPressure.config"),
            xml(&inst.pressures, Prelude::Utf8, q)?,
        ),
        (
            format!("{r}/User.MotionProfile.config"),
            xml(&inst.motions, Prelude::Utf8, q)?,
        ),
        (
            format!("{r}/User.AxisSpeed.config"),
            xml(&inst.axis_speeds, Prelude::Utf8, q)?,
        ),
        (
            format!("{r}/User.GripperSpeed.config"),
            xml(&inst.gripper_speeds, Prelude::Utf8, q)?,
        ),
        (
            format!("{r}/Configuration/Lynx.TipLoadDepthFile.txt"),
            xml(&inst.tip_load_depths, Prelude::Utf8, q)?,
        ),
    ];
    out.push((
        format!("{r}/Configuration/Lynx.config"),
        xml(&inst.hardware, Prelude::Utf8, true)?,
    ));
    out.extend(crate::mock::devices::files(&inst.dims, r));
    for (file, config) in &inst.warp3 {
        out.push((
            format!("{r}/Configuration/{file}"),
            xml(config, Prelude::Utf8, q)?,
        ));
    }
    out.push((
        format!("{r}/ConcurrentDelay.txt"),
        crate::mock::parts::CONCURRENT_DELAY.as_bytes().to_vec(),
    ));
    for (kind, worktable, filter) in &inst.worktables {
        let base = format!("{r}/Configuration/Lynx.{}.Worktable", kind.as_str());
        out.push((format!("{base}.config"), xml(worktable, Prelude::Utf16, q)?));
        out.push((
            format!("{base}.ToolFilter.config"),
            xml(filter, Prelude::Utf8, q)?,
        ));
    }
    for defs in &inst.system {
        let suffix = if defs.decoy { "_old" } else { "" };
        let base = format!("ProgramData/Labware/{}", defs.stem);
        out.push((
            format!("{base}.TipType{suffix}.config"),
            xml(&defs.tips, Prelude::Utf8, false)?,
        ));
        out.push((
            format!("{base}.TipboxType{suffix}.config"),
            xml(&defs.tipboxes, Prelude::Utf8, false)?,
        ));
    }
    for generated in &inst.methods {
        let body = |m: &crate::model::method::MM4Method| -> Result<Vec<u8>, MockError> {
            Ok(format!("\u{feff}{}", m.to_xml_string()).into_bytes())
        };
        out.push((
            format!("{r}/Methods/{}.met", generated.name),
            body(&generated.method)?,
        ));
        for stem in &generated.scripts {
            out.push((
                format!("{r}/Scripts/{stem}.cs"),
                crate::mock::script::script(stem).into_bytes(),
            ));
        }
    }
    for (stem, method) in &inst.tool_methods {
        // Lynx.config may name a subfolder (`MagRod\Load96-MagRod`, LM1800).
        let stem = stem.replace('\\', "/");
        out.push((
            format!("{r}/Methods/{stem}.met"),
            format!("\u{feff}{}", method.to_xml_string()).into_bytes(),
        ));
    }
    if inst.dims.clutter {
        out.extend(clutter(r)?);
    }
    out.sort_by(|a, b| a.0.cmp(&b.0));
    // Methods of one template share their scripts: write each once.
    out.dedup_by(|a, b| a.0 == b.0);
    Ok(out)
}

fn waste() -> Plates {
    Plates {
        version: Some("0.00".to_string()),
        plates: None,
    }
}

/// Scripts, Output, Worklists and a nested backup zip, like real exports.
fn clutter(root: &str) -> Result<Vec<(String, Vec<u8>)>, MockError> {
    let backup = zip_bytes(
        &[("readme.txt".to_string(), b"backup of a backup\n".to_vec())],
        &[],
    )?;
    Ok(vec![
        (
            format!("{root}/Scripts/hello.cs"),
            b"// generated script placeholder\n".to_vec(),
        ),
        (
            format!("{root}/Output/last-run.log"),
            b"run complete\n".to_vec(),
        ),
        (
            format!("{root}/Worklists/plates.csv"),
            b"plate,barcode\n".to_vec(),
        ),
        (format!("{root}/Backups/backup.zip"), backup),
    ])
}

/// Deterministic zip: fixed timestamps and permissions, entries in order.
fn zip_bytes(files: &[(String, Vec<u8>)], dirs: &[String]) -> Result<Vec<u8>, MockError> {
    let mut cursor = std::io::Cursor::new(Vec::new());
    {
        let mut writer = zip::ZipWriter::new(&mut cursor);
        let options = SimpleFileOptions::default()
            .last_modified_time(zip::DateTime::default())
            .unix_permissions(0o644);
        for dir in dirs {
            writer.add_directory(dir, options)?;
        }
        for (name, bytes) in files {
            writer.start_file(name, options)?;
            writer.write_all(bytes)?;
        }
        writer.finish()?;
    }
    Ok(cursor.into_inner())
}

/// Write the instrument under `out`: `<out>/<root>/...` plus `ProgramData/`,
/// or `<out>/<name>.zip` holding the same tree. Returns what was written.
pub fn write(inst: &Instrument, out: &Path, zip: bool) -> Result<PathBuf, MockError> {
    let files = files(inst)?;
    let methods_dir = format!("{}/Methods/", inst.root);
    if zip {
        let path = out.join(format!("{}.zip", inst.name));
        std::fs::write(&path, zip_bytes(&files, &[methods_dir])?)?;
        return Ok(path);
    }
    for (rel, bytes) in &files {
        let path = out.join(rel);
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::write(path, bytes)?;
    }
    std::fs::create_dir_all(out.join(&methods_dir))?;
    Ok(out.join(&inst.root))
}
