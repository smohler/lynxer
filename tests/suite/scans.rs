//! What an import keeps of the destination's methods (`.lynxer/assigned.toml`,
//! tests/features/import/update.feature): a method whose size and
//! modification time still match is taken from the cache without being
//! hashed, and one that changed is hashed again.
use lynxer::import::bundle::{plan, remember};
use lynxer::mock::run::{run, Args};
use lynxer::model::receipt::{Scans, SCANS};
use std::path::Path;

const METHOD: &str = "Methods/Workflow 96SV 01.met";

fn fleet(out: &Path) -> std::path::PathBuf {
    let args = Args {
        seed: 50,
        instruments: 2,
        methods: 2,
        out: out.to_path_buf(),
        zip: false,
        with: vec!["runnable,references,head=96SV,template=workflow".to_string()],
        cover: false,
        seed_name: false,
        fleet: false,
    };
    run(&args).unwrap();
    let (bytes, _) = lynxer::export::export(&out.join("MK100"), "Workflow 96SV 01.met").unwrap();
    let bundle = out.join("v1.bdl");
    std::fs::write(&bundle, bytes).unwrap();
    bundle
}

fn digest(bytes: &[u8]) -> String {
    use sha2::{Digest, Sha256};
    Sha256::digest(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

fn kept(dest: &Path) -> Scans {
    toml::from_str(&std::fs::read_to_string(dest.join(SCANS)).unwrap()).unwrap()
}

#[test]
fn an_unchanged_method_is_not_hashed_again() {
    let out = tempfile::tempdir().unwrap();
    let bundle = fleet(out.path());
    let dest = out.path().join("MK200");
    let first = plan(&bundle, &dest).unwrap();
    assert!(
        first.scans.seen.contains_key(METHOD),
        "{:?}",
        first.scans.seen.keys()
    );
    remember(&dest, &first).unwrap();
    // Plant a digest no file has: only a lookup by size and time finds it.
    let mut planted = kept(&dest);
    let seen = planted.seen.get_mut(METHOD).unwrap();
    seen.digest = "planted".to_string();
    let names = ["Planted".to_string()].into_iter().collect();
    planted.methods.insert("planted".to_string(), names);
    std::fs::write(dest.join(SCANS), toml::to_string(&planted).unwrap()).unwrap();
    let again = plan(&bundle, &dest).unwrap();
    assert_eq!(again.scans.seen[METHOD].digest, "planted");
    assert!(again.scans.methods["planted"].contains("Planted"));
}

#[test]
fn a_changed_method_is_hashed_again() {
    let out = tempfile::tempdir().unwrap();
    let bundle = fleet(out.path());
    let dest = out.path().join("MK200");
    let first = plan(&bundle, &dest).unwrap();
    remember(&dest, &first).unwrap();
    let path = dest.join(METHOD);
    let mut bytes = std::fs::read(&path).unwrap();
    bytes.extend_from_slice(b"\r\n");
    std::fs::write(&path, &bytes).unwrap();
    let again = plan(&bundle, &dest).unwrap();
    assert_eq!(again.scans.seen[METHOD].digest, digest(&bytes));
    assert_ne!(
        again.scans.seen[METHOD].digest,
        first.scans.seen[METHOD].digest
    );
}
