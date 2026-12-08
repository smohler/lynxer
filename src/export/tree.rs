//! The method tree under one method: every method it runs through Run Sub,
//! transitively, and every script a method of the tree runs.
use crate::export::errors::ExportError;
use crate::export::files::text;
use crate::model::bundle::{Files, Tree};
use crate::model::method::{MM4Method, Step};

/// The tree rooted at `start` (a path under `Methods/` or a unique file
/// name), with each method parsed. Paths compare case-insensitively, as on
/// the Windows machines MethodManager runs on.
pub fn tree(files: &Files, start: &str) -> Result<(Tree, Vec<MM4Method>), ExportError> {
    let first = find_start(files, start)?;
    let mut tree = Tree::default();
    let mut parsed = Vec::new();
    let mut queue = vec![first];
    while let Some(path) = queue.pop() {
        if tree.methods.contains(&path) {
            continue;
        }
        let entry = files.workspace.iter().find(|e| e.path == path);
        let method = MM4Method::from_str(text(entry.expect("found above"))?)?;
        for (command, file) in calls(&method) {
            let found = match command {
                Command::Sub => resolve(files, &file, &["Methods/", ""]),
                Command::Script => resolve(files, &file, &["Scripts/", "", "Methods/"]),
            };
            match (found, command) {
                (Some(p), Command::Sub) => queue.insert(0, p),
                (Some(p), Command::Script) if !tree.scripts.contains(&p) => tree.scripts.push(p),
                (Some(_), Command::Script) => {}
                (None, _) if !tree.missing.contains(&file) => tree.missing.push(file),
                (None, _) => {}
            }
        }
        tree.methods.push(path);
        parsed.push(method);
    }
    Ok((tree, parsed))
}

#[derive(Clone, Copy)]
enum Command {
    Sub,
    Script,
}

/// (kind, Filename) of every Run Sub and Run Script step with a literal file.
fn calls(method: &MM4Method) -> Vec<(Command, String)> {
    method
        .steps()
        .iter()
        .filter_map(|step| {
            let command = match step.command_name()?.as_str() {
                "Run Sub" => Command::Sub,
                "Run Script" => Command::Script,
                _ => return None,
            };
            Some((command, filename(step)?))
        })
        .collect()
}

pub(super) fn filename(step: &Step) -> Option<String> {
    let file = step.get_parameter("Filename")?.replace('\\', "/");
    (!file.trim().is_empty()).then_some(file)
}

/// The workspace path `file` names, tried under each base folder in turn.
pub(super) fn resolve(files: &Files, file: &str, bases: &[&str]) -> Option<String> {
    bases.iter().find_map(|base| {
        let want = format!("{base}{file}").to_lowercase();
        files
            .workspace
            .iter()
            .find(|e| e.path.to_lowercase() == want)
            .map(|e| e.path.clone())
    })
}

fn find_start(files: &Files, start: &str) -> Result<String, ExportError> {
    let start = start.replace('\\', "/");
    if let Some(path) = resolve(files, &start, &["Methods/"]) {
        return Ok(path);
    }
    let want = start.to_lowercase();
    let named: Vec<&str> = files
        .workspace
        .iter()
        .map(|e| e.path.as_str())
        .filter(|p| p.starts_with("Methods/"))
        .filter(|p| {
            p.rsplit('/')
                .next()
                .is_some_and(|n| n.to_lowercase() == want)
        })
        .collect();
    match named.as_slice() {
        [one] => Ok(one.to_string()),
        [] => Err(ExportError::MethodNotFound(start, files.root.clone())),
        many => Err(ExportError::MethodAmbiguous(
            start,
            files.root.clone(),
            many.join(", "),
        )),
    }
}
