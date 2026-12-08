//! `lynxer mock`: seed in, instruments and methods out.
use crate::mock::dims::{self, With};
use crate::mock::errors::MockError;
use crate::mock::method::{self, Template};
use crate::mock::{cover, instrument, write};
use crate::model::mock::Dimensions;
use rand::rngs::StdRng;
use rand::{RngCore, SeedableRng};
use std::path::PathBuf;

pub struct Args {
    pub seed: u64,
    pub instruments: usize,
    pub methods: usize,
    pub out: PathBuf,
    pub zip: bool,
    pub with: Vec<String>,
    pub cover: bool,
    /// Name instruments after the seed instead of MK100, MK200, ...
    pub seed_name: bool,
    /// Independent instruments (no sibling rules) sharing one system set,
    /// so a whole fleet installs into one MM4.
    pub fleet: bool,
}

pub struct Written {
    pub name: String,
    pub path: PathBuf,
    pub dims: Dimensions,
}

pub struct Summary {
    pub seed: u64,
    pub methods: usize,
    pub written: Vec<Written>,
    /// The `--cover` table, when asked for.
    pub coverage: Option<String>,
}

pub fn run(args: &Args) -> Result<Summary, MockError> {
    let most = if args.fleet { 99 } else { 9 };
    if !(1..=most).contains(&args.instruments) {
        return Err(MockError::Instruments(args.instruments));
    }
    let with = With::parse(&args.with)?;
    let template = with.value("template").map(Template::parse).transpose()?;
    std::fs::create_dir_all(&args.out)?;
    let mut written: Vec<Written> = Vec::new();
    let mut methods = 0;
    let mut shared: Option<Vec<crate::model::mock::SystemDefs>> = None;
    for k in 1..=args.instruments {
        // One stream per instrument, so instrument k never depends on how
        // many others were asked for.
        let own = own_seed(args, k);
        let stream = if args.fleet { 1 } else { k as u64 };
        let seed = own.wrapping_mul(0x9E37_79B9_7F4A_7C15).wrapping_add(stream);
        let mut rng = StdRng::seed_from_u64(seed);
        let mut dims = dims::sample(&mut rng, &with)?;
        match (args.fleet, written.first()) {
            (true, Some(first)) => dims.sysdefs = first.dims.sysdefs,
            (true, None) => {}
            (false, first) => crate::mock::sibling::pair(first.map(|w| &w.dims), &with, &mut dims)?,
        }
        if args.fleet && shared.is_none() {
            let mut fleet = StdRng::seed_from_u64(args.seed ^ 0xF1EE_7000);
            shared = Some(crate::mock::tips::fleet_system(&mut fleet, &dims));
        }
        if args.cover {
            cover::apply(k, &mut dims);
        }
        let trio = args.fleet && with.flag("exchange");
        let template = match trio && crate::mock::stamp::exchange(k, args.seed, &mut dims) {
            true => Some(Template::Stamp),
            false => template,
        };
        let name = match (args.seed_name, k) {
            (false, _) => format!("MK{k}00"),
            (true, _) if args.fleet => format!("MK{own}"),
            (true, 1) => format!("MK{}", args.seed),
            (true, _) => format!("MK{}-{k}", args.seed),
        };
        let mut inst = instrument::build(&mut rng, &name, dims, shared.clone());
        // Siblings write one ProgramData: the rest use the first one's set.
        if !args.fleet && shared.is_none() {
            shared = Some(inst.system.clone());
        }
        for i in 1..=args.methods {
            let generated = method::generate(&mut rng, &inst, i, template);
            // Later methods see (and may reuse) what this one added to the table.
            let added = generated.variables.iter().cloned();
            inst.variables.variables.variable.extend(added);
            inst.methods.push(generated);
        }
        // Runnable workspaces carry what `Load Tool(<head>)` runs. Last draw
        // on this stream, so earlier values never shift.
        if inst.dims.runnable {
            inst.tool_methods = method::tool::methods(&mut rng, &inst);
        }
        inst.recent.files = inst
            .methods
            .iter()
            .map(|m| format!("{}.met", m.name))
            .collect();
        // `--methods` counts top-level methods; helpers come on top.
        methods += inst.methods.len();
        // Helper methods and Run Sub links draw from their own stream, so a
        // seed's other values never shift.
        let mut calls = StdRng::seed_from_u64(seed ^ 0xCA11_5000);
        method::calls::add(&mut calls, &mut inst, template);
        if inst.dims.tour {
            let mut tour = StdRng::seed_from_u64(seed ^ 0x70E4_0000);
            method::tour::add(&mut tour, &mut inst);
        }
        let path = write::write(&inst, &args.out, args.zip)?;
        written.push(Written {
            name,
            path,
            dims: inst.dims,
        });
    }
    let coverage = args.cover.then(|| cover::table(&written));
    Ok(Summary {
        seed: args.seed,
        methods,
        written,
        coverage,
    })
}

/// A fleet instrument's own seed: the first takes the fleet seed, the rest
/// draw theirs. It fixes the instrument's configs; its methods also follow
/// the shared system set, so the fleet seed rewrites them. Siblings share
/// the run's seed.
fn own_seed(args: &Args, k: usize) -> u64 {
    if !args.fleet || k == 1 {
        return args.seed;
    }
    let mut seeds = StdRng::seed_from_u64(args.seed ^ 0x5EED_0000);
    (2..=k)
        .map(|_| seeds.next_u64())
        .last()
        .unwrap_or(args.seed)
}
