#!/usr/bin/env bash
# Banner behavior: src/main.rs suppresses the ASCII banner for help and
# version flags, and prints it for every other invocation.
set -uo pipefail
# shellcheck source=./lib/harness.sh
. "$(cd "$(dirname "$0")/lib" && pwd)/harness.sh"

# A fragment unique to src/cli/banner.txt.
banner::mark() { printf '%s\n' "██"; }

test_banner_suppressed_for_long_help() {
    lynxer::run --help
    assert::absent "$(banner::mark)"
}

test_banner_suppressed_for_short_help() {
    lynxer::run -h
    assert::absent "$(banner::mark)"
}

test_banner_suppressed_for_long_version() {
    lynxer::run --version
    assert::absent "$(banner::mark)"
}

test_banner_suppressed_for_short_version() {
    lynxer::run -V
    assert::absent "$(banner::mark)"
}

test_banner_printed_for_commands() {
    lynxer::run alias --name banner --instrument "$LYNXER_WORK/a.zip"
    assert::stdout "$(banner::mark)" "A tool for deploying methods"
}

test_banner_printed_for_subcommand_help() {
    lynxer::run import --help
    assert::stdout "$(banner::mark)"
}

test_banner_printed_for_usage_errors() {
    lynxer::run
    assert::status 2
    assert::stdout "$(banner::mark)"
}

# The banner stays on screen: no command clears the terminal after it.
test_commands_do_not_clear_the_screen() {
    lynxer::run alias --name clear --instrument "$LYNXER_WORK/a.zip"
    assert::absent "$(printf '\033[2J')"
}

harness::main
