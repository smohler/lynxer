# MM4 process and remote-server plumbing for run.ps1 (see its header for what
# was learned about MM4). Dot-sourced; nothing here runs on its own.

$mm4Exe = 'C:\Program Files (x86)\Dynamic Devices\MethodManager4\MethodManager.DX.exe'
$mm4Settings = Join-Path $env:LOCALAPPDATA 'MethodManager4\lynxer.run.config'
$mm4Server = 'C:\ProgramData\MethodManager4\lynxer.server.config'
# MethodMgr4Client.MM4RemoteCommand, the ones the run needs.
$mm4Commands = @{
    StartMethod = 1; StopMethod = 2; GetMethodState = 3; GetLastMethodResult = 4
    GetApplicationState = 5; GetLastErrorMessage = 18; SetExecuteMode = 20
}

Add-Type @'
using System; using System.Text; using System.Collections.Generic; using System.Runtime.InteropServices;
public static class MM4Window {
  delegate bool EnumProc(IntPtr h, IntPtr l);
  [DllImport("user32.dll")] static extern bool EnumWindows(EnumProc p, IntPtr l);
  [DllImport("user32.dll")] static extern bool EnumChildWindows(IntPtr h, EnumProc p, IntPtr l);
  [DllImport("user32.dll")] static extern uint GetWindowThreadProcessId(IntPtr h, out uint pid);
  [DllImport("user32.dll", CharSet=CharSet.Unicode)] static extern int GetWindowText(IntPtr h, StringBuilder s, int n);
  [DllImport("user32.dll")] static extern bool IsWindowVisible(IntPtr h);
  [DllImport("user32.dll")] static extern bool PostMessage(IntPtr h, uint m, IntPtr w, IntPtr l);
  static string Text(IntPtr h) { var s = new StringBuilder(512); GetWindowText(h, s, 512); return s.ToString(); }
  // Visible top-level windows of a process: handle -> "title :: child texts".
  public static Dictionary<IntPtr, string> Top(uint pid) {
    var r = new Dictionary<IntPtr, string>();
    EnumWindows((h, l) => { uint p; GetWindowThreadProcessId(h, out p);
      if (p == pid && IsWindowVisible(h)) { var kids = new List<string>();
        EnumChildWindows(h, (k, l2) => { var t = Text(k); if (t.Length > 0 && IsWindowVisible(k)) kids.Add(t); return true; }, IntPtr.Zero);
        r[h] = Text(h) + " :: " + string.Join(" | ", kids.ToArray()); }
      return true; }, IntPtr.Zero);
    return r; }
  public static void Close(IntPtr h) { PostMessage(h, 0x10, IntPtr.Zero, IntPtr.Zero); }
  // Press the button of a window whose text is `button`; false when it has none.
  public static bool Press(IntPtr top, string button) {
    IntPtr found = IntPtr.Zero;
    EnumChildWindows(top, (k, l) => { if (Text(k) == button && IsWindowVisible(k)) found = k; return found == IntPtr.Zero; }, IntPtr.Zero);
    if (found != IntPtr.Zero) PostMessage(found, 0x00F5, IntPtr.Zero, IntPtr.Zero);
    return found != IntPtr.Zero; }
}
'@

# MethodManager.Interop.MM4RemoteError, by number.
$mm4Errors = 'OK', 'NoWorkspace', 'ApplicationBlocked', 'EStopEngaged', 'PermissionLevelNotUser',
    'MethodPermissionLevelNotUser', 'DevicesNotReady', 'NotExecutionMode', 'MethodAlreadyRunning', 'UnknownVariable',
    'VariableIsReadOnly', 'UnknownDevice', 'UnknownWorktable', 'UnknownQuery', 'UnknownInput', 'UnknownMethod',
    'RemoteControlPswdNotValid', 'NoMethodRunning', 'BadCommandFormat', 'ApplicationError', 'ClientSideError',
    'SubMethodOnly'
# One command to MM4's remote server; the reply as an object.
function Send-MM4 {
    param([string]$Command, [string]$Name = '', [string]$Value = '', [string]$Password = '', [int]$Port = 47000)
    $json = '{{"Command":{0},"ItemName":{1},"ItemValue":{2},"Password":{3}}}' -f $mm4Commands[$Command],
        (ConvertTo-Json $Name), (ConvertTo-Json $Value), (ConvertTo-Json $Password)
    $client = New-Object Net.Sockets.TcpClient
    try {
        $client.Connect('127.0.0.1', $Port)
        $stream = $client.GetStream()
        $stream.ReadTimeout = 30000
        $out = [Text.Encoding]::ASCII.GetBytes($json)
        $stream.Write($out, 0, $out.Length)
        $buf = New-Object byte[] 65536
        $n = $stream.Read($buf, 0, $buf.Length)
        [Text.Encoding]::ASCII.GetString($buf, 0, $n).Trim([char]0, ' ') | ConvertFrom-Json
    } finally { $client.Close() }
}

# Every visible top-level window MM4 has open.
function Get-MM4Windows {
    foreach ($p in Get-Process MethodManager.DX -ErrorAction SilentlyContinue) {
        $windows = [MM4Window]::Top([uint32]$p.Id)
        foreach ($h in $windows.Keys) { [pscustomobject]@{ Handle = $h; Text = $windows[$h] } }
    }
}

# What MM4 has open besides its main window and its own panels (a pipettor
# panel per tool: a four-tool rig shows 9 windows mid-method with no dialog,
# tests/data/mm4/MK2502877348344245060-shuffle-windows.log).
function Get-MM4Dialogs {
    Get-MM4Windows | Where-Object { $_.Text -notmatch '^(Method Manager 4|SV Pipettor|VVP)' }
}

# Press OK on every open `Show Message` dialog; how many were answered.
$mm4Answered = @{}
function Confirm-MM4Messages {
    $pressed = 0
    Get-MM4Windows | Where-Object { $_.Text -like 'Show Message ::*' } | ForEach-Object {
        # A dialog may still be closing on the next look: count it once.
        if ([MM4Window]::Press($_.Handle, 'OK') -and -not $script:mm4Answered[$_.Handle]) {
            $script:mm4Answered[$_.Handle] = $true
            $pressed++
        }
    }
    $pressed
}
# The two files MM4 is pointed at: this workspace, no login, server on localhost.
function Write-MM4Settings([string]$Name, [string]$Workspaces, [int]$Port) {
    $simple = { param($pairs) ($pairs.GetEnumerator() | ForEach-Object { "    <Simple name=`"$($_.Key)`" value=`"$($_.Value)`" />" }) -join "`r`n" }
    $app = [ordered]@{
        FormLeft = 80; FormTop = 60; FormWidth = 1200; FormHeight = 700
        WorkspaceRepositoryPath = $Workspaces; LastWorkspaceName = $Name
        ShowLoginAtStart = 'False'; LoadDdiDefaultLabware = 'True'; MaxOutputLines = 250; MaxLogFileSizeMeg = 5
        ConcurrentProcessesAllowed = 'False'; ConcurrentDelay = 500; SnapshotRecovery = 'False'
        StartupUser = 'Administrator'
    }
    $server = [ordered]@{
        TcpServerEnabled = 'True'; TcpServerAddress = '127.0.0.1'; TcpServerPort = $Port
        TraceOn = 'False'; EnableAllUserLevels = 'True'; ResponseDelayMS = 0
    }
    $wrap = "<Complex name=`"Root`" type=`"MethodManager.DX.Models.{0}, MethodManager.DX`">`r`n  <Properties>`r`n{1}`r`n  </Properties>`r`n</Complex>"
    foreach ($path in $mm4Settings, $mm4Server) { New-Item -ItemType Directory -Force (Split-Path $path) | Out-Null }
    [IO.File]::WriteAllText($mm4Settings, ($wrap -f 'MMAppSettings', (& $simple $app)))
    [IO.File]::WriteAllText($mm4Server, ($wrap -f 'MMServerSettings', (& $simple $server)))
}

function Remove-MM4Settings {
    Remove-Item $mm4Settings, $mm4Server -Force -ErrorAction SilentlyContinue
}

# Open MM4 on a workspace and bring it to simulation mode, ready for a method.
# Returns nothing when ready, else what went wrong.
function Start-MM4([string]$Name, [string]$Workspaces, [int]$Port, [int]$Wait = 90) {
    Write-MM4Settings $Name $Workspaces $Port
    $script:mm4Startup = @{ Closed = $null; Done = $false }
    $script:mm4Answered = @{}
    $dir = Split-Path $mm4Exe
    # From its install folder: Run Script compiles against DLLs beside the exe.
    Start-Process -FilePath $mm4Exe -WorkingDirectory $dir -ArgumentList @(
        "SettingsFile=$(Split-Path $mm4Settings -Leaf)", "ServerSettingsFile=$(Split-Path $mm4Server -Leaf)") | Out-Null
    $waited = [Diagnostics.Stopwatch]::StartNew()
    while ($waited.Elapsed.TotalSeconds -lt $Wait) {
        Start-Sleep -Milliseconds 500
        $windows = @(Get-MM4Windows)
        # A dialog this script does not know can multiply when prodded: stop at once.
        $dialogs = @(Get-MM4Dialogs).Count
        if ($dialogs -gt 8) { return "MM4 had $dialogs dialogs open during startup" }
        if (-not (Test-MM4Ready $windows $Name $Workspaces $Port)) { continue }
        Send-MM4 SetExecuteMode -Value 'False' -Port $Port | Out-Null
        # 2 = simulation mode. Never run a method without it.
        if ((Send-MM4 GetApplicationState -Port $Port).ApplicationState -band 2) { return }
        return 'MM4 did not confirm simulation mode'
    }
    $titles = (Get-MM4Windows | ForEach-Object { ($_.Text -split ' :: ')[0] }) -join '; '
    "not ready after $Wait s [open: $titles]"
}

# Is MM4 past its startup? The workspace loads, the Administrator login is
# applied, then (when the workspace asks for it) the hardware dialog opens.
# A workspace MM4 has not opened before first says its initialisation order
# changed (OK), and closing the hardware dialog then asks to save (No, so the
# workspace stays as generated). Each dialog is answered once per look, and
# the hardware dialog is asked to close once: asking again while another
# dialog sits on it opens a new save prompt every time.
function Test-MM4Ready($Windows, [string]$Name, [string]$Workspaces, [int]$Port) {
    $busy = $false
    foreach ($w in $Windows) {
        if ($w.Text -like 'Hardware Initialization Reorder ::*') { [void][MM4Window]::Press($w.Handle, 'OK'); $busy = $true }
        elseif ($w.Text -like '*Do you want to save these settings*') { [void][MM4Window]::Press($w.Handle, '&No'); $busy = $true }
    }
    if ($busy) { return $false }
    $dialog = $Windows | Where-Object { $_.Text -like 'Initialize Workspace Hardware ::*Connect Selected Components*' }
    if ($dialog) {
        if (-not $script:mm4Startup.Closed) {
            [MM4Window]::Close(@($dialog)[0].Handle)
            $script:mm4Startup.Closed = Get-Date
        }
        return $false
    }
    if ($script:mm4Startup.Closed) { $script:mm4Startup.Done = $true }
    if (-not ($Windows | Where-Object { $_.Text -like "Method Manager 4 ``[Administrator``] ``[$Name``] ::*" })) { return $false }
    $settings = Join-Path $Workspaces "$Name\WorkspaceSettings.config"
    $shows = (Test-Path $settings) -and ((Get-Content $settings -Raw) -match '(?i)<ShowWhenOpeningWorkpace>\s*true')
    if ($shows -and -not $script:mm4Startup.Done) { return $false }
    try { $state = Send-MM4 GetApplicationState -Port $Port } catch { return $false }
    # 1 = workspace loaded, 32 = blocked by a dialog or a load in progress.
    $state.Item -eq $Name -and ($state.ApplicationState -band 33) -eq 1
}
# Close MM4 the way a person would (close, then Yes to "Are you sure"), and
# end the process only when that does not work.
function Stop-MM4 {
    $running = @(Get-Process MethodManager.DX -ErrorAction SilentlyContinue)
    foreach ($p in $running) { [void]$p.CloseMainWindow() }
    $waited = [Diagnostics.Stopwatch]::StartNew()
    while ($waited.Elapsed.TotalSeconds -lt 15 -and ($running | Where-Object { -not $_.HasExited })) {
        Start-Sleep -Milliseconds 300
        Get-MM4Windows | Where-Object { $_.Text -like 'Exit Method Manager ::*' } |
            ForEach-Object { [void][MM4Window]::Press($_.Handle, '&Yes') }
    }
    foreach ($p in $running | Where-Object { -not $_.HasExited }) {
        try { $p.Kill(); [void]$p.WaitForExit(10000) } catch { }
    }
}