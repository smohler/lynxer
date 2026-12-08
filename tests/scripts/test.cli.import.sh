#!/usr/bin/env bash
# Import command endpoints: a bundle goes into a live workspace folder.
set -uo pipefail
# shellcheck source=./lib/harness.sh
. "$(cd "$(dirname "$0")/lib" && pwd)/harness.sh"

# A generated pair and the bundle of MK100's top-level method.
pair() {
    lynxer::run mock --seed 44 --instruments 2 --methods 1 --with runnable --out "$LYNXER_WORK/pair"
    local method
    method=$(cd "$LYNXER_WORK/pair/MK100/Methods" && ls ./*.met | grep -v '/Load\|/Unload' | head -1)
    lynxer::run export --method "${method#./}" --instrument "$LYNXER_WORK/pair/MK100" \
        --out "$LYNXER_WORK/bundle.bdl"
}

test_import_requires_bundle() {
    lynxer::run import --instrument "$LYNXER_WORK"
    assert::status 2
    assert::stderr "required arguments" "--bundle"
}

test_import_requires_instrument() {
    lynxer::run import --bundle "$LYNXER_WORK/bundle.bdl"
    assert::status 2
    assert::stderr "required arguments" "--instrument"
}

test_import_takes_no_loose_method() {
    lynxer::run import --folder "$(harness::fixture data/methods/wh3vv2b7ovqg.met)" \
        --instrument "$LYNXER_WORK"
    assert::status 2
    assert::stderr "unexpected argument '--folder'"
}

test_import_unknown_instrument_error() {
    pair
    lynxer::run import --bundle "$LYNXER_WORK/bundle.bdl" --instrument "$LYNXER_WORK/nope"
    assert::status 1
    assert::stderr "nope"
}

test_import_without_answers_writes_nothing() {
    pair
    lynxer::run import --bundle "$LYNXER_WORK/bundle.bdl" --instrument "$LYNXER_WORK/pair/MK200"
    assert::status 1
    assert::stderr "No answer (input closed)"
    assert::gone "$LYNXER_WORK/pair/MK200/.lynxer"
}

test_import_missing_bundle_names_the_file() {
    lynxer::run import --bundle "$LYNXER_WORK/gone.bdl" --instrument "$LYNXER_WORK"
    assert::status 1
    assert::stderr "gone.bdl' not found"
}

test_import_rejects_export_zip_destination() {
    pair
    lynxer::run import --bundle "$LYNXER_WORK/bundle.bdl" \
        --instrument "$(harness::fixture data/instruments/LM200.zip)"
    assert::status 1
    assert::stderr "not a workspace folder"
}

test_import_dry_run_writes_nothing() {
    pair
    lynxer::run import --bundle "$LYNXER_WORK/bundle.bdl" \
        --instrument "$LYNXER_WORK/pair/MK200" --dry-run
    assert::status 0
    assert::stdout "IMPORT BUNDLE" "Dry run: nothing written"
    assert::gone "$LYNXER_WORK/pair/MK200/.lynxer"
}

test_import_yes_installs_the_method() {
    pair
    lynxer::run import --bundle "$LYNXER_WORK/bundle.bdl" \
        --instrument "$LYNXER_WORK/pair/MK200" --yes
    assert::status 0
    assert::stdout "Imported MK100 into MK200"
}

harness::main
