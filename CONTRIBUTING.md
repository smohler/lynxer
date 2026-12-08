# Contributing to lynxer

How lynxer code is written, tested and submitted. The architecture, the
file-format traps and the state of each feature are in
[CLAUDE.md](CLAUDE.md); what the tool does is in [README.md](README.md).

## Setup

Install [mise](https://mise.jdx.dev), then from the clone:

```bash
mise trust && mise run setup
```

This installs the pinned Rust toolchain and `just`, builds everything and
smoke-tests the CLI. `just` alone lists the targets.

## Before you push

GitHub Actions is turned off for this repository until version 1.0.0, so
nothing checks a push. Run these locally; all must pass clean:

```bash
cargo fmt
cargo clippy --all-targets --test sweep --test bdd
just test
```

`just test` runs four stages, quickest first, and stops at the first
failure:

| Stage | Alone | What it runs |
|---|---|---|
| fast | `cargo test` | unit and quick integration tests, both crates |
| cli | `just test::cli` | CLI shell suites (`tests/scripts/`) |
| sweep | `cargo test --test sweep` | fixture and generated-fleet sweeps |
| behaviors | `cargo test --test bdd` | Gherkin scenarios (`tests/features/`) |

After merging main into a branch, build and test again before merging the
branch: two branches that each pass can still break together.

## Principles

1. **Clarity over cleverness.** Write code that is easy to understand.
2. **Small, focused units.** Each file, function and module does one thing.
3. **Extend what exists.** A follow-on feature goes into the existing spec,
   table and pipeline, not a parallel copy.
4. **Delete what is replaced.** When new code takes over a behaviour, the
   old path, its tests and its docs go in the same change.

## Files and modules

- **At most 250 lines per file.** Split a longer file into a module folder.
- **At most 36 lines per function**, documentation included.
- **Single-word nouns for file names:** `loader.rs`, `labware.rs`; not
  `zip_loader.rs` or `parse_method.rs`.
- `mod.rs` holds only module docs, exports and the integration between its
  submodules.

Some older code exceeds the limits or has multi-word names. Do not grow it;
split it when you touch it substantially. `src/mock/catalog.rs` and
`src/mock/parts.rs` are generated and exempt: regenerate them, never edit
them.

```bash
cargo test --test catalog regenerate_catalog -- --ignored
```

### Layout

```
crates/mir/      method intermediate representation; vendor neutral
crates/lynx-hash/  hashes the names a lab chose in a workspace (#32)
src/
├── app/         lynxer's own config and aliases
├── cli/         arguments, prompts, reports
├── export/      workspace → bundle (read only)
├── import/      bundle → workspace
├── mock/        synthetic workspaces
└── model/       plain data, MM4 file formats
tests/
├── bdd/         cucumber world and steps
├── catalog/     generates and drift-checks the mock catalog
├── data/        fixtures
├── features/    Gherkin specs
├── scripts/     CLI shell suites
├── suite/       fast integration tests
└── sweep/       slow sweeps
```

`crates/mir` depends on nothing in `lynxer` and never names an MM4 command,
GUID or file. `crates/lynx-hash` reads workspaces through `lynxer` (its
method parser and writer, catalog and `export::uses`); `lynxer` never
depends on it.

## Models

- All structs and enums live under a `model/` directory.
- Models are plain data. Reading and writing their own file format is fine;
  business logic is not.
- Business logic imports models; models do not import business logic.

## Functions and naming

- Name things briefly and let the module path carry the context:
  `place::place`, `block::blocking`, `walk::lower`.
- Prefer early returns over nesting.
- Take `&str`, `&Path` and `&[T]`; return owned types.

## Errors

- Derive error types with `thiserror`, in an `errors.rs` beside the module
  that raises them (`src/export/errors.rs`, `src/import/bundle/errors.rs`).
- A message names the file, step or record at fault, so the user can find it.
- Propagate with `?`; wrap lower-level errors with `#[from]`.

```rust
#[derive(Debug, Error)]
pub enum ExportError {
    #[error("method '{0}' not found under Methods/ in {1}")]
    MethodNotFound(String, String),
    #[error("{0} is not UTF-8")]
    Encoding(String),
    #[error(transparent)]
    Io(#[from] std::io::Error),
}
```

## Comments and docs

- Every module opens with a `//!` comment saying what it does and, where
  there is one, naming its feature spec.
- Document a public function when its name and signature do not say it all:
  one or two sentences of prose, no `# Arguments` or `# Returns` sections.
- Comments say why, not what.
- Add no new `.md` files: `.gitignore` ignores all but README, ROADMAP,
  CLAUDE and CONTRIBUTING. Findings land as tests, fixture data or feature
  specs. When a command's behaviour changes, update README and ROADMAP in
  the same change.

## Tests

- Unit tests sit in a `#[cfg(test)]` module in the file they test, or in a
  `tests.rs` beside it when they are long.
- An integration test is a module of an existing binary (`suite`, `sweep`,
  `bdd`, `catalog`), never a new top-level file under `tests/`: each test
  executable is another full link of the crate.
- Name a test after what it proves, as a sentence:
  `mock_methods_check_clean`.
- Behaviour a user sees is specified in `tests/features/`. A spec describes
  what is built; write the scenarios when the work starts, not before.
  `@pending` and `@manual` scenarios are skipped. Remove `@pending` when
  the feature lands.
- A change to a file format is checked against every fixture workspace
  (`cargo test --test suite loading::` and the sweeps), not just one.

## Formatting and lints

- `cargo fmt` with default settings; there is no `rustfmt.toml`.
- No clippy warnings. Use `#[allow(...)]` sparingly and say why.
- Keep `use` lines in one block and let rustfmt order them.

## Commits and pull requests

- Work on a branch named for its kind: `feature/`, `fix/`, `refactor/`,
  `test/`, `docs/`, `chore/`.
- Commit in small steps that build, and say in the message what has not been
  run yet.
- In the pull request, link the issue it closes (`Closes #12`), list
  behaviour that can differ, say what was run, and say what was **not** run,
  such as anything not yet opened in MethodManager.
- Plan future work as GitHub issues, not in pull request text.

## Questions

Open an issue.
