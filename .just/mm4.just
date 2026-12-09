# MethodManager 4 fidelity loop (tests/features/tool/fidelity.feature, @manual)
#
#   just mm4                                  clear MM4, generate 10 random runnable workspaces, copy them in, open MM4
#   MM4_COUNT=3 just mm4                      how many workspaces (default 10)
#   just mm4::default --with dual-worktable   extra arguments go to `lynxer mock`
#   just mm4::default --seed 42               reproduce a run (MK42 first, then one MK<own seed> per workspace)
#   just mm4::run                             one random workspace, its workflow run in MM4 with no clicks
#   just mm4::shuffle                         methods imported across a fleet (.just/shuffle.just)
#   just mm4::shuffle::run                    the same, then every imported method run with no clicks
#   just mm4::lock                            record the installed MM4 as the verified one (mm4.lock)
#
# Windows only. Refuses an MM4 other than the one mm4.lock names (MM4_UNVERIFIED=1
# to try a new one) and refuses to run while MethodManager is open. The workspace is
# exactly what `lynxer mock` wrote: nothing is edited after generation.
# Unattended runs (`run`, `shuffle::run`, `rerun`) need MM4_REMOTE_PASSWORD and
# close MM4 when done; .just/run.ps1 says how MM4 is driven.

# Modules live in .just/; run every recipe from the repo root.
set working-directory := ".."

import "path.just"
import "shared.just"

# Random fleet, methods imported across it, then MM4
mod shuffle "shuffle.just"

# Clear MM4, generate random workspaces, copy them in, open MM4
default *args: verified closed clear (generate count "2" "runnable,tour,anything,references,branches" args) copy launch

# One random workspace: MM4 opens it and runs its workflow in simulation mode
# with no clicks (needs MM4_REMOTE_PASSWORD). Extra arguments go to `lynxer mock`.
# Report: target/mm4/run.txt
#   just mm4::run --seed 42                   reproduce a run
#   just mm4::run --with dual-worktable       pin a rig
# Open a random workspace in MM4 and run its workflow unattended
[script("bash")]
run *args: verified password closed clear (generate "1" "1" "runnable,anything,references,branches,template=workflow" args) copy
    set -euo pipefail
    name=$(cd "{{out}}" && echo MK*)
    echo "▶ Running the workflow of $name in MethodManager (report: {{out}}/run.txt)"
    powershell -NoProfile -ExecutionPolicy Bypass -File .just/run.ps1 -Workspace "$name" -Method '^Workflow'

# Run what MM4 already holds, generating nothing (after `mm4`, `shuffle`, `heads`).
# Needs MM4_REMOTE_PASSWORD. Report: target/mm4/run.txt
#   just mm4::rerun -Only translated          only methods a head exchange rewrote
#   just mm4::rerun -Workspace MK42           one workspace
# Run the top-level methods of every workspace in MM4 unattended
[script("bash")]
rerun *args: verified password
    set -euo pipefail
    powershell -NoProfile -ExecutionPolicy Bypass -File .just/run.ps1 {{args}}

# Run after a round of runs in MM4 (`just mm4::shuffle`, `just mm4::heads`):
# per workspace and log, the method that was running and what went wrong.
# Report: target/mm4/logs.txt
# Every error MM4 logged across the workspaces
[script("bash")]
logs:
    set -euo pipefail
    report="{{out}}/logs.txt"
    mkdir -p "{{out}}"
    : > "$report"
    shopt -s nullglob
    for ws in "{{mm4_workspaces}}"/*/; do
        name=$(basename "$ws")
        for log in "$ws"Output/*.log; do
            # Load errors, failed steps, stopped methods; tip-loading limits are not errors.
            hits=$(grep -n -i -E "error|fail|stopped|does not exist|can ?not|missing|not recoverable|of [0-9]+ method\(s\) completed" "$log" \
                | grep -v -i -E "error limit|error window" || true)
            [ -z "$hits" ] && continue
            {
                echo "=== $name  $(basename "$log")"
                { grep -E "[0-9] Process '[^']+' MethodStarted" "$log" || true; } \
                    | sed -E "s/.* Process '([^']+)'.*/  ran: \1/" | sort -u
                echo "$hits" | sed 's/^/  /'
                echo
            } >> "$report"
        done
    done
    echo "📋 $(grep -c '^===' "$report" || true) logs with findings (report: $report)"
    grep -h -E "of [0-9]+ method\(s\) completed" "$report" | sort | uniq -c || true

# Head exchange (PR smohler/lynxer-archive#18, .just/heads.ps1): random VVP96 methods imported into a
# 96SV workspace and the reverse. Methods whose channels differ must block; the
# rest are checked, copied into a cleared MM4, and MM4 opened.
#   just mm4::heads -Seed 200     another seed
#   just mm4::heads -NoOpen       generate, import and check only
# Random methods swapped between a VVP96 and a 96SV workspace, MM4 opened
[script("bash")]
heads *args: verified
    set -euo pipefail
    powershell -NoProfile -ExecutionPolicy Bypass -File .just/heads.ps1 {{args}}

# Record the installed MM4 as the verified one, once its sweeps pass (mm4.lock)
[script("bash")]
lock:
    set -euo pipefail
    installed=$(powershell -NoProfile -Command "(Get-Item '{{mm4_exe_win}}').VersionInfo.FileVersion" | tr -d '\r')
    today=$(date +%F)
    sed -i -e "s/^version = .*/version = \"$installed\"/" -e "s/^verified = .*/verified = \"$today\"/" mm4.lock
    echo "🔒 mm4.lock: MethodManager $installed, verified $today"
