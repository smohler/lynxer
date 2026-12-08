# Lynxer release archive
#
#   just zip    clean artifacts, then zip the current branch into ~/Downloads

# Modules live in .just/; run every recipe from the repo root.
set working-directory := ".."

import "path.just"

# Clean build artifacts and archive the working tree (minus .git) to ~/Downloads
[script("bash")]
default:
    set -euo pipefail
    just clean
    branch="$(git rev-parse --abbrev-ref HEAD | tr '/' '-')"
    out="$HOME/Downloads/$(basename "$PWD")-${branch}-$(date +%Y%m%d-%H%M%S).zip"
    mkdir -p "$HOME/Downloads"
    rm -f "$out"
    echo "📦 Archiving branch ${branch}..."
    zip -qr "$out" . -x '.git/*' './.git/*' 'target/*' './target/*'
    echo "✅ Wrote $out"
