---
name: tusky-native-windows
description: >-
  Native Windows 11 systems skill for Tusky covering pinned windows-rs 0.62.2, Win32/WinRT,
  Windows.UI.Composition, Direct2D/Direct3D 11 (WARP-first), DWM, HWND lifecycle, COM threading,
  RAII handle ownership, mixed-DPI multi-monitor handling, Explorer restart/taskbar recovery, and
  UI Automation. Use when editing crates/platform, crates/compose graphics/device code, or
  Win32/COM/HWND/UIA code in crates/shell.
---

# Tusky Native Windows

Use for native OS boundaries in `crates/platform`, `crates/compose`, and window/shell/UIA files in `crates/shell`. Load [tusky-platform-map.md](./references/tusky-platform-map.md) when navigating unsafe files or recovery invariants.

## Pinned Platform Stack
- `windows = "=0.62.2"`, `windows-core = "=0.62.2"`, `windows-numerics = "0.3"`, `windows-collections = "0.3"` (pinned intentionally in `Cargo.toml`; never bump casually).
- Per-monitor DPI awareness v2 (`DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2`) set in `crates/shell/src/main.rs`.
- **WARP-first D3D11:** `crates/compose/src/gfx.rs` creates `D3D_DRIVER_TYPE_WARP` before `HARDWARE` to avoid ~80 MB GPU driver memory, extra driver threads, and laptop dGPU wakeups. Preserve this default unless measured data proves otherwise.

## Mandatory Invariants
1. **Scoped `unsafe` & FFI hardening:** Keep `unsafe` strictly inside `crates/platform`, `crates/compose`, and window-layer files of `crates/shell` (`win.rs`, `guard.rs`, `uia.rs`, `take.rs`, `pick.rs`, `drop.rs`, `install.rs`, `app.rs`, `overlay.rs`, `main.rs`, `render.rs`, `jobs.rs`, `input.rs`). Wrap every `unsafe` block tightly with a `// SAFETY:` rationale covering pointer validity, alignment, initialization, lifetime, and COM apartment assumptions.
2. **Error handling (`HRESULT`):** Convert Win32/COM failures to `windows::core::Result` or explicit contextual errors; never silently ignore failed calls or panic across FFI callbacks. Use checked/try conversions for integer widths and window styles.
3. **RAII & native handles:** Close/free every raw `HANDLE`, `HWND`, `HICON`, `HRGN`, `HGLOBAL`, `CoTaskMemFree` buffer, and WinEvent hook deterministically (prefer `Owned<T>`/drop guards over manual cleanup). Check `Drop` paths cannot block or panic.
4. **COM & threading:** Match apartment rules (`RO_INIT_SINGLETHREADED` + `DispatcherQueue` on the UI thread). Keep blocking Explorer calls (`SHAppBarMessage`) on the dedicated worker thread (`crates/platform/src/taskbar.rs`) so Explorer hangs never freeze the bar.
5. **Bounded execution:** Do not poll in idle loops; sleep in `GetMessageW`. Guard external IPC/timeouts and avoid unbounded queues or caches.
6. **Taskbar & Explorer recovery:** Always persist original taskbar state (`taskbar.txt`) before hiding. Ensure recovery survives `taskkill /F`, crashes, and Explorer restarts via `crates/shell/src/guard.rs` and `tusky.exe --restore`. Never touch Tusky's own `Shell_TrayWnd` host (`pid == GetCurrentProcessId()`).
7. **Mixed-DPI & multi-monitor:** Derive pixel coordinates from per-monitor `m.scale * cfg.general.size.factor()` and `DWMWA_EXTENDED_FRAME_BOUNDS` (never `GetWindowRect` for visibility/fullscreen checks). Validate `WS_CAPTION` + `WS_MAXIMIZE`/`WS_THICKFRAME` in `wins::fullscreen`.
8. **Accessibility & UIA:** Keep `crates/shell/src/uia.rs` snapshot-based so screen readers never block on UI repaint. Keep keyboard navigation, focus rings, names, and values accurate.
9. **No forbidden patterns:** No undocumented private APIs, no DLL/process injection, no unnecessary global hooks, no new runtime dependencies without justification.

## Official References
- Microsoft Win32 / WinRT / `Windows.UI.Composition` docs: https://learn.microsoft.com/en-us/windows/win32/ and https://learn.microsoft.com/en-us/windows/apps/desktop/modernize/ui/visual-layer-in-desktop-apps
- Direct2D & Direct3D 11: https://learn.microsoft.com/en-us/windows/win32/direct2d/direct2d-portal and https://learn.microsoft.com/en-us/windows/win32/direct3d11/atoc-dx-graphics-direct3d-11
- UI Automation: https://learn.microsoft.com/en-us/windows/win32/winauto/entry-uiauto-win32
- `windows-rs` 0.62.2 docs: https://docs.rs/windows/0.62.2/windows/ and https://microsoft.github.io/windows-docs-rs/
- Use `context7-cli` (`CTX7_TELEMETRY_DISABLED=1`) for targeted API checks only when docs are uncertain.

## Verification
- `RUSTFLAGS=-Dwarnings cargo clippy --workspace --all-targets --locked`
- `RUSTFLAGS=-Dwarnings cargo test --workspace --locked` (covers `wins::fullscreen_tests`, `taskbar::tests`, `input::tests`, `uia::tests`, `layout::tests`)
- Verify live with `target\fast\tusky.exe --try` (isolated `TUSKY_HOME` if needed), checking device recovery, handle stability, and `crash.txt` absence.
- Explicitly list hardware/OS cases not tested live (multi-monitor mixed-DPI transitions, Explorer restart, exclusive fullscreen, screen readers).
