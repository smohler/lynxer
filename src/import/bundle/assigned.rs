//! Variables the destination's methods assign. Parsing every method of a
//! large workspace is most of an import's time, so what each method assigns
//! is kept in the workspace (`.lynxer/assigned.toml`) by the method file's
//! SHA-256 and only a method that changed since is parsed again. Hashing a
//! large workspace costs as much again, so a method whose size and
//! modification time still match what was kept is not hashed either.
use super::disk;
use super::errors::InstallError;
use crate::export::files::text;
use crate::export::manifest::digest;
use crate::model::bundle::Entry;
use crate::model::install::Side;
use crate::model::method::MM4Method;
use crate::model::receipt::{Scans, Seen, SCANS};
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

const VERSION: &str = env!("CARGO_PKG_VERSION");

/// On a filesystem that keeps whole (or two) seconds (FAT, some network
/// shares) a file changed this recently could change again within the same
/// tick without its size or time moving, so its metadata is not kept. A
/// time with a fraction of a second (APFS, NTFS, ext4) is trusted at once:
/// in `mm4::shuffle` each import lands well inside two seconds of the last.
const SETTLED: Duration = Duration::from_secs(2);

/// What this lynxer kept in `dest`; nothing when the file is absent,
/// unreadable or another version's.
fn read(dest: &Path) -> Scans {
    let kept = std::fs::read_to_string(dest.join(SCANS)).ok();
    let kept: Option<Scans> = kept.and_then(|t| toml::from_str(&t).ok());
    kept.filter(|s| s.lynxer == VERSION).unwrap_or_default()
}

/// A method MM4 could not load assigns nothing.
fn parse(entry: &Entry) -> BTreeSet<String> {
    let method = text(entry).ok().and_then(|t| MM4Method::from_str(t).ok());
    method
        .map(|m| crate::export::uses::uses(&[m]).assigned)
        .unwrap_or_default()
}

/// Size and modification time of `path` under `dest`, when settled.
fn stat(dest: &Path, path: &str) -> Option<(u64, u64)> {
    let meta = std::fs::metadata(dest.join(path)).ok()?;
    let modified = meta.modified().ok()?;
    let since = modified.duration_since(UNIX_EPOCH).ok()?;
    let fine = since.subsec_nanos() != 0;
    let settled = fine || SystemTime::now().duration_since(modified).ok()? >= SETTLED;
    settled.then_some((meta.len(), u64::try_from(since.as_nanos()).ok()?))
}

/// The method at `path` as read from `side`; empty when it cannot be.
fn entry(side: &Side, path: &str) -> Entry {
    let bytes = disk::bytes(side, path).unwrap_or_default();
    Entry {
        path: path.to_string(),
        bytes,
    }
}

/// The method's digest: the kept one when its file is unchanged, without
/// reading it; else hashed, with the method as read.
fn key(kept: &Scans, side: &Side, path: &str, stat: Option<(u64, u64)>) -> (String, Option<Entry>) {
    let same = |s: &&Seen| stat == Some((s.len, s.modified));
    if let Some(seen) = kept.seen.get(path).filter(same) {
        return (seen.digest.clone(), None);
    }
    let read = entry(side, path);
    (digest(&read.bytes), Some(read))
}

/// Every variable the methods of `side` assign, and the scans to keep:
/// one per method there now.
pub fn assigned(dest: &Path, side: &Side) -> (BTreeSet<String>, Scans) {
    let kept = read(dest);
    let mut now = Scans {
        lynxer: VERSION.to_string(),
        ..Scans::default()
    };
    let mut all = BTreeSet::new();
    for path in disk::methods(side) {
        let stat = stat(dest, &path);
        let (key, read) = key(&kept, side, &path, stat);
        let names = match kept.methods.get(&key) {
            Some(names) => names.clone(),
            None => parse(&read.unwrap_or_else(|| entry(side, &path))),
        };
        all.extend(names.iter().cloned());
        if let Some((len, modified)) = stat {
            let digest = key.clone();
            let seen = Seen {
                len,
                modified,
                digest,
            };
            now.seen.insert(path, seen);
        }
        now.methods.insert(key, names);
    }
    (all, now)
}

/// Keep `scans` in the workspace; None when it already holds them.
pub fn write(dest: &Path, scans: &Scans) -> Result<Option<PathBuf>, InstallError> {
    if scans.methods.is_empty() || read(dest) == *scans {
        return Ok(None);
    }
    let text = toml::to_string(scans).map_err(|e| InstallError::Receipt(e.to_string()))?;
    let path = dest.join(SCANS);
    std::fs::create_dir_all(path.parent().expect("under .lynxer"))?;
    std::fs::write(&path, text)?;
    Ok(Some(path))
}
