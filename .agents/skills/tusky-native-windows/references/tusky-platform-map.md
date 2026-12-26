# Tusky Platform & Unsafe Surface Map

Observed in the current six-crate workspace (highest `unsafe` density listed first). Inspect only the specific file relevant to your change.

## High-Density Native Files
| File | `unsafe` blocks | Responsibility |
| --- | --- | --- |
| `crates/platform/src/wins.rs` | 35 | Window enumeration, `DWMWA_EXTENDED_FRAME_BOUNDS`, `fullscreen()`, `reaches()`, WinEvent hooks |
| `crates/platform/src/util.rs` | 32 | Monitors, DPI, cursor, `data_dir()` (`TUSKY_HOME`), `CoTaskMemFree` helper `take()`, SHA-256 |
| `crates/compose/src/painter.rs` | 31 | Direct2D/DirectWrite drawing context, text, paths, images, rings |
| `crates/shell/src/win.rs` | 20 | `TuskyShell`/`TuskyShellHost` HWND lifecycle, `WS_EX_TOPMOST`/`WS_EX_NOACTIVATE`, `SetWindowRgn`, IME caret |
| `crates/platform/src/clipboard.rs` | 16 | Clipboard listener, formats, image extraction, privacy exclusion |
| `crates/platform/src/apps.rs` | 12 | Installed apps / shortcuts / AUMID resolution |
| `crates/platform/src/taskbar.rs` | 11 | Explorer taskbar save/hide/restore, off-thread `SHAppBarMessage` worker |
| `crates/platform/src/power.rs` | 11 | Battery & power mode queries |
| `crates/shell/src/uia.rs` | 10 | Snapshot-backed UI Automation provider tree |
| `crates/shell/src/drop.rs` | 10 | OLE drag-and-drop target |
| `crates/compose/src/thumbs.rs` | 10 | DWM live window thumbnail registrations |
| `crates/shell/src/take.rs` | 9 | Drag-out source for stash/screenshots |
| `crates/shell/src/pick.rs` | 8 | Color picker |
| `crates/platform/src/tray.rs` | 8 | Notification-area icon host (`Shell_TrayWnd` isolation!) |
| `crates/platform/src/net.rs` | 8 | Wi-Fi/Ethernet status & scan |
| `crates/platform/src/keys.rs` | 8 | Optional low-level keyboard hook (off by default in Tusky) |
| `crates/platform/src/image.rs` | 7 | WIC decode/resize/PNG save/blur |
| `crates/platform/src/audio.rs` | 7 | Core Audio endpoints, volume, spectrum |
| `crates/compose/src/gfx.rs` | 7 | `Compositor`, `ID2D1Factory1`, WARP-first `ID3D11Device`, `CompositionGraphicsDevice`, `recover()`, `trim()` |
| `crates/shell/src/guard.rs` | 4 | Detached `--guard` / `--watch` process, `Local\TuskyShell-*` mutex, taskbar restore |

## Key Safety Checklists
- **Taskbar recovery:** `crates/platform/src/taskbar.rs` writes `taskbar.txt` before hiding; `guard.rs` restores if parent dies or exits. Never add code that hides `Shell_TrayWnd` without preserving `taskbar.txt` semantics.
- **Window class/mutex isolation:** Keep `TuskyShell`, `TuskyShellHost`, `TuskyShellCall`, and `Local\TuskyShell-{hash}` unchanged so instances with separate `TUSKY_HOME` directories never collide.
- **Device removal:** Any new D2D/D3D/Composition resource cached across frames must respect `Gfx::generation()` and release cleanly during `Gfx::recover()` and `Gfx::trim()`.
