# Lynxer development commands. Modules live in .just/<name>.just.
# Fresh checkout: install mise, then `mise run setup` (see mise.toml).
#
#   just                    list targets
#   just setup              prepare a fresh checkout
#   just test               every test stage, quickest first (test::fast, cli, sweep, behaviors)
#   just clean              remove build artifacts (clean::prune: only those unused for 14 days)
#   just zip                clean, then zip the branch into ~/Downloads
#   just mm4                clear MM4, generate a random workspace, open it (Windows)
#
# `just --list <module>` shows a module's recipes.

# Bash and coreutils on PATH for every recipe (Windows)
import ".just/path.just"

# Show the available targets
default:
    @just --list

# Developer environment setup
mod setup ".just/setup.just"

# Test stages: fast, CLI, sweeps, behavior scenarios
mod test ".just/test.just"

# Build-artifact cleanup: everything, or only the stale part
mod clean ".just/clean.just"

# Release archive into ~/Downloads
mod zip ".just/zip.just"

# MethodManager 4 fidelity loop (Windows)
mod mm4 ".just/mm4.just"
