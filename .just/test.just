# Lynxer test stages, quickest first. `just test` runs them in order and
# stops at the first failing stage.
#
#   just test              every stage (default)
#   just test::fast        unit and quick integration tests (plain `cargo test`), ~20s
#   just test::cli         CLI endpoint shell suites (tests/scripts/test.cli.*.sh), ~10s
#   just test::sweep       fixture and generated-fleet sweeps (export, homework, carryover, lynx-hash), ~5min
#   just test::behaviors   Gherkin/cucumber scenarios (tests/features/**/*.feature), minutes
#   just test::all         the same as `just test`
#   just test::installer   Windows only, not in `just test`: the x64 .msi into target/installer (unsigned
#                          unless LYNXER_SIGN_THUMBPRINT names a certificate)
#   just test::msi         Windows only, administrator terminal, not in `just test`: sign lynxer.exe and the .msi
#                          with a throwaway certificate, install silently, check signatures, clean up
#
# The sweep and scenario binaries are `test = false` (Cargo.toml): they run
# only when named, so plain `cargo test` stays the fast stage.

# Modules live in .just/; run every recipe from the repo root.
set working-directory := ".."

import "path.just"

# Run every stage, quickest first
default: all

# Run the unit and quick integration tests
fast:
    @echo "⚡ Stage 1: unit and quick integration tests..."
    cargo test

# Run the CLI endpoint shell suites against a freshly built binary
[script("bash")]
cli:
    set -uo pipefail
    cargo build --quiet || exit 1
    echo "🖥️  Stage 2: CLI endpoint suites..."
    failed=0
    for suite in tests/scripts/test.cli.*.sh; do
        bash "$suite" || failed=$((failed + 1))
    done
    [ "$failed" -eq 0 ] || { echo "❌ $failed CLI suite(s) failed" >&2; exit 1; }
    echo "✅ All CLI suites passed"

# Run the fixture and generated-fleet sweeps
sweep:
    @echo "🧹 Stage 3: sweeps..."
    cargo test --test sweep
    cargo test -p lynx-hash --test hash

# Run the Gherkin/cucumber scenarios
behaviors:
    @echo "🥒 Stage 4: behavior scenarios..."
    cargo test --test bdd

# Run every stage, quickest first, stopping at the first failure
all: fast cli sweep behaviors

# CI's Windows installer stage on this PC (administrator terminal; wix/ci.ps1)
[script("bash")]
msi:
    set -euo pipefail
    powershell -NoProfile -ExecutionPolicy Bypass -File wix/ci.ps1

# Build the x64 .msi into target/installer (Windows; the release build too).
# Always x86_64, whatever this PC is: lab PCs are x64, and an ARM64 PC runs
# x64 under emulation. With LYNXER_SIGN_THUMBPRINT set, lynxer.exe and the
# .msi are signed with that certificate (wix/sign.ps1); without it, unsigned.
# cargo-wix, cargo-about (the third-party notices the .msi installs) and WiX
# Toolset 3 are pinned in mise.toml and reached through mise exec.
[script("bash")]
installer:
    set -euo pipefail
    command -v mise >/dev/null 2>&1 || {
        echo "cargo-wix, cargo-about and WiX Toolset 3 are pinned in mise.toml: winget install jdx.mise, then mise trust && mise install" >&2
        exit 1
    }
    mise install --quiet
    target=x86_64-pc-windows-msvc
    sign() {
        [ -n "${LYNXER_SIGN_THUMBPRINT:-}" ] || return 0
        powershell -NoProfile -ExecutionPolicy Bypass -File wix/sign.ps1 "$@"
    }
    rustup target add "$target" >/dev/null
    cargo build --release --target "$target"
    sign "target/$target/release/lynxer.exe"
    mkdir -p target/installer
    rm -f target/installer/*.msi
    mise exec -- cargo about generate --locked --fail -c wix/about.toml wix/notices.hbs -o target/installer/THIRD-PARTY-NOTICES.txt
    mise exec -- cargo wix -p lynxer --target "$target" --no-build --nocapture --output target/installer/
    sign target/installer/*.msi
    echo "📦 $(ls target/installer/*.msi) ($([ -n "${LYNXER_SIGN_THUMBPRINT:-}" ] && echo signed || echo unsigned))"
