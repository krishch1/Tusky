---
name: tusky-performance
description: >-
  Performance and memory-budget engineering skill for Tusky on Windows 11. Enforces the 100 MB
  steady-state idle working-set release gate (75–85 MB preferred), separate+combined main/guard
  tracking, Rust allocation analysis, WPR/WPA ETW profiling, GPU/compositor overhead, idle
  wakeups, native handle leak checks, bounded caches, lazy init, and release-build benchmarks.
  Use when profiling, optimizing, checking memory/CPU regressions, or validating v0.2 budgets.
---

# Tusky Performance

Measure first, optimize only proven hot paths, and verify with fresh release-build numbers. Load [etw-and-memory-gate.md](./references/etw-and-memory-gate.md) for measurement protocol, ETW/WPR commands, and tool gaps.

## Hard Release Gates (Non-Negotiable)
- **Steady-state idle Working Set ceiling:** **≤ 100 MB** (`tusky` main + `tusky` guard combined, measured under documented test conditions).
- **Preferred idle Working Set target:** **75–85 MB** (prior reported baseline: ~68 MB WS / ~23–26 MB Private on `--profile fast` idle; guard ~0.2 MB WS / ~2.2 MB Private).
- **Never fake memory numbers:** Never call `SetProcessWorkingSetSize` / `EmptyWorkingSet` to artificially trim the **main** Tusky process just to pass a Working Set check! Report **Working Set**, **Private Bytes**, **Committed**, and **Handle count** for main and guard separately **and** combined. (Note: `crates/shell/src/guard.rs` only calls `SetProcessWorkingSetSize(..., MAX, MAX)` on the idle detached watcher.)
- **Zero idle polling:** Between events, the UI thread sleeps in `GetMessageW`. Every scheduled `Tick` must terminate or have an explicit justified interval (e.g., stats/clock when visible).
- **Runtime constraints:** Stay WARP-first (`D3D_DRIVER_TYPE_WARP` in `crates/compose/src/gfx.rs`), zero WebView2/Electron/Chromium/Skia, no extra runtime dependencies unless benchmarked and approved.

## Engineering Rules
1. **Measure in `--release`:** Do not extrapolate binary size, startup latency, or CPU cost from debug builds. Keep `panic = "unwind"` in `[profile.release]` (`main.rs` uses `catch_unwind`).
2. **Bounded caches & lazy init:** Cap icon, thumbnail, clipboard, and wallpaper caches explicitly; evict on `Gfx::trim()` and minimize allocations in repaint/layout/input paths (`rust-memory-optimization` / `rust-performance` rules, ignoring Linux-only or extra-dep suggestions).
3. **Dirty-topic gating:** Repaint views only when `views::topics(what)` overlaps `dirty` (`crates/shell/src/views/mod.rs`). Never force `topic::ALL` on frequent events.
4. **Native leak detection:** Track `Handles`, `USER Objects`, `GDI Objects`, and Private Bytes across repeated panel open/close, screenshot flights, preset switches, and display changes. Flat after warmup = no leak.
5. **No unmeasured claims:** Never state a performance or memory target is met without attaching the exact command, build profile, config state, idle wait duration, and measured numbers.

## Official References
- WPR & WPA (Windows Performance Toolkit): https://learn.microsoft.com/en-us/windows-hardware/test/wpt/
- The Rust Performance Book: https://nnethercote.github.io/perf-book/
- Windows Process Memory Metrics (Working Set vs Private Bytes): https://learn.microsoft.com/en-us/windows/win32/memory/memory-performance-information

## Verification
- Build with `cargo build -p smooth-shell --release --locked` and record binary size (`MB`) and SHA-256.
- Run the documented idle Working Set / Private Bytes / Handles / CPU measurement from [etw-and-memory-gate.md](./references/etw-and-memory-gate.md) for **both** main and guard processes separately and summed.
- Capture a before/after table whenever optimizing; revert changes that add complexity without measurable gain.
