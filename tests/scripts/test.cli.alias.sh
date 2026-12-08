#!/usr/bin/env bash
# Alias command endpoints: workspace aliases plus flag validation.
set -uo pipefail
# shellcheck source=./lib/harness.sh
. "$(cd "$(dirname "$0")/lib" && pwd)/harness.sh"

test_alias_instrument_reports_success() {
    lynxer::run alias --instrument "$(harness::fixture data/instruments/LM100.zip)" \
        --name lm100
    assert::status 0
    assert::stdout "CREATE ALIAS" "Creating alias: lm100" \
        "Instrument alias 'lm100' created successfully!"
}

test_alias_prints_completion_footer() {
    lynxer::run alias --instrument "$(harness::fixture data/instruments/LM100.zip)" \
        --name footer
    assert::status 0
    assert::stdout "Operation completed!"
}

test_alias_accepts_unverified_paths() {
    lynxer::run alias --instrument "$LYNXER_WORK/ghost.zip" --name ghost
    assert::status 0
    assert::stdout "Instrument alias 'ghost' created successfully!"
}

test_alias_requires_instrument() {
    lynxer::run alias --name lonely
    assert::status 2
    assert::stderr "--instrument"
}

test_alias_rejects_empty_name() {
    lynxer::run alias --name "" --instrument "$LYNXER_WORK/a.zip"
    assert::status 2
    assert::stderr "--name"
}

test_alias_takes_no_method() {
    lynxer::run alias --method b.met --name both
    assert::status 2
    assert::stderr "unexpected argument '--method'"
}

test_alias_requires_name() {
    lynxer::run alias --instrument a.zip
    assert::status 2
    assert::stderr "--name"
}

test_alias_rejects_unknown_flag() {
    lynxer::run alias --name x --bogus y
    assert::status 2
    assert::stderr "unexpected argument"
}

harness::main
