# Head-exchange loop for MethodManager 4 (tests/features/import/heads.feature, PR smohler/lynxer-archive#18):
# random methods written for one 96-channel head, imported into a workspace
# that only carries the other one. A method moves when every channel of every
# step asks for the same; a VVP96 method whose channels differ is work a 96SV
# cannot do, and its import must block and leave the workspace untouched.
#
#   just mm4::heads                 seed 63, 6 methods per workspace
#   just mm4::heads -Seed 200       another seed
#   just mm4::heads -Methods 10     more methods per workspace
#   just mm4::heads -NoOpen         generate, import and check only: MM4 is left alone
#
# `lynxer mock` writes a VVP96 workspace MK<seed> and a 96SV sibling MK<seed>-2
# with random runnable methods (stamps, transfers, serial dilutions, composed
# workflows, sub-methods); `--with varied-channels` gives about a quarter of
# the VVP96 methods channels that differ. Every method is exported, then
# imported into the other workspace with `--yes`. The script reads each bundle
# itself to decide what must happen and fails unless:
#   - a bundle with a varied VVP96 method blocks, naming each such method,
#     and the destination is byte for byte as it was;
#   - every other bundle imports, its methods name only the destination head,
#     move the same volumes step for step, and open with the
#     `lynxer:revalidate::` Comment and a Show Message;
#   - the seed gave at least one of each going to 96SV.
# Then, as `just mm4` does: clear MM4, copy the workspaces in exactly as
# lynxer left them, open MM4.
#
# In MM4 run the methods listed at the end in test mode, then
# `just mm4::logs`. Whatever MM4 reports goes in tests/data/mm4/.
param(
    [int]$Seed = 63,
    [int]$Methods = 6,
    [switch]$NoOpen
)
$ErrorActionPreference = 'Stop'

$root = Split-Path $PSScriptRoot -Parent
Set-Location $root
$out = Join-Path $root 'target\heads'
$workspaces = 'C:\MethodManager4\Workspaces'
$programdata = 'C:\ProgramData\MethodManager4'
$mm4 = 'C:\Program Files (x86)\Dynamic Devices\MethodManager4\MethodManager.DX.exe'
$lynxer = Join-Path $root 'target\debug\lynxer.exe'
$volume = '<Simple value="{0}\.volume" />\s*<Simple type="[^"]*" value="([^"]*)"'

if (-not $NoOpen -and (Get-Process -Name 'MethodManager.DX' -ErrorAction SilentlyContinue)) {
    throw 'MethodManager is open: close it and run again'
}

# Run lynxer and return what it printed; a non-zero exit stops the script.
function Invoke-Lynxer {
    $text = (& $lynxer @args | Out-String)
    if ($LASTEXITCODE -ne 0) {
        Write-Host $text
        throw "lynxer $($args[0]) failed (exit $LASTEXITCODE)"
    }
    $text
}

# Does any step of the method give its channels different volumes?
function Test-Varied([string]$Path) {
    foreach ($step in ((Get-Content $Path -Raw) -split 'name="CommandName"')) {
        $held = [regex]::Matches($step, ($volume -f '[A-H]\d\d')) | ForEach-Object { $_.Groups[1].Value }
        if (@($held | Sort-Object -Unique).Count -gt 1) { return $true }
    }
    $false
}

# The first channel's volume of every liquid step, in order.
function Get-Volumes([string]$Path) {
    ([regex]::Matches((Get-Content $Path -Raw), ($volume -f 'A01')) | ForEach-Object { $_.Groups[1].Value }) -join ' '
}

function Get-Commands([string]$Path) {
    [regex]::Matches((Get-Content $Path -Raw), 'CommandName" value="([^"]*)"') | ForEach-Object { $_.Groups[1].Value }
}

# Every file of a workspace with its hash: equal before and after means untouched.
function Get-Digest([string]$Dir) {
    (Get-ChildItem $Dir -Recurse -File | Sort-Object FullName |
        ForEach-Object { "$($_.FullName.Substring($Dir.Length)) $((Get-FileHash $_.FullName).Hash)" }) -join "`n"
}

# The workspace's own top-level methods, without the tool load/unload methods.
function Get-Own([string]$Workspace) {
    Get-ChildItem (Join-Path $out "$Workspace\Methods") -File -Filter '*.met' |
        Where-Object Name -notmatch '^(Load|Unload)' | ForEach-Object Name
}

# Export one method and unpack the bundle beside it for reading.
function Export-Bundle([string]$Workspace, [string]$Method) {
    $stem = [IO.Path]::GetFileNameWithoutExtension($Method) -replace ' ', '_'
    $zip = Join-Path $out "bundles\$Workspace\$stem.zip"
    New-Item -ItemType Directory -Force (Split-Path $zip) | Out-Null
    Invoke-Lynxer export --method $Method --instrument (Join-Path $out $Workspace) --out $zip | Out-Null
    Expand-Archive $zip -DestinationPath ($zip -replace '\.zip$', '')
    $zip
}

# Import one bundle into the other workspace and hold it to what the bundle's content demands.
function Test-Import([string]$From, [string]$To, [string]$Source, [string]$Dest, [string]$Method, [string]$Zip) {
    $methods = Join-Path ($Zip -replace '\.zip$', '') "$Source\Methods"
    $inside = Get-ChildItem $methods -Recurse -File -Filter '*.met'
    $label = { param($file) $file.FullName.Substring($methods.Length + 1) -replace '\\', '/' }
    $varied = @($inside | Where-Object { Test-Varied $_.FullName } | ForEach-Object { & $label $_ })
    $destDir = Join-Path $out $Dest
    $before = Get-Digest $destDir
    $log = (& $lynxer import --bundle $Zip --instrument $destDir --yes | Out-String)
    $exit = $LASTEXITCODE
    Set-Content -Path ($Zip -replace '\.zip$', "-into-$Dest.txt") -Value $log -Encoding utf8
    $blocking = @($log -split "`r?`n" | Where-Object { $_ -match '\[BLOCKING\]' })
    $wrong = @()
    if ($varied) {
        $outcome = "BLOCKED  channels differ in $($varied -join ', ')"
        if ($exit -eq 0) { $wrong += 'imported although channels differ' }
        foreach ($name in $varied) {
            $named = $blocking | Where-Object { $_.Contains("$name step") -and $_ -match 'differs from the others' }
            if (-not $named) { $wrong += "no finding names $name" }
        }
        $other = @($blocking | Where-Object { $_ -notmatch 'differs from the others' })
        if ($other) { $wrong += "also blocked by: $($other[0].Trim())" }
        if ((Get-Digest $destDir) -ne $before) { $wrong += "$Dest changed although the import blocked" }
    } else {
        $translate = [regex]::Match($log, "Translate $From to ${To}: (\d+ steps in \d+ methods)")
        $written = @([regex]::Matches($log, 'wrote .*?[\\/]Methods/(.*?\.met)') | ForEach-Object { $_.Groups[1].Value })
        $outcome = if ($translate.Success) { "translated  $($translate.Groups[1].Value)" } else { 'already installed by an earlier import' }
        if ($exit -ne 0) {
            $outcome = 'BLOCKED'
            $wrong += "blocked although every channel is alike: $(if ($blocking) { $blocking[0].Trim() } else { "exit $exit" })"
        }
        foreach ($rel in $written) {
            $installed = Join-Path $destDir "Methods\$rel"
            $left = @(Get-Commands $installed | Where-Object { $_.EndsWith("($From)") } | Sort-Object -Unique)
            if ($left) { $wrong += "$rel still has $($left -join ', ')" }
            $opening = @(Get-Commands $installed | Select-Object -First 2) -join ', '
            $flagged = (Get-Content $installed -Raw) -match "lynxer:revalidate:: $From steps rewritten for $To"
            if ($opening -ne 'Comment, Show Message' -or -not $flagged) { $wrong += "$rel does not open with the revalidate comment and Show Message" }
            $original = Join-Path $methods $rel
            if ((Test-Path $original) -and (Get-Volumes $original) -ne (Get-Volumes $installed)) {
                $wrong += "$rel moves other volumes than the bundle's"
            }
        }
    }
    [pscustomobject]@{
        Pair = "$From to $To"; Source = $Source; Dest = $Dest; Method = $Method
        Blocked = [bool]$varied; Outcome = $outcome; Wrong = $wrong
    }
}

Write-Host '== building'
cargo build -q
if ($LASTEXITCODE -ne 0) { throw 'cargo build failed' }
if (Test-Path $out) { Remove-Item $out -Recurse -Force }

# One pair, so MM4 gets one set of system labware (it differs per seed). Both
# workspaces get the same number of nests, so neither is too small for the other's methods.
Write-Host "== generating (seed $Seed, $Methods methods per workspace)"
Invoke-Lynxer mock --seed $Seed --seed-name --instruments 2 --methods $Methods `
    --with 'runnable,branches,varied-channels,locations=60,tools=VVP96,sibling-tools=96SV' --out $out | Out-Null
$vvp = "MK$Seed"
$sv = (Get-ChildItem $out -Directory -Filter 'MK*' | Where-Object Name -ne $vvp).Name

# Every bundle is exported before any import touches a workspace.
$jobs = @(
    foreach ($side in @(@('VVP96', '96SV', $vvp, $sv), @('96SV', 'VVP96', $sv, $vvp))) {
        foreach ($method in Get-Own $side[2]) {
            @{ From = $side[0]; To = $side[1]; Source = $side[2]; Dest = $side[3]; Method = $method; Zip = Export-Bundle $side[2] $method }
        }
    }
)
Write-Host "== importing $($jobs.Count) bundles"
$runs = @($jobs | ForEach-Object { Test-Import @_ })

$report = $runs | ForEach-Object {
    "$($_.Pair)  $($_.Source) -> $($_.Dest)  $($_.Method)  $($_.Outcome)"
    $_.Wrong | ForEach-Object { "    WRONG: $_" }
}
Set-Content -Path (Join-Path $out 'report.txt') -Value $report -Encoding utf8
$report | ForEach-Object { Write-Host "   $_" }

$wrong = @($runs | Where-Object { $_.Wrong })
if ($wrong) { throw "$($wrong.Count) of $($runs.Count) imports went wrong (report: $out\report.txt)" }
$toSv = @($runs | Where-Object Pair -eq 'VVP96 to 96SV')
$blocked = @($toSv | Where-Object Blocked).Count
if ($blocked -eq 0 -or $blocked -eq $toSv.Count) {
    throw "seed $Seed gave $blocked blocked of $($toSv.Count) going to 96SV: both a varied and a plain bundle are needed, try another -Seed"
}
Write-Host "== checked: $(@($runs | Where-Object { -not $_.Blocked }).Count) imported, $blocked blocked for channels that differ"

if ($NoOpen) {
    Write-Host "== workspaces left in $out"
    return
}

Write-Host "== clearing $workspaces and $programdata"
foreach ($dir in $workspaces, $programdata) {
    New-Item -ItemType Directory -Force $dir | Out-Null
    Get-ChildItem $dir -Force | Remove-Item -Recurse -Force
}
foreach ($name in $vvp, $sv) { Copy-Item (Join-Path $out $name) $workspaces -Recurse }
Copy-Item (Join-Path $out 'ProgramData\Labware') $programdata -Recurse

# From its install folder: Run Script compiles against DLLs beside the exe.
Start-Process -FilePath $mm4 -WorkingDirectory (Split-Path $mm4)
Write-Host '== MethodManager is opening. Run in test mode:'
foreach ($run in $runs) {
    if ($run.Blocked) {
        Write-Host "   workspace $($run.Source): Methods\$($run.Method)   (blocked for 96SV; it must still run where it was written)"
    } else {
        Write-Host "   workspace $($run.Dest): Methods\$($run.Method)   ($($run.Pair); written on $($run.Source))"
    }
}
Write-Host '   then: just mm4::logs'
