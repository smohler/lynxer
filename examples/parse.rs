//! Time the method parser: `cargo run --release --example parse -- N PATH...`
//! parses every .met under the paths N times and prints MB/s. With
//! `SUMS=file` it also writes a digest of each parse result, so two
//! parser versions can be checked for identical output with `cmp`.
use std::path::{Path, PathBuf};

fn walk(p: &Path, out: &mut Vec<PathBuf>) {
    if p.is_dir() {
        let mut v: Vec<_> = std::fs::read_dir(p)
            .unwrap()
            .flatten()
            .map(|e| e.path())
            .collect();
        v.sort();
        v.iter().for_each(|q| walk(q, out));
    } else if p.extension().is_some_and(|e| e.eq_ignore_ascii_case("met")) {
        out.push(p.to_path_buf());
    }
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let n: usize = a[1].parse().unwrap();
    let mut files = Vec::new();
    a[2..].iter().for_each(|p| walk(Path::new(p), &mut files));
    let texts: Vec<(PathBuf, String)> = files
        .into_iter()
        .filter_map(|f| {
            let t = String::from_utf8(std::fs::read(&f).ok()?).ok()?;
            Some((f, t.trim_start_matches('\u{feff}').to_string()))
        })
        .collect();
    let bytes: usize = texts.iter().map(|(_, t)| t.len()).sum();
    let mut sums = Vec::new();
    for (f, t) in &texts {
        let r = lynxer::model::method::MM4Method::from_str(t);
        let d = format!("{r:?}");
        sums.push(format!("{} {:016x}", f.display(), fxhash(d.as_bytes())));
    }
    std::fs::write(
        std::env::var("SUMS").unwrap_or("/dev/null".into()),
        sums.join("\n"),
    )
    .unwrap();
    let t0 = std::time::Instant::now();
    for _ in 0..n {
        for (_, t) in &texts {
            std::hint::black_box(lynxer::model::method::MM4Method::from_str(t).ok());
        }
    }
    let s = t0.elapsed().as_secs_f64();
    eprintln!(
        "{} methods, {:.1} MB, {:.1} ms per round, {:.0} MB/s",
        texts.len(),
        bytes as f64 / 1e6,
        s * 1000.0 / n as f64,
        bytes as f64 * n as f64 / s / 1e6
    );
}

fn fxhash(b: &[u8]) -> u64 {
    b.iter().fold(0xcbf29ce484222325u64, |h, &x| {
        (h ^ x as u64).wrapping_mul(0x100000001b3)
    })
}
