#!/usr/bin/env bash
# Help endpoints: root help, per-subcommand help, and argument errors.
# Clap writes help to stdout and usage errors to stderr with exit code 2.
set -uo pipefail
# shellcheck source=./lib/harness.sh
. "$(cd "$(dirname "$0")/lib" && pwd)/harness.sh"

test_help_long_flag_lists_subcommands() {
    lynxer::run --help
    assert::status 0
    assert::stdout "Usage: lynxer <COMMAND>" "import" "export" "alias"
}

test_help_short_flag_lists_subcommands() {
    lynxer::run -h
    assert::status 0
    assert::stdout "Usage: lynxer <COMMAND>"
}

test_help_flag_skips_banner() {
    lynxer::run --help
    assert::absent "BIOTECH" "██"
}

test_help_subcommand_prints_usage() {
    lynxer::run help
    assert::status 0
    assert::stdout "Usage: lynxer <COMMAND>"
}

test_help_import_documents_flags() {
    lynxer::run import --help
    assert::status 0
    assert::stdout "--bundle" "--instrument" "--yes" "--dry-run" "--allow-edited"
}

test_help_alias_documents_flags() {
    lynxer::run alias --help
    assert::status 0
    assert::stdout "--instrument" "--name"
}

# `--help` carries the walkthrough; `-h` stays short and points at it.
test_help_long_walks_through() {
    lynxer::run --help
    assert::stdout "Try it without an instrument" "Exit status"
    lynxer::run -h
    assert::stdout "Use --help instead of -h"
    assert::absent "Try it without an instrument"
}

test_help_commands_explain_themselves() {
    lynxer::run export --help
    assert::stdout "What goes in the bundle" "Examples:"
    lynxer::run import --help
    assert::stdout "[keep/replace]" "BLOCKING" "no undo command"
    lynxer::run alias --help
    assert::stdout "LYNX_CONFIG_PATH"
    lynxer::run mock --help
    assert::stdout "sibling-tools=H+H"
}

# The commands the help tells a new user to try, as printed there.
test_help_walkthrough_runs() {
    cd "$LYNXER_WORK" || return 1
    lynxer::run mock --seed 44 --instruments 2 --methods 1 --with runnable --out try
    assert::status 0
    lynxer::run export --method "Workflow VVP96 01.met" --instrument try/MK100
    assert::status 0
    lynxer::run import --bundle Workflow_VVP96_01.bdl --instrument try/MK200 --dry-run
    assert::status 0
    assert::stdout "Dry run: nothing written"
}

# Help is what a new user reads: no repository paths in it.
test_help_names_no_test_files() {
    lynxer::run --help
    assert::absent "tests/" ".feature"
}

test_help_missing_command_errors() {
    lynxer::run
    assert::status 2
    assert::stderr "Usage: lynxer <COMMAND>"
}

test_help_unknown_command_errors() {
    lynxer::run bogus
    assert::status 2
    assert::stderr "unrecognized subcommand"
}

harness::main
