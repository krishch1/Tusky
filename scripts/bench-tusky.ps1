param(
    [string]$ExePath = '',
    [int]$SettleSeconds = 30,
    [int]$CpuSampleSeconds = 10,
    [ValidateSet('default', 'split-telemetry')]
    [string]$Scenario = 'default',
    [switch]$KeepHome
)

$ErrorActionPreference = 'Stop'
if ([string]::IsNullOrWhiteSpace($ExePath)) {
    $ExePath = Join-Path (Split-Path -Parent $PSScriptRoot) 'target\release\tusky.exe'
}
$resolvedExe = (Resolve-Path -LiteralPath $ExePath).Path
$exeInfo = Get-Item -LiteralPath $resolvedExe
$sha256 = (Get-FileHash -LiteralPath $resolvedExe -Algorithm SHA256).Hash.ToLower()

Add-Type -TypeDefinition @"
using System;
using System.Runtime.InteropServices;
public static class TuskyBenchGui {
    [DllImport("user32.dll")]
    public static extern uint GetGuiResources(IntPtr hProcess, uint uiFlags);
}
"@ -ErrorAction SilentlyContinue

$tempRoot = Join-Path ([System.IO.Path]::GetTempPath()) ("tusky-bench-" + [System.Guid]::NewGuid().ToString('N').Substring(0, 8))
$homeDir = Join-Path $tempRoot 'home'
New-Item -ItemType Directory -Force -Path $homeDir | Out-Null

$verFile = Join-Path $tempRoot 'version.txt'
Start-Process -FilePath $resolvedExe -ArgumentList '--version' -RedirectStandardOutput $verFile -Wait -NoNewWindow
$version = (Get-Content -LiteralPath $verFile -Raw).Trim()

$cfg = if ($Scenario -eq 'split-telemetry') {
@"
[general]
welcomed = true
replace_taskbar = false
win_key = false
alt_tab = false
media_keys = false
clips_key = false
updates = false
[bar]
edge = "top"
split_status = true
order = ["apps", "ai", "pill", "cpu", "memory", "disk", "network", "connection", "volume", "battery", "clock"]
[bar.zones]
apps = "left"
ai = "left"
cpu = "right"
memory = "right"
disk = "right"
network = "right"
connection = "right"
volume = "right"
battery = "right"
clock = "right"
"@
} else {
@"
[general]
welcomed = true
replace_taskbar = false
win_key = false
alt_tab = false
media_keys = false
clips_key = false
updates = false
"@
}
Set-Content -LiteralPath (Join-Path $homeDir 'config.toml') -Value $cfg -Encoding UTF8

$prevHome = $env:TUSKY_HOME
$proc = $null
try {
    $env:TUSKY_HOME = $homeDir
    $sw = [System.Diagnostics.Stopwatch]::StartNew()
    $proc = Start-Process -FilePath $resolvedExe -ArgumentList '--try' -PassThru
    Start-Sleep -Milliseconds 1500
    $sw.Stop()
    if ($proc.HasExited) {
        throw "Tusky exited early with code $($proc.ExitCode)"
    }

    Write-Output "=== TUSKY BENCHMARK ==="
    Write-Output "Version: $version"
    Write-Output "Binary: $resolvedExe"
    Write-Output ("Size: {0} bytes ({1:N2} MB)" -f $exeInfo.Length, ($exeInfo.Length / 1MB))
    Write-Output "SHA256: $sha256"
    Write-Output "Scenario: $Scenario (--try, isolated TUSKY_HOME)"
    Write-Output "Settle: ${SettleSeconds}s | CPU window: ${CpuSampleSeconds}s | Logical CPUs: $([Environment]::ProcessorCount)"

    Start-Sleep -Seconds $SettleSeconds

    $match = @(Get-Process -Name 'tusky' -ErrorAction SilentlyContinue | Where-Object { $_.Path -eq $resolvedExe })
    if ($match.Count -eq 0) {
        throw "No running benchmark process found at $resolvedExe"
    }

    $cpuStart = @{}
    foreach ($p in $match) { $cpuStart[$p.Id] = $p.TotalProcessorTime.TotalSeconds }
    Start-Sleep -Seconds $CpuSampleSeconds
    $match = @(Get-Process -Name 'tusky' -ErrorAction SilentlyContinue | Where-Object { $_.Path -eq $resolvedExe })

    $totalWs = 0.0
    $totalPriv = 0.0
    $totalCpuDelta = 0.0
    $rows = @()
    foreach ($p in $match) {
        $p.Refresh()
        $ws = [math]::Round($p.WorkingSet64 / 1MB, 2)
        $priv = [math]::Round($p.PrivateMemorySize64 / 1MB, 2)
        $gdi = [TuskyBenchGui]::GetGuiResources($p.Handle, 0)
        $user = [TuskyBenchGui]::GetGuiResources($p.Handle, 1)
        $delta = $p.TotalProcessorTime.TotalSeconds - $(if ($cpuStart.ContainsKey($p.Id)) { $cpuStart[$p.Id] } else { 0.0 })
        $totalWs += $ws
        $totalPriv += $priv
        $totalCpuDelta += $delta
        $role = if ($p.WorkingSet64 -lt 10MB) { 'guard/helper' } else { 'main' }
        $rows += [pscustomobject]@{
            Id = $p.Id
            Role = $role
            WS_MB = $ws
            Private_MB = $priv
            Handles = $p.HandleCount
            GDI = $gdi
            USER = $user
            CPU_Delta_s = [math]::Round($delta, 4)
        }
    }
    $rows | Format-Table -AutoSize

    $oneCorePct = if ($CpuSampleSeconds -gt 0) { ($totalCpuDelta / $CpuSampleSeconds) * 100.0 } else { 0.0 }
    $allCorePct = $oneCorePct / [Environment]::ProcessorCount
    $crash = Test-Path -LiteralPath (Join-Path $homeDir 'crash.txt')
    $gate = if ($totalWs -le 85.0) { 'PASS (within/below preferred 75-85 MB)' } elseif ($totalWs -le 100.0) { 'PASS (under 100 MB ceiling)' } else { 'FAIL (> 100 MB ceiling)' }

    Write-Output ("Combined WS: {0:N2} MB | Combined Private: {1:N2} MB" -f $totalWs, $totalPriv)
    Write-Output ("Idle CPU: {0:N3}% of 1 core | {1:N3}% total CPU ({2:N4}s over {3}s)" -f $oneCorePct, $allCorePct, $totalCpuDelta, $CpuSampleSeconds)
    Write-Output "Crash file: $crash"
    Write-Output "Gate: $gate"
    if ($totalWs -gt 100.0 -or $crash) { exit 1 }
}
finally {
    if ($proc -and -not $proc.HasExited) {
        Start-Process -FilePath $resolvedExe -ArgumentList '--quit' -Wait -NoNewWindow
        [void]$proc.WaitForExit(5000)
    }
    $env:TUSKY_HOME = $prevHome
    if (-not $KeepHome -and (Test-Path -LiteralPath $tempRoot)) {
        Remove-Item -LiteralPath $tempRoot -Recurse -Force -ErrorAction SilentlyContinue
    }
}
