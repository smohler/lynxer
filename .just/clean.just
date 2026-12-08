# Lynxer build-artifact cleanup
#
#   just clean          remove every build artifact (next build starts cold) and stray root .md files
#   just clean::prune   drop only artifacts no build has touched for 14 days (builds stay warm)

# Modules live in .just/; run every recipe from the repo root.
set working-directory := ".."

import "path.just"

# Remove build artifacts and stray root .md files not approved in .gitignore
default:
    @echo "🧹 Cleaning build artifacts..."
    cargo clean
    @echo "🧹 Removing unapproved root .md files..."
    git clean -fdX -- ':(top)*.md'

# Drop build artifacts no build has touched for 14 days (cargo-sweep, pinned in mise.toml)
[script("bash")]
prune:
    set -euo pipefail
    command -v mise >/dev/null 2>&1 || {
        echo "cargo-sweep is pinned in mise.toml: install mise, then mise trust && mise install" >&2
        exit 1
    }
    mise install --quiet
    mise exec -- cargo sweep --time 14
