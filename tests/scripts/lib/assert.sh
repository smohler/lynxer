#!/usr/bin/env bash
# Assertions for the CLI shell suites. Every failure increments
# ASSERT_FAILURES; the harness turns that counter into a test verdict.
# shellcheck shell=bash

ASSERT_FAILURES=0

# Record a failed expectation.
assert::fail() {
    ASSERT_FAILURES=$((ASSERT_FAILURES + 1))
    printf '      %s\n' "x $1" >&2
}

# True when haystack ($1) contains needle ($2).
assert::has() {
    case "$1" in
    *"$2"*) return 0 ;;
    *) return 1 ;;
    esac
}

# The last CLI run exited with the given status.
assert::status() {
    [ "$LYNXER_STATUS" = "$1" ] ||
        assert::fail "expected exit $1, got $LYNXER_STATUS"
}

# Stdout of the last run contains every given fragment.
assert::stdout() {
    local want
    for want in "$@"; do
        assert::has "$LYNXER_STDOUT" "$want" ||
            assert::fail "stdout missing: $want"
    done
}

# Stderr of the last run contains every given fragment.
assert::stderr() {
    local want
    for want in "$@"; do
        assert::has "$LYNXER_STDERR" "$want" ||
            assert::fail "stderr missing: $want"
    done
}

# Neither stream of the last run contains any given fragment.
assert::absent() {
    local want
    for want in "$@"; do
        assert::has "$LYNXER_STDOUT$LYNXER_STDERR" "$want" &&
            assert::fail "unexpected output: $want"
    done
    return 0
}

# A regular file exists at the given path.
assert::file() {
    [ -f "$1" ] || assert::fail "missing file: $1"
}

# No file or directory exists at the given path.
assert::gone() {
    [ -e "$1" ] && assert::fail "unexpected path: $1"
    return 0
}
