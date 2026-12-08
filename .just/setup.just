# Developer environment setup
#
#   just setup           install the pinned toolchain, fetch, build, smoke-test
#   just setup::doctor   report which tools are present, change nothing
#
# A fresh machine has no just yet: install mise, then `mise run setup`
# (see mise.toml). mise installs rustup, just and cargo-sweep (on Windows also
# cargo-wix, cargo-about and WiX Toolset 3, for `just test::msi`) and calls this recipe.
# Not covered by mise: the C linker. macOS: `xcode-select --install`.
# Windows: winget install Microsoft.VisualStudio.2022.BuildTools --override
#   "--quiet --wait --add Microsoft.VisualStudio.Workload.VCTools --includeRecommended"

# Modules live in .just/; run every recipe from the repo root.
set working-directory := ".."

import "path.just"

# Prepare a checkout for development (idempotent)
[script("bash")]
default:
    set -euo pipefail
    just setup::doctor
    echo "🦀 Installing the toolchain pinned in rust-toolchain.toml..."
    rustup toolchain install 2>/dev/null || rustup show active-toolchain
    echo "📥 Fetching crates..."
    cargo fetch
    echo "🔨 Building binary and every test target..."
    cargo build --all-targets
    echo "🔎 Smoke test..."
    cargo run --quiet -- --version
    echo "✅ Ready. Try: just test"

# Report required and optional tools without changing anything
[script("bash")]
doctor:
    set -uo pipefail
    missing=0
    check() {
        if command -v "$1" >/dev/null 2>&1; then
            printf '  ✔ %-7s %s\n' "$1" "$("$1" --version 2>&1 | head -1)"
        elif [ "$2" = required ]; then
            printf '  ✘ %-7s missing (required)\n' "$1"; missing=1
        else
            printf '  · %-7s missing (optional: %s)\n' "$1" "$2"
        fi
    }
    echo "🩺 Tools:"
    for t in git bash rustup cargo just; do check "$t" required; done
    check mise "pins rust, just and cargo-sweep (just clean::prune), and on Windows cargo-wix, cargo-about + WiX Toolset 3 (just test::msi); see mise.toml"
    check zip "just zip"
    [ "$missing" -eq 0 ] || { echo "Install mise, then run: mise run setup" >&2; exit 1; }
