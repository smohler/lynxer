//! Time the import planner in one process, without starting lynxer per
//! import: `cargo run --release --example plan -- BUNDLE.bdl WORKSPACE N`.
//! Planning writes nothing, so it can repeat on the same workspace.
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let n: usize = a[3].parse().unwrap();
    let t = std::time::Instant::now();
    for _ in 0..n {
        let i = lynxer::import::bundle::plan(a[1].as_ref(), a[2].as_ref()).unwrap();
        std::hint::black_box(i);
    }
    eprintln!(
        "{:.1}ms per plan",
        t.elapsed().as_secs_f64() * 1000.0 / n as f64
    );
}
