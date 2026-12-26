# Measures memory and CPU of the installed Dock Studio with different WebView2 options.
# Changes nothing: the options are passed to the copies it starts, not saved.
# See docs/WINDOWS_TESTS.md, part 9. Keep this file ASCII: Windows PowerShell 5.1 runs it.
param(
    [string]$App = "$env:LOCALAPPDATA\Dock Studio\dock.exe",
    [string[]]$Only,
    [int]$Rounds = 2,
    [int]$SettleSeconds = 45,
    [int]$IdleSeconds = 30,
    [int]$HoverSeconds = 6
)

$ErrorActionPreference = 'Stop'
$title = 'Dock Studio Dock'

# The same as wry's default. Options replace that list, so each one repeats it.
$features = '--disable-features=msWebOOUI,msPdfOOUI,msSmartScreenProtection'
$options = @(
    @{ Name = 'default'; Flags = @($features) }
    @{ Name = 'no-spare'; Flags = @("$features,SpareRendererForSitePerProcess") }
    @{ Name = 'one-renderer'; Flags = @($features, '--renderer-process-limit=1') }
    @{ Name = 'gpu-inside'; Flags = @($features, '--in-process-gpu') }
    @{ Name = 'no-gpu'; Flags = @($features, '--disable-gpu') }
    @{ Name = 'small-heap'; Flags = @($features, '--js-flags=--scavenger_max_new_space_capacity_mb=8') }
)
if ($Only) {
    $Only = $Only -split ',' # powershell -File passes a list as one text
    $unknown = $Only | Where-Object { $_ -notin $options.Name }
    if ($unknown) { throw "Unknown option: $unknown. Choose from: $($options.Name -join ', ')" }
    $options = @($options | Where-Object { $_.Name -in $Only })
}

if (-not ('DockPointer' -as [type])) {
    Add-Type @'
using System;
using System.Runtime.InteropServices;
public static class DockPointer {
    public struct Point { public int X, Y; }
    public struct Rect { public int Left, Top, Right, Bottom; }
    [DllImport("user32.dll", CharSet = CharSet.Unicode)] static extern IntPtr FindWindow(string type, string title);
    [DllImport("user32.dll")] static extern bool GetWindowRect(IntPtr window, out Rect rect);
    [DllImport("user32.dll")] static extern bool GetCursorPos(out Point point);
    [DllImport("user32.dll")] static extern bool SetCursorPos(int x, int y);
    public static int[] Window(string title) {
        Rect r;
        IntPtr window = FindWindow(null, title);
        if (window == IntPtr.Zero || !GetWindowRect(window, out r)) return null;
        return new[] { r.Left, r.Top, r.Right, r.Bottom };
    }
    public static int[] Get() { Point p; GetCursorPos(out p); return new[] { p.X, p.Y }; }
    public static void Move(int x, int y) { SetCursorPos(x, y); }
}
'@
}

function Get-DockProcesses {
    $all = @(Get-CimInstance Win32_Process -Filter "Name = 'dock.exe' OR Name = 'msedgewebview2.exe'")
    $found = @($all | Where-Object { $_.Name -eq 'dock.exe' -and $_.ExecutablePath -eq $App })
    $next = $found
    while ($next.Count) {
        $ids = @($next | ForEach-Object { $_.ProcessId })
        $next = @($all | Where-Object { $_.Name -eq 'msedgewebview2.exe' -and $_.ParentProcessId -in $ids })
        $found += $next
    }
    $found
}

function Stop-Dock {
    $old = @(Get-DockProcesses | ForEach-Object { $_.ProcessId })
    if (-not $old.Count) { return }
    Start-Process $App -ArgumentList '--quit' -Wait
    for ($i = 0; $i -lt 40; $i++) {
        if (-not (Get-Process -Id $old -ErrorAction SilentlyContinue)) { return }
        Start-Sleep -Milliseconds 500
    }
    throw 'Dock Studio did not close. Quit it from its tray icon, then run this again.'
}

# CPU use in percent of the whole machine, while $Work runs.
function Measure-Cpu([scriptblock]$Work) {
    $before = @{}
    foreach ($p in Get-DockProcesses) { $before[[int]$p.ProcessId] = $p.UserModeTime + $p.KernelModeTime }
    $clock = [Diagnostics.Stopwatch]::StartNew()
    & $Work
    $used = 0.0
    foreach ($p in Get-DockProcesses) {
        $used += $p.UserModeTime + $p.KernelModeTime
        if ($before.ContainsKey([int]$p.ProcessId)) { $used -= $before[[int]$p.ProcessId] }
    }
    100 * ($used / 1e7) / $clock.Elapsed.TotalSeconds / [Environment]::ProcessorCount
}

function Move-OverDock {
    $r = [DockPointer]::Window($title)
    if (-not $r) { throw 'The dock window was not found. Turn the dock on in Settings.' }
    $start = [DockPointer]::Get()
    $middle = ($r[0] + $r[2]) / 2
    $reach = ($r[2] - $r[0]) * 0.4
    $y = [int]($r[1] + ($r[3] - $r[1]) * 0.65)
    $clock = [Diagnostics.Stopwatch]::StartNew()
    while ($clock.Elapsed.TotalSeconds -lt $HoverSeconds) {
        [DockPointer]::Move([int]($middle + $reach * [Math]::Sin($clock.Elapsed.TotalSeconds * 3)), $y)
        Start-Sleep -Milliseconds 8
    }
    [DockPointer]::Move($start[0], $start[1])
}

function Measure-Option($Option) {
    Stop-Dock
    $env:WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS = $Option.Flags -join ' '
    Start-Process $App
    Start-Sleep -Seconds $SettleSeconds

    $result = [ordered]@{ Option = $Option.Name; Note = '' }
    $browser = @(Get-DockProcesses | Where-Object { $_.Name -ne 'dock.exe' -and $_.CommandLine -notmatch '--type=' })
    if (-not $browser.Count) {
        $result.Note = 'did not start'
        return [pscustomobject]$result
    }
    foreach ($flag in $Option.Flags) {
        foreach ($b in $browser) {
            if (-not $b.CommandLine.Contains($flag)) {
                $result.Note = "not applied: $flag"
                return [pscustomobject]$result
            }
        }
    }

    $result.Idle = Measure-Cpu { Start-Sleep -Seconds $IdleSeconds }
    $all = @(Get-DockProcesses)
    $result.WebViews = @($all | Where-Object { $_.Name -ne 'dock.exe' }).Count
    $result.WorkingSet = ($all | Measure-Object WorkingSetSize -Sum).Sum / 1MB
    $result.Private = ($all | Measure-Object PrivatePageCount -Sum).Sum / 1MB
    $result.Hover = Measure-Cpu { Move-OverDock }
    [pscustomobject]$result
}

# Every run, so that it shows how much they differ.
function Join-Runs($Runs, [string]$Property, [string]$Format) {
    ($Runs | ForEach-Object { $_.$Property.ToString($Format, [cultureinfo]::InvariantCulture) }) -join ' / '
}

if (-not (Test-Path -LiteralPath $App)) { throw "Not found: $App. Install Dock Studio first, or pass -App with the path of dock.exe." }
$App = (Resolve-Path -LiteralPath $App).ProviderPath
if (Get-CimInstance Win32_Process -Filter "Name = 'dock.exe'" | Where-Object { $_.ExecutablePath -ne $App }) {
    throw 'Another copy of Dock Studio is running, for example a development build. Quit it from its tray icon first.'
}

$total = $options.Count * $Rounds
$minutes = [Math]::Ceiling($total * ($SettleSeconds + $IdleSeconds + $HoverSeconds + 5) / 60)
Write-Host "Dock Studio will restart $total times, in about $minutes minutes. Leave the mouse and keyboard alone. Ctrl+C stops."

$saved = $env:WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS
$results = @()
try {
    for ($round = 1; $round -le $Rounds; $round++) {
        # Back and forth, so that a PC that warms up doesn't favour the same option twice.
        $order = @($options)
        if ($round % 2 -eq 0) { [array]::Reverse($order) }
        foreach ($option in $order) {
            Write-Host "Round $round of ${Rounds}: $($option.Name)"
            $results += Measure-Option $option
        }
    }
}
finally {
    $env:WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS = $saved
    Stop-Dock
    Start-Process $App
}

''
'| Option | WebView2 processes | Working set MB | Private MB | Idle CPU % | Hover CPU % | Note |'
'| --- | --- | --- | --- | --- | --- | --- |'
foreach ($option in $options) {
    $runs = @($results | Where-Object { $_.Option -eq $option.Name })
    $good = @($runs | Where-Object { -not $_.Note })
    $note = ($runs | Where-Object { $_.Note } | ForEach-Object { $_.Note } | Select-Object -Unique) -join '; '
    '| {0} | {1} | {2} | {3} | {4} | {5} | {6} |' -f $option.Name, (Join-Runs $good WebViews '0'),
        (Join-Runs $good WorkingSet '0'), (Join-Runs $good Private '0'),
        (Join-Runs $good Idle '0.00'), (Join-Runs $good Hover '0.00'), $note
}
