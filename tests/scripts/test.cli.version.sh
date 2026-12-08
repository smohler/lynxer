#!/usr/bin/env bash
# Version endpoint: the reported version must track Cargo.toml.
set -uo pipefail
# shellcheck source=./lib/harness.sh
. "$(cd "$(dirname "$0")/lib" && pwd)/harness.sh"

# Version declared by the crate manifest.
version::expected() {
    awk -F'"' '/^version = /{print $2; exit}' "$LYNXER_ROOT/Cargo.toml"
}

test_version_long_flag_matches_manifest() {
    lynxer::run --version
    assert::status 0
    assert::stdout "lynxer $(version::expected)"
}

test_version_short_flag_matches_manifest() {
    lynxer::run -V
    assert::status 0
    assert::stdout "lynxer $(version::expected)"
}

test_version_reported_in_banner() {
    lynxer::run alias --name version --instrument "$LYNXER_WORK/a.zip"
    assert::status 0
    assert::stdout "Version: $(version::expected)"
}

test_version_help_mentions_flag() {
    lynxer::run --help
    assert::status 0
    assert::stdout "-V, --version"
}

harness::main
