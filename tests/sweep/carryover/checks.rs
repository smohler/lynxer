//! What an import leaves on the destination: bindings, assignments,
//! profiles, and the values imported methods read.
use super::flow::{flow, held, table};
use lynxer::model::method::MM4Method;
use lynxer::model::zip::ZipLoader;
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

fn methods(dest: &Path) -> Vec<(PathBuf, MM4Method)> {
    walkdir::WalkDir::new(dest.join("Methods"))
        .into_iter()
        .flatten()
        .filter(|e| e.path().extension().is_some_and(|x| x == "met"))
        .map(|e| {
            (
                e.path().to_path_buf(),
                MM4Method::from_file(e.path()).unwrap(),
            )
        })
        .collect()
}

pub fn check_installed(seed: u64, dest: &Path) {
    let speeds = dangling_axis_speeds(dest);
    assert!(
        speeds.is_empty(),
        "{}: axis speeds {speeds:?}",
        dest.display()
    );
    let data = ZipLoader::new(dest).unwrap().load_instrument().unwrap();
    let all = methods(dest);
    for (path, method) in &all {
        check_bindings(&data, path, method);
    }
    check_assignments(seed, dest, &all);
}

/// Every nest and labware a method's resource maps name exists on `data`;
/// the `WORKTABLESOURCETAG` stamp is not a nest MM4 offers.
fn check_bindings(data: &lynxer::model::zip::InstrumentData, path: &Path, method: &MM4Method) {
    use lynxer::model::configuration::worktable::WorktableKind;
    for map in &method.resource_maps {
        let kind = WorktableKind::from_name(&map.worktable_name);
        let wt = kind.and_then(|k| data.worktable(k)).unwrap();
        for stack in &map.stacks {
            let nest = &stack.location_name;
            let real = wt.location(nest).is_some() && !nest.starts_with("WORKTABLESOURCETAG");
            assert!(real, "{}: nest {nest}", path.display());
            for elem in stack.elements.iter().filter(|e| !e.labware_id.is_empty()) {
                let id = &elem.labware_id;
                let known = data.plate(id).is_some() || data.tipbox(id).is_some();
                assert!(known, "{}: labware {id}", path.display());
            }
        }
    }
}

/// MM4 keeps a value a method assigns in the workspace table, so no method
/// may read a table variable that another method assigns and it does not.
fn check_assignments(seed: u64, dest: &Path, all: &[(PathBuf, MM4Method)]) {
    let table = table(dest);
    let flows: Vec<(BTreeSet<String>, BTreeSet<String>)> =
        all.iter().map(|(_, m)| flow(m)).collect();
    for ((path, _), (read, own)) in all.iter().zip(&flows) {
        for var in read
            .iter()
            .filter(|v| table.contains_key(*v) && !own.contains(*v))
        {
            let writer = all
                .iter()
                .zip(&flows)
                .find(|(_, (_, assigns))| assigns.contains(var));
            assert!(
                writer.is_none(),
                "seed {seed}: {} reads table '{var}', which {} assigns",
                path.display(),
                writer.unwrap().0 .0.display()
            );
        }
    }
}

/// Axis speeds the workspace's motion profiles name that it does not define.
fn dangling_axis_speeds(dir: &Path) -> Vec<String> {
    use lynxer::model::traits::MM4File;
    use lynxer::model::user::motion::{AxisSpeedCollection, MotionProfileCollection};
    let motion = MotionProfileCollection::from_file(dir.join("User.MotionProfile.config")).unwrap();
    let speeds = AxisSpeedCollection::from_file(dir.join("User.AxisSpeed.config")).unwrap();
    let have: Vec<String> = speeds.speeds.into_iter().map(|s| s.name).collect();
    motion
        .profiles
        .into_iter()
        .flat_map(|p| [p.x, p.y, p.z, p.z_extend, p.z_retract])
        .filter(|s| !s.is_empty() && !have.contains(s))
        .collect()
}

/// Each imported method reads, on the destination, the value it read on the
/// source: the destination table holds every variable it reads, with the
/// source's value, unless that value names a nest the import moved.
pub fn check_variables(src: &Path, dest: &Path, tree: &[String]) {
    let (ours, theirs) = (table(src), table(dest));
    let nests = ZipLoader::new(src).unwrap().load_instrument().unwrap();
    let is_nest = |v: &str| {
        nests
            .worktables
            .iter()
            .any(|(_, wt)| wt.location(v).is_some())
    };
    let source = src.file_name().unwrap().to_string_lossy().to_string();
    for path in tree {
        let renamed = path.replace(".met", &format!(" ({source}).met"));
        let installed = [renamed.as_str(), path.as_str()].map(|p| dest.join(p));
        let at = installed.iter().find(|p| p.is_file()).expect("installed");
        for var in flow(&MM4Method::from_file(at).unwrap()).0 {
            let home = var.strip_suffix(&format!("_{source}")).unwrap_or(&var);
            let Some(value) = held(&ours, home) else {
                continue;
            };
            let here = held(&theirs, &var);
            let same = here == Some(value) || (here.is_some() && is_nest(value));
            let shown = at.display();
            assert!(
                same,
                "{shown}: '{var}' is {here:?} here, {value:?} on {source}"
            );
        }
    }
}
