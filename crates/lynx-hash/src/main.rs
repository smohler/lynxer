//! `lynx-hash WORKSPACE... --out DIR`: each workspace (folder or export
//! zip) written into DIR with every name its lab chose hashed.
use clap::Parser;
use lynx_hash::model::{Key, Report};
use lynx_hash::{disk, hash};
use rand::RngCore;
use std::path::PathBuf;
use std::process::ExitCode;

/// Hash every name a lab chose in Lynx workspaces, so they can be shared.
#[derive(Parser)]
#[command(name = "lynx-hash", version)]
struct Args {
    /// Workspace folders or export zips; names hash alike across all of them.
    #[arg(required = true)]
    inputs: Vec<PathBuf>,
    /// Folder the hashed copies are written into, each under its own name.
    #[arg(long)]
    out: PathBuf,
    /// Secret the hashes are made from; the same salt hashes a name the
    /// same way again. Random when left out. Never share it.
    #[arg(long, env = "LYNX_HASH_SALT", hide_env_values = true)]
    salt: Option<String>,
    /// Also write which name became which replacement here (keep it private:
    /// it undoes the hashing).
    #[arg(long)]
    map: Option<PathBuf>,
    /// Also strip what the lab wrote besides names: script code (each
    /// script becomes a stub MM4 still runs), prose in Comment, Show
    /// Message, Abort and User Input steps, data files in lab folders, and
    /// words in the part of a built name the run fills in.
    #[arg(long)]
    strip: bool,
}

fn main() -> ExitCode {
    let args = Args::parse();
    match run(&args) {
        Ok(report) if report.clean() => ExitCode::SUCCESS,
        Ok(_) => ExitCode::from(2),
        Err(e) => {
            eprintln!("lynx-hash: {e}");
            ExitCode::FAILURE
        }
    }
}

fn run(args: &Args) -> Result<Report, Box<dyn std::error::Error>> {
    let salt = args.salt.clone().unwrap_or_else(|| {
        let mut bytes = [0u8; 16];
        rand::thread_rng().fill_bytes(&mut bytes);
        bytes.iter().map(|b| format!("{b:02x}")).collect()
    });
    let trees = args.inputs.iter().map(|p| disk::read(p));
    let trees = trees.collect::<Result<Vec<_>, _>>()?;
    let mut key = Key::new(&salt);
    let (hashed, report) = hash(&trees, &mut key, args.strip);
    for tree in &hashed {
        println!("wrote {}", disk::write(tree, &args.out)?.display());
    }
    if let Some(path) = &args.map {
        let lines = key.made.iter().map(|(t, n)| format!("{t}\t{n}\n"));
        std::fs::write(path, lines.collect::<String>())?;
    }
    print(&report);
    Ok(report)
}

fn print(report: &Report) {
    let (v, n, f) = report.hashed;
    println!("hashed {v} variables, {n} names, {f} file and folder names");
    let lists = [
        (
            "kept as it is (defined outside these inputs, or found by part)",
            &report.kept,
        ),
        ("dropped", &report.dropped),
        ("not read, copied as it was", &report.unread),
        ("still unhashed", &report.leaks),
        ("still in the text", &report.traces),
        ("still in the text, maybe as a word", &report.words),
        ("clash", &report.clashes),
    ];
    for (what, list) in lists {
        for item in list {
            println!("{what}: {item}");
        }
    }
}
