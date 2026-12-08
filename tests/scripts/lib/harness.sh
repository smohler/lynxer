#!/usr/bin/env bash
# Shared harness for the CLI shell suites in tests/scripts.
#
# A suite sources this file, declares `test_*` functions, and ends with
# `harness::main`. Each test runs in a fresh temporary workspace with the
# CLI's stdin closed, so interactive prompts resolve deterministically.
#
# Run the suites with `just test-scripts` or `just test-script <name>`;
# a suite also runs standalone via `bash tests/scripts/test.cli.<name>.sh`.
# Set LYNXER_BIN to exercise a binary other than target/debug/lynxer.
# shellcheck shell=bash

HARNESS_DIR=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
# shellcheck source=./assert.sh
. "$HARNESS_DIR/assert.sh"

LYNXER_ROOT=$(cd "$HARNESS_DIR/../../.." && pwd)
LYNXER_BIN=${LYNXER_BIN:-$LYNXER_ROOT/target/debug/lynxer}
LYNXER_STATUS=0
LYNXER_STDOUT=""
LYNXER_STDERR=""
LYNXER_WORK=""

export NO_COLOR=1 CLICOLOR=0

# Absolute path to a fixture below tests/.
harness::fixture() {
    printf '%s\n' "$LYNXER_ROOT/tests/$1"
}

# Echo a capture file with ANSI escapes and carriage returns removed.
harness::clean() {
    LC_ALL=C sed -e "s/$(printf '\033')\[[0-9;?]*[a-zA-Z]//g" "$1" | tr -d '\r'
}

# Create the per-test workspace and capture directory.
harness::setup() {
    LYNXER_WORK=$(mktemp -d "${TMPDIR:-/tmp}/lynxer.XXXXXX")
    LYNXER_CAPTURE="$LYNXER_WORK/.capture"
    mkdir -p "$LYNXER_CAPTURE"
}

# Remove the per-test workspace.
harness::teardown() {
    case "$LYNXER_WORK" in
    /*/lynxer.*) rm -rf "$LYNXER_WORK" ;;
    esac
    LYNXER_WORK=""
}

# Run the CLI from the workspace; capture status, stdout and stderr.
lynxer::run() {
    lynxer::runin "$LYNXER_WORK" "$@"
}

# Run the CLI from an explicit working directory.
lynxer::runin() {
    local dir=$1
    shift
    # A throwaway config per test: aliases never reach the user's.
    (cd "$dir" && LYNX_CONFIG_PATH="$LYNXER_WORK/config.ini" "$LYNXER_BIN" "$@") </dev/null \
        >"$LYNXER_CAPTURE/out" 2>"$LYNXER_CAPTURE/err"
    LYNXER_STATUS=$?
    LYNXER_STDOUT=$(harness::clean "$LYNXER_CAPTURE/out")
    LYNXER_STDERR=$(harness::clean "$LYNXER_CAPTURE/err")
}

# Build the debug binary when it is missing, so a suite can run alone.
harness::ensure() {
    [ -x "$LYNXER_BIN" ] && return 0
    printf '    building %s\n' "$LYNXER_BIN"
    (cd "$LYNXER_ROOT" && cargo build --quiet) && return 0
    printf '    cannot build lynxer\n' >&2
    exit 1
}

# Names of the `test_*` functions declared by the sourcing suite.
harness::tests() {
    declare -F | awk '{print $3}' | grep '^test_' | sort
}

# Print the verdict for one test; non-zero when it failed.
harness::verdict() {
    if [ "$ASSERT_FAILURES" -eq "$2" ]; then
        printf '    ok   %s\n' "$1"
        return 0
    fi
    printf '    FAIL %s\n' "$1"
    return 1
}

# Print the suite summary and exit with its status.
harness::finish() {
    if [ "$2" -eq 0 ]; then
        printf '    %s passed\n' "$1"
        exit 0
    fi
    printf '    %s of %s failed\n' "$2" "$1" >&2
    exit 1
}

# Entry point: run every declared test, then report.
harness::main() {
    local name before total=0 failed=0
    printf '  %s\n' "$(basename "$0" .sh)"
    harness::ensure
    for name in $(harness::tests); do
        total=$((total + 1))
        harness::setup
        before=$ASSERT_FAILURES
        "$name"
        harness::verdict "$name" "$before" || failed=$((failed + 1))
        harness::teardown
    done
    harness::finish "$total" "$failed"
}
