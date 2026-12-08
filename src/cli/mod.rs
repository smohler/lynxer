// src/cli/mod.rs
mod export;
mod help;
mod install;
pub mod ui;

use clap::{Parser, Subcommand};
use std::path::PathBuf;

/// CLI module for the Lynxer application
/// This module handles command-line parsing and dispatching
/// Lynxer: A tool for deploying methods across Dynamic Devices Lynx liquid handlers
#[derive(Parser, Debug)]
#[clap(author, version, about, long_about = None)]
#[clap(name = "lynxer", bin_name = "lynxer")]
#[clap(after_help = help::MORE, after_long_help = help::ROOT)]
pub struct Cli {
    #[clap(subcommand)]
    pub command: Commands,
}

#[derive(Subcommand, Debug)]
pub enum Commands {
    /// Write a method and everything it needs from its workspace as a bundle
    #[clap(after_help = help::MORE, after_long_help = help::EXPORT)]
    Export {
        /// The method: a path under Methods/ or a unique file name
        #[clap(long)]
        method: String,
        /// Workspace folder, export zip, or instrument alias
        #[clap(long)]
        instrument: String,
        /// Bundle file, or a folder for it; the default name is the method's,
        /// whitespace as underscores (`Workflow_VVP96_01.bdl`)
        #[clap(long, value_parser)]
        out: Option<PathBuf>,
    },
    /// Install a bundle (`lynxer export`) into a workspace
    #[clap(after_help = help::MORE, after_long_help = help::IMPORT)]
    Import {
        /// The .bdl file `lynxer export` wrote
        #[clap(long, value_parser)]
        bundle: PathBuf,

        /// Workspace folder or instrument alias to install into
        #[clap(long, value_parser)]
        instrument: String,

        /// Take every prompt's default: add, reuse, keep the workspace's values
        #[clap(long)]
        yes: bool,

        /// Print the decisions and write nothing
        #[clap(long)]
        dry_run: bool,

        /// Import a bundle whose files were changed after export
        #[clap(long)]
        allow_edited: bool,
    },
    /// Save a name for a workspace path
    #[clap(after_help = help::MORE, after_long_help = help::ALIAS)]
    Alias {
        /// Workspace folder or export zip the name stands for
        #[clap(long, value_parser)]
        instrument: PathBuf,

        /// Name of the alias
        #[clap(long, value_parser = clap::builder::NonEmptyStringValueParser::new())]
        name: String,
    },
    /// Generate synthetic workspaces and methods to try lynxer on
    #[clap(after_help = help::MORE, after_long_help = help::MOCK)]
    Mock {
        /// Seed; the same seed always writes the same bytes. Omit for a
        /// random workspace; the summary prints the seed used.
        #[clap(long)]
        seed: Option<u64>,
        /// Instruments to generate, named MK100, MK200, ... (up to 9)
        #[clap(long, default_value_t = 1)]
        instruments: usize,
        /// Methods per instrument
        #[clap(long, default_value_t = 0)]
        methods: usize,
        /// Output directory
        #[clap(long, value_parser)]
        out: PathBuf,
        /// Write each instrument as an export zip instead of a live folder
        #[clap(long)]
        zip: bool,
        /// Pin what is generated: runnable, head=VVP96, ...; --help lists every value
        #[clap(long, value_delimiter = ',')]
        with: Vec<String>,
        /// Make every dimension value appear at least once across the run
        #[clap(long)]
        cover: bool,
        /// Name instruments MK<seed>, MK<seed>-2, ... instead of MK100, MK200, ...;
        /// with --fleet each instrument has its own seed and is named MK<its seed>
        #[clap(long)]
        seed_name: bool,
        /// Independent random instruments (up to 99) sharing one ProgramData set,
        /// for installing many into one MethodManager
        #[clap(long)]
        fleet: bool,
    },
}

/// Execute the command parsed from command line arguments
pub fn execute_command(cli: &Cli) {
    match &cli.command {
        Commands::Mock {
            seed,
            instruments,
            methods,
            out,
            zip,
            with,
            cover,
            seed_name,
            fleet,
        } => {
            let args = crate::mock::run::Args {
                seed: seed.unwrap_or_else(rand::random),
                instruments: *instruments,
                methods: *methods,
                out: out.clone(),
                zip: *zip,
                with: with.clone(),
                cover: *cover,
                seed_name: *seed_name,
                fleet: *fleet,
            };
            match crate::mock::run::run(&args) {
                Ok(summary) => {
                    for w in &summary.written {
                        ui::print_info(&format!("{} -> {}", w.name, w.path.display()));
                    }
                    if let Some(table) = &summary.coverage {
                        println!("{table}");
                    }
                    ui::print_success(&format!(
                        "seed {}: {} instruments, {} methods",
                        summary.seed,
                        summary.written.len(),
                        summary.methods
                    ));
                }
                Err(e) => {
                    ui::print_error(&e.to_string());
                    std::process::exit(1);
                }
            }
        }
        Commands::Import {
            bundle,
            instrument,
            yes,
            dry_run,
            allow_edited,
        } => {
            let answers = match (dry_run, yes) {
                (true, _) => install::Answers::DryRun,
                (false, true) => install::Answers::Defaults,
                _ => install::Answers::Stdin,
            };
            install::import(bundle, instrument, answers, *allow_edited);
        }
        Commands::Export {
            method,
            instrument,
            out,
        } => export::export(method, instrument, out.as_deref()),
        Commands::Alias { instrument, name } => export::alias(name, instrument),
    }

    ui::print_completion();
}
