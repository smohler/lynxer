# Places and steps shared by the MethodManager 4 recipes (.just/mm4.just,
# .just/shuffle.just). Imported; recipes here are private building blocks.

mm4_workspaces := "/c/MethodManager4/Workspaces"
mm4_programdata := "/c/ProgramData/MethodManager4"
mm4_exe := "/c/Program Files (x86)/Dynamic Devices/MethodManager4/MethodManager.DX.exe"
mm4_exe_win := 'C:\Program Files (x86)\Dynamic Devices\MethodManager4\MethodManager.DX.exe'
out := "target/mm4"
count := env_var_or_default("MM4_COUNT", "10")

# Refuse an MM4 other than the one mm4.lock names (#14), unless MM4_UNVERIFIED=1
[private]
[script("bash")]
verified:
    set -euo pipefail
    locked=$(sed -n 's/^version = "\(.*\)"$/\1/p' mm4.lock)
    installed=$(powershell -NoProfile -Command "(Get-Item '{{mm4_exe_win}}').VersionInfo.FileVersion" | tr -d '\r')
    [ "$installed" = "$locked" ] && exit 0
    if [ "${MM4_UNVERIFIED:-}" = "1" ]; then
        echo "⚠ MethodManager $installed is not the verified $locked (mm4.lock): running anyway (MM4_UNVERIFIED=1)"
        exit 0
    fi
    echo "❌ MethodManager $installed is installed, but lynxer is verified against $locked (mm4.lock)"
    echo "   Moving to a new MM4 is deliberate (see mm4.lock); MM4_UNVERIFIED=1 runs anyway"
    exit 1

# Refuse while MethodManager is open: the next step clears its folders
[private]
[script("bash")]
closed:
    set -euo pipefail
    if tasklist //FI "IMAGENAME eq MethodManager.DX.exe" | grep -q MethodManager; then
        echo "❌ MethodManager is open: close it and run again"
        exit 1
    fi

# Refuse before clearing anything when the unattended run could not start a method
[private]
[script("bash")]
password:
    set -euo pipefail
    if [ -z "${MM4_REMOTE_PASSWORD:-}" ]; then
        echo "❌ Set MM4_REMOTE_PASSWORD to the remote-client password of this MM4 install"
        echo "   (PowerShell: \$env:MM4_REMOTE_PASSWORD = '...'; never commit it)"
        exit 1
    fi

# Empty MM4's workspaces and ProgramData, and the previous generation
[private]
[script("bash")]
clear:
    set -euo pipefail
    echo "🧹 Clearing {{mm4_workspaces}} and {{mm4_programdata}} (keeping MM4's password files)..."
    # *.brk hold MM4's passwords, the remote-client one included: deleting them
    # resets MM4 to a default the unattended runs do not know.
    rm -rf "{{mm4_workspaces}}"/* "{{out}}" "{{out}}-bundles"
    find "{{mm4_programdata}}" -mindepth 1 -maxdepth 1 ! -name '*.brk' -exec rm -rf {} +

# `n` random workspaces of `methods` methods each into target/mm4
[private]
[script("bash")]
generate n methods with *args:
    set -euo pipefail
    echo "🔨 Building (release)..."
    cargo build --release -q
    echo "🎲 Generating..."
    target/release/lynxer mock --methods {{methods}} --seed-name --with {{with}} {{args}} --fleet --instruments {{n}} --out "{{out}}" \
        | grep -E "seed|->" || true

# Copy what target/mm4 holds into MM4: the workspaces and the system labware
[private]
[script("bash")]
copy:
    set -euo pipefail
    names=$(cd "{{out}}" && echo MK*)
    echo "📂 Copying $names and system labware..."
    for name in $names; do cp -r "{{out}}/$name" "{{mm4_workspaces}}/"; done
    mkdir -p "{{mm4_programdata}}"
    cp -r "{{out}}/ProgramData/Labware" "{{mm4_programdata}}/"

# Open MethodManager for a person to use (it asks for a login)
[private]
[script("bash")]
launch:
    set -euo pipefail
    echo "🚀 Opening MethodManager ($(cd "{{mm4_workspaces}}" && ls -d MK* | wc -l) workspaces)"
    # From its install folder: Run Script compiles against MethodManager.Core.dll
    # and friends by relative path (tests/data/mm4/MK42-Tour-Script.log).
    (cd "$(dirname "{{mm4_exe}}")" && "./$(basename "{{mm4_exe}}")" >/dev/null 2>&1 &)
