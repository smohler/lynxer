//! `lynxer import`: report, ask, then write into the workspace.
use crate::cli::export::instrument_path;
use crate::cli::ui;
use crate::import::bundle::{self, is_null};
use crate::model::install::{Decision, Edit, Install};
use console::style;
use std::io::BufRead;
use std::path::Path;

/// How the user answers each decision.
#[derive(Clone, Copy)]
pub enum Answers {
    Defaults,
    DryRun,
    Stdin,
}

pub fn import(bundle_path: &Path, instrument: &str, answers: Answers, allow_edited: bool) {
    ui::print_section_header("📥 IMPORT BUNDLE");
    if !bundle_path.exists() {
        fail(&format!("bundle '{}' not found", bundle_path.display()));
    }
    let planned = instrument_path(instrument)
        .map_err(|e| e.to_string())
        .and_then(|dest| {
            Ok((
                bundle::plan(bundle_path, &dest).map_err(|e| e.to_string())?,
                dest,
            ))
        });
    let (install, dest) = planned.unwrap_or_else(|e| fail(&e));
    report(&install);
    if !install.edited.is_empty() && !allow_edited {
        fail("The bundle was changed after export; export it again, or pass --allow-edited");
    }
    if !install.blocking.is_empty() {
        fail("Import blocked; nothing changed");
    }
    if is_null(&install) {
        // What the plan read out of the methods is lynxer's own cache, not
        // workspace content: keep it so the next import need not hash again.
        let _ = bundle::remember(&dest, &install);
        ui::print_success("Nothing to import");
        return;
    }
    let Some((edits, kept)) = decide(&install, answers) else {
        println!("Import cancelled; nothing changed");
        std::process::exit(1);
    };
    if let Answers::DryRun = answers {
        ui::print_info("Dry run: nothing written");
        return;
    }
    match bundle::apply(&dest, &edits) {
        Ok(written) => {
            for path in written {
                let did = if path.exists() { "wrote" } else { "removed" };
                println!("  {did} {}", path.display());
            }
            match bundle::record(&dest, &install, &edits, &kept) {
                Ok(receipt) => receipt
                    .iter()
                    .for_each(|p| println!("  wrote {}", p.display())),
                Err(e) => ui::print_warning(&format!("The receipt was not written: {e}")),
            }
            if let Ok(Some(kept)) = bundle::remember(&dest, &install) {
                println!("  wrote {}", kept.display());
            }
            checked(bundle_path, &dest, &install);
            ui::print_success(&format!(
                "Imported {} into {}",
                install.source, install.destination
            ));
        }
        Err(e) => fail(&format!("Import failed while writing: {e}")),
    }
}

/// The installed tree's MIR, what its check finds and how it differs from
/// the export's, reported only.
/// Differences from the bundle's source MIR are named at the installed
/// step, or at the export's step for one the import no longer runs.
fn checked(bundle_path: &Path, dest: &Path, install: &Install) {
    let at = |a: &lynx_mir::At| format!("{} step {}", a.method, a.step);
    match bundle::check(bundle_path, dest, install) {
        Ok(Some((path, findings, differences))) => {
            println!("  wrote {}", path.display());
            for f in &findings {
                ui::print_warning(&format!("MIR {}: {}", at(&f.at), f.message));
            }
            for d in &differences {
                let step = d.destination.as_ref().or(d.source.as_ref()).map(at);
                let step = step.unwrap_or_default();
                ui::print_warning(&format!("MIR {step}: {}", d.message));
            }
        }
        Ok(None) => {}
        Err(e) => ui::print_warning(&format!("The method was not checked: {e}")),
    }
}

fn report(install: &Install) {
    for finding in &install.blocking {
        println!("  [{}] {finding}", style("BLOCKING").red().bold());
    }
    for file in &install.edited {
        println!("  [{}] {file}", style("EDITED").yellow().bold());
    }
    for note in &install.notes {
        println!("  {note}");
    }
}

/// The edits chosen and the conflicts kept, or None when the user declined
/// a confirmation.
fn decide(install: &Install, answers: Answers) -> Option<(Vec<Edit>, Vec<Decision>)> {
    let mut kept = Vec::new();
    let mut lines = std::io::stdin().lock().lines();
    let mut edits = Vec::new();
    for decision in &install.decisions {
        let (prompt, hint) = match decision {
            Decision::Confirm { prompt, .. } => (prompt, "[Y/n]"),
            Decision::Conflict { prompt, .. } => (prompt, "[keep/replace]"),
            Decision::Remove { prompt, .. } => (prompt, "[keep/remove]"),
        };
        println!("? {prompt} {hint}");
        let answer = match answers {
            // No terminal and no more input: never read that as yes.
            Answers::Stdin => match lines.next() {
                Some(Ok(line)) => line,
                _ => fail("No answer (input closed); nothing changed. Pass --yes to take the defaults or --dry-run to look"),
            },
            Answers::Defaults | Answers::DryRun => String::new(),
        };
        let answer = answer.trim().to_lowercase();
        match decision {
            Decision::Confirm { edits: e, .. } if matches!(answer.as_str(), "" | "y" | "yes") => {
                edits.extend(e.iter().cloned())
            }
            Decision::Confirm { .. } => return None,
            Decision::Conflict { replace, .. } if matches!(answer.as_str(), "r" | "replace") => {
                edits.extend(replace.iter().cloned())
            }
            Decision::Conflict { .. } => kept.push(decision.clone()),
            Decision::Remove { edits: e, .. } if matches!(answer.as_str(), "r" | "remove") => {
                edits.extend(e.iter().cloned())
            }
            Decision::Remove { .. } => {}
        }
    }
    Some((edits, kept))
}

fn fail(message: &str) -> ! {
    ui::print_error(message);
    std::process::exit(1);
}
