# Run methods in MethodManager 4 with no clicks (PR smohler/lynxer-archive#23): for each workspace in
# C:\MethodManager4\Workspaces, open MM4 on it, run its top-level methods one
# by one in simulation mode, and write what MM4 said about each.
#
#   just mm4::run                          every workspace, every top-level method
#   just mm4::run -Only translated         only methods a head exchange rewrote
#   just mm4::run -Only imported           only methods that came in by import
#   just mm4::run -Workspace MK42,MK7      these workspaces
#   just mm4::run -Method 'Stamp'          methods whose file name matches
#   just mm4::run -Timeout 1200            seconds one method may take (default 900)
#
# Report: target/mm4/run.txt, one line per workspace and method:
#   passed | failed | paused | did not start | timed out | workspace did not open
# Where a method came from and its `Translate A to B` are read from
# target/mm4/shuffle.txt when `just mm4::shuffle` wrote one.
#
# How MM4 is driven (found in its assemblies, confirmed on MM4 1.4.9217):
# - The exe takes `SettingsFile=<name>` (a file in %LOCALAPPDATA%\MethodManager4)
#   and `ServerSettingsFile=<name>` (a file in C:\ProgramData\MethodManager4).
#   This script writes its own two files there and removes them at the end;
#   the developer's own settings are never touched and MM4's server stays off.
# - `LastWorkspaceName` is the workspace MM4 opens. `StartupUser=Administrator`
#   skips the login: as User, MM4 refuses a method without the User flag, and
#   no mock method has it.
# - Opening a workspace shows `Initialize Workspace Hardware`; it is closed by
#   window message. Nothing is connected or initialised.
# - The remote server (127.0.0.1 only) takes one JSON object per connection.
#   `SetExecuteMode False` puts MM4 in simulation mode; the script stops the
#   workspace unless MM4 confirms it. It never asks for execute mode.
# - `StartMethod` wants the file name under Methods\ (`Stamp (MK7).met`) and the
#   remote-client password. Set MM4_REMOTE_PASSWORD to it: MM4 keeps it
#   encrypted in C:\ProgramData\MethodManager4\8ef98ca23.brk, and falls back
#   to its factory default when the mm4 recipes have cleared that folder.
# - A `Show Message` step (every translated method opens with one) waits on a
#   dialog while MM4 still reports the method as busy; the script presses OK
#   and says so in the report. Any other dialog is left for the timeout.
# - A workspace MM4 has not opened before also says its initialisation order
#   changed (OK) and asks to save on closing the hardware dialog (No). Each
#   dialog is answered once; with more than 8 dialogs open (MM4's pipettor
#   panels aside) the script stops and ends MM4 instead of prodding further.
# - After any method that does not pass, MM4 is restarted so the next method
#   does not inherit tips, a tool or an open dialog.
# - MM4 can accept StartMethod and never run the method; it then still reports
#   the previous result. A method passes only once MM4 was seen busy or its log
#   (Output\*.log) says it started; otherwise MM4 is restarted and the method
#   tried once more (when an earlier one ran), then it "did not start".
param(
    [string[]]$Workspace,
    [string]$Method = '',
    [ValidateSet('all', 'imported', 'translated')][string]$Only = 'all',
    [int]$Timeout = 900,
    [int]$Port = 47000,
    # Also the methods in folders under Methods\ (the Tour), each started by
    # its path there (`Tour\Every Command.met`).
    [switch]$Deep
)
$ErrorActionPreference = 'Stop'
. (Join-Path $PSScriptRoot 'remote.ps1')

$root = Split-Path $PSScriptRoot -Parent
$workspaces = 'C:\MethodManager4\Workspaces'
$report = Join-Path $root 'target\mm4\run.txt'
$shuffle = Join-Path $root 'target\mm4\shuffle.txt'
$password = $env:MM4_REMOTE_PASSWORD

if (Get-Process -Name 'MethodManager.DX' -ErrorAction SilentlyContinue) {
    throw 'MethodManager is open: close it and run again'
}
if (-not $password) {
    throw 'Set MM4_REMOTE_PASSWORD to the remote-client password of this MM4 install'
}

# The methods Lynx.config names as a tool's LoadToolMethod or
# UnloadToolMethod (`Load24.met`, `MagRod\Load96-MagRod.met`, lowercase).
# MM4 runs them inside Load Tool and Unload Tool; run alone they leave a tool
# on the arm. Found by Lynx.config, not by name: a hashed workspace renames them.
function Get-ToolMethods([string]$Name) {
    $config = Join-Path $workspaces "$Name\Configuration\Lynx.config"
    if (-not (Test-Path $config)) { return @() }
    $text = Get-Content -Raw $config
    $found = [regex]::Matches($text, '<(?:Load|Unload)ToolMethod>([^<]+)</')
    @($found | ForEach-Object { ($_.Groups[1].Value.Trim() + '.met').ToLower() })
}

# The workspace's own top-level methods (with -Deep, those in folders too),
# with where each came from, without its tool changes.
function Get-Methods([string]$Name) {
    $origin = @{}
    if (Test-Path $shuffle) {
        $line = '^(\S+)\s+.*?-> ' + [regex]::Escape($Name) + '\s+imported as Methods/(.+?\.met)(?:\s+\[(Translate [^\]]+)\])?$'
        foreach ($m in Select-String -Path $shuffle -Pattern $line) {
            $g = $m.Matches[0].Groups
            $origin[$g[2].Value] = @{ From = $g[1].Value; How = $g[3].Value }
        }
    }
    $methods = Join-Path $workspaces "$Name\Methods"
    $tools = Get-ToolMethods $Name
    Get-ChildItem $methods -Filter *.met -Recurse:$Deep |
        Where-Object { $_.Name -match $Method } |
        ForEach-Object {
            $file = $_.FullName.Substring($methods.Length + 1)
            if ($tools -contains $file.ToLower()) { return }
            $o = $origin[$file]
            [pscustomobject]@{ File = $file; From = $o.From; How = $o.How }
        } |
        Where-Object {
            $Only -eq 'all' -or ($Only -eq 'imported' -and $_.From) -or ($Only -eq 'translated' -and $_.How)
        }
}

# How many times MM4 logged starting `$File` in workspace `$Name`.
function Get-Starts([string]$Name, [string]$File) {
    $logs = Join-Path $workspaces "$Name\Output\*.log"
    if (-not (Test-Path $logs)) { return 0 }
    @(Select-String -Path $logs -SimpleMatch -Pattern "Process '$File' MethodStarted").Count
}

# Start one method and wait for MM4 to finish it. MM4 can accept StartMethod
# and never run the method (seen on four-tool rigs after a first method
# passed). Its last result is then still the previous method's, so a pass
# counts only once MM4 was seen busy or logged the start.
function Invoke-Method([string]$Name, [string]$File) {
    $before = Get-Starts $Name $File
    $seen = $false
    $start = Send-MM4 StartMethod -Name $File -Password $password -Port $Port
    if ($start.Error -ne 0) { return @{ Result = 'did not start'; Detail = "$($mm4Errors[$start.Error]): $($start.Result)" } }
    # A stopwatch, not the wall clock: that jumps when the PC sleeps mid-method.
    $running = [Diagnostics.Stopwatch]::StartNew()
    $answered = 0
    while ($running.Elapsed.TotalSeconds -lt $Timeout) {
        Start-Sleep -Milliseconds 1000
        # Dialogs piling up mean something this script does not understand: stop.
        # MM4's own panels (one per pipette tool) do not count.
        $open = @(Get-MM4Dialogs).Count
        if ($open -gt 8) { return @{ Result = 'failed'; Detail = "MM4 had $open dialogs open $(Get-Dialogs)" } }
        $answered += Confirm-MM4Messages
        $state = Send-MM4 GetMethodState -Port $Port
        if ($state.MethodState -ge 2) { $seen = $true }
        elseif (-not $seen -and (Get-Starts $Name $File) -le $before) {
            if ($running.Elapsed.TotalSeconds -lt 20) { continue }
            return @{ Result = 'did not start'; Detail = "MM4 accepted StartMethod but never ran it $(Get-Dialogs)" }
        }
        if ($state.MethodState -eq 1) {
            $r = Get-Outcome
            if ($answered) { $r.Detail = "$($r.Detail) (answered OK to $answered Show Message)".Trim() }
            return $r
        }
        if ($state.MethodState -ge 3) {
            $why = (Send-MM4 GetLastErrorMessage -Port $Port).Result
            $kind = if ($state.MethodState -eq 4) { 'failed' } else { 'paused' }
            return @{ Result = $kind; Detail = "at $($state.Result.Trim()): $why $(Get-Dialogs)" }
        }
    }
    @{ Result = 'timed out'; Detail = "after $Timeout s $(Get-Dialogs)" }
}

# What MM4 recorded for the method that just ended.
function Get-Outcome {
    $last = Send-MM4 GetLastMethodResult -Port $Port
    switch ($last.LastMethodResult) {
        1 { @{ Result = 'passed'; Detail = '' } }
        2 { @{ Result = 'failed'; Detail = "interrupted: $($last.Result)" } }
        3 { @{ Result = 'failed'; Detail = "$($last.Result): $((Send-MM4 GetLastErrorMessage -Port $Port).Result)" } }
        default { @{ Result = 'failed'; Detail = 'MM4 kept no result' } }
    }
}

# Titles of whatever MM4 has open besides its main window, for the report.
function Get-Dialogs {
    $titles = Get-MM4Dialogs | ForEach-Object { ($_.Text -split ' :: ')[0] } | Where-Object { $_ }
    if ($titles) { "[open: $($titles -join '; ')]" }
}

New-Item -ItemType Directory -Force (Split-Path $report) | Out-Null
[IO.File]::WriteAllText($report, '')
$names = if ($Workspace) { $Workspace -split ',' } else { (Get-ChildItem $workspaces -Directory).Name }
$count = @{}
try {
    foreach ($name in $names) {
        $methods = @(Get-Methods $name)
        if (-not $methods) { continue }
        Write-Host "== $name ($($methods.Count) methods)"
        $open = $false
        foreach ($m in $methods) {
            if (-not $open) {
                $problem = Start-MM4 -Name $name -Workspaces $workspaces -Port $Port
                if ($problem) {
                    $count['workspace did not open'] = 1 + $count['workspace did not open']
                    [IO.File]::AppendAllText($report, "$name  -  workspace did not open  $problem`r`n")
                    Write-Host "   workspace did not open: $problem"
                    break
                }
                $open = $true
                $ran = $false
            }
            $clock = [Diagnostics.Stopwatch]::StartNew()
            $r = Invoke-Method $name $m.File
            # After a pass MM4 can ignore the next StartMethod (all five of the
            # 2026-12-03 sweep's misses): a fresh MM4 gets one more try.
            if ($r.Result -eq 'did not start' -and $ran) {
                Stop-MM4
                $problem = Start-MM4 -Name $name -Workspaces $workspaces -Port $Port
                if (-not $problem) { $r = Invoke-Method $name $m.File }
            }
            $ran = $true
            $count[$r.Result] = 1 + $count[$r.Result]
            $tags = (@($(if ($m.From) { "from $($m.From)" }), $m.How) | Where-Object { $_ }) -join ', '
            $line = '{0}  {1}  {2}  {3:n0}s{4}{5}' -f $name, $m.File, $r.Result, $clock.Elapsed.TotalSeconds,
                $(if ($tags) { "  [$tags]" }), $(if ($r.Detail) { "  $($r.Detail)" })
            [IO.File]::AppendAllText($report, "$line`r`n")
            Write-Host "   $($line.Substring($name.Length + 2))"
            if ($r.Result -ne 'passed') { Stop-MM4; $open = $false }
        }
        Stop-MM4
    }
} finally {
    Stop-MM4
    Remove-MM4Settings
}
$summary = ($count.Keys | Sort-Object | ForEach-Object { "$($count[$_]) $_" }) -join ', '
Write-Host "Done: $summary (report: $report)"
