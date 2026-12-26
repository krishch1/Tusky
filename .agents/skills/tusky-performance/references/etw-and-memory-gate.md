# Tusky ETW Profiling & 100 MB Memory Gate

## Documented Test Conditions (Always Record With Results)
- Build profile (`--release` for release gate; `--profile fast` only for quick dev checks)
- Windows build (`winver`), monitor count, resolution, and DPI scaling
- Config summary (`hide`, `glass`, `split_status`, enabled islands, `replace_taskbar`, `TUSKY_HOME` isolated or live)
- Settled idle wait (launch → open/close Start & Settings once for warmup → close panels → wait ≥ 30 s untouched)
- Note whether media is playing or telemetry islands (`cpu`/`memory`/`disk`/`network`) are active

## Separate + Combined Process Measurement (PowerShell)
```powershell
Get-Process -Name tusky -ErrorAction SilentlyContinue |
  Select-Object Id,
    @{N='Role';E={if ($_.WorkingSet64 -lt 10MB) {'guard/helper'} else {'main'}}},
    @{N='WS_MB';E={[math]::Round($_.WorkingSet64/1MB,2)}},
    @{N='Private_MB';E={[math]::Round($_.PrivateMemorySize64/1MB,2)}},
    HandleCount,
    @{N='CPU_s';E={[math]::Round($_.CPU,3)}} |
  Format-Table -AutoSize
```
Sum `WS_MB` and `Private_MB` across **all** `tusky` PIDs. Release gate passes only when combined steady-state idle `WS_MB <= 100.0` (preferred `75–85 MB`).

## Leak Check (USER / GDI / Handles)
Sample `HandleCount`, `PrivateMemorySize64`, and Win32 `GetGuiResources(hProc, GR_GDIOBJECTS / GR_USEROBJECTS)` before and after 20× open/close cycles of Home, Start, Settings, Quick Settings, and preset switching. Growing monotonically after cycle 5 indicates a leak.

## WPR / ETW Capture (Available Locally: `C:\Windows\System32\wpr.exe`)
`wpr.exe` is installed; `wpa.exe` (GUI analyzer) and `procexp64.exe` are currently **not** installed locally. Capture an ETL trace only when diagnosing real CPU wakeups, stalls, or memory growth (requires elevated terminal):
```powershell
wpr -start GeneralProfile -start CPU -start ReferenceSet -filemode
# reproduce workload / idle for 30s
wpr -stop C:\path\to\scratch\tusky-trace.etl
```
Inspect with WPA (`winget install Microsoft.WindowsPerformanceToolkit`) if deep flamegraph/wait-analysis is needed, or remove the trace afterwards. Do not install tools automatically without user approval.

## Tooling Notes
- Prefer `windows-rs` / Win32 / WPR on Windows over Linux-only tools (`perf`, `heaptrack`, `valgrind`) mentioned in third-party skills.
- Optional Rust tools (`cargo-bloat`, `dhat`, `criterion`) must **not** be added as runtime dependencies in `Cargo.toml`.
