# Random fleet, every workspace's methods exported and imported into every
# other one, then MM4 on the lot. Report: target/mm4/shuffle.txt
# The first three workspaces carry one head each (384SV, 96SV, VVP96) and
# stamp onto 384-well plates, so the head exchanges of heads.feature are
# always among the imports: 384SV to quadrant passes, quadrant passes folded
# to 384SV, 96SV <> VVP96. The report names each `Translate A to B`.
#
#   just mm4::shuffle                         shuffle, then open MM4 (log in by hand)
#   just mm4::shuffle::run                    shuffle, then run every imported method unattended
#   MM4_COUNT=10 just mm4::shuffle            how many workspaces (default 3, the three head
#                                             workspaces: 6 import pairs; 10 is 90 pairs, ~3 h)
#   just mm4::shuffle::default --seed 42      reproduce a run (a bare module name takes no arguments)
#   just mm4::shuffle::run --seed 42

set working-directory := ".."

import "path.just"
import "shared.just"

with := "runnable,anything,references,branches,exchange"
shuffle_count := env_var_or_default("MM4_COUNT", "3")

# Shuffle a random fleet's methods across it, then open MM4
default *args: verified closed clear (generate shuffle_count "2" with args) imports copy launch

# Shuffle a random fleet, then open each workspace in MM4 and run its imported methods (needs MM4_REMOTE_PASSWORD)
[script("bash")]
run *args: verified password closed clear (generate shuffle_count "2" with args) imports copy
    set -euo pipefail
    echo "▶ Running the imported methods in MethodManager (report: {{out}}/run.txt)"
    powershell -NoProfile -ExecutionPolicy Bypass -File .just/run.ps1 -Only imported

# Export each workspace's own top-level methods and import each into every other workspace
[private]
[script("bash")]
imports:
    set -euo pipefail
    lynxer=target/release/lynxer
    names=$(cd "{{out}}" && echo MK*)
    # Each workspace's own top-level methods, listed before any import adds more.
    declare -A own
    for a in $names; do
        own[$a]=$(cd "{{out}}/$a/Methods" && ls *.met | grep -vE '^(Load|Unload)' | tr '\n' '|')
    done
    report="{{out}}/shuffle.txt"
    : > "$report"
    echo "🔀 Importing every method into every other workspace..."
    for a in $names; do
        IFS='|' read -ra mets <<< "${own[$a]}"
        for m in "${mets[@]}"; do
            [ -z "$m" ] && continue
            bundle="{{out}}-bundles/$a/"
            if ! $lynxer export --method "$m" --instrument "{{out}}/$a" --out "$bundle" > /dev/null 2>&1; then
                echo "$a  $m  -> (export failed)" >> "$report"
                continue
            fi
            zip="$bundle$(echo "${m%.met}" | tr ' ' '_').bdl"
            for b in $names; do
                [ "$a" = "$b" ] && continue
                if out=$($lynxer import --bundle "$zip" --instrument "{{out}}/$b" --yes 2>&1); then
                    stem="${m%.met}"
                    if grep -qF "Add Methods/$stem ($a).met" <<< "$out"; then at="Methods/$stem ($a).met"
                    elif grep -qF "Add Methods/$m" <<< "$out"; then at="Methods/$m"
                    else at="(already there: came in with an earlier import)"; fi
                    how=$(grep -m1 -o 'Translate [^:]*' <<< "$out" || true)
                    echo "$a  $m  -> $b  imported as $at${how:+  [$how]}" >> "$report"
                else
                    why=$(grep -m1 BLOCKING <<< "$out" | sed 's/.*\] //' || true)
                    echo "$a  $m  -> $b  BLOCKED: ${why:-$(tail -1 <<< "$out")}" >> "$report"
                fi
            done
        done
    done
    grep -o '\[Translate [^]]*\]' "$report" | sort | uniq -c || true
    echo "📋 $(grep -c 'imported as' "$report") imported, $(grep -c BLOCKED "$report") blocked (report: $report)"
