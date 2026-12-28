<h1 align="center">Tusky</h1>
<p align="center">A lightweight, native Windows 11 glass bar and shell written in Rust — featuring Motion 2.0 springs, Tusky Studio, and named appearance profiles.</p>

<p align="center">
  <img src="docs/images/bar-dark.png" width="100%" alt="Tusky floating glass bar in dark theme">
</p>
<p align="center">
  <img src="docs/images/bar-light.png" width="100%" alt="Tusky floating glass bar in light theme">
</p>

Tusky is a native Windows 11 shell built on `Windows.UI.Composition`, Direct2D, Direct3D 11 (WARP-first), and Win32/WinRT — no Electron, no WebView2, no browser engine, and no background service polling on a frame loop.

> **Release `v0.2.2`.** `tusky.exe --try` runs safely beside the Windows taskbar without hiding it or intercepting shortcuts.

<p align="center">
  <img src="docs/images/settings-look-dark.png" width="49%" alt="Tusky Studio Appearance page in dark theme">
  <img src="docs/images/settings-look-light.png" width="49%" alt="Tusky Studio Appearance page in light theme">
</p>

## What’s New in v0.2.2 — Tusky Island

- **Compact idle capsule (`Tusky Default`):** Live status dot, tabular clock, and mute/charging/low-battery indicators replacing the default greeting pill (classic pill preserved as an option and unchanged on all other 9 presets).
- **Expandable music card:** Hover-expandable `318 × 72` capsule with rounded album artwork, marquee title, artist, compositor-driven `Wave` visualizer, hairline progress bar, and `Previous` / `Play` / `Pause` / `Next` controls.
- **Temporary alerts & timer:** Reacts to system volume (`1.8s`) and plug/charge changes (`3s`), shows focus timer countdown with `Pause`/`Resume` and `Stop` controls, and expands smoothly into the Home panel using existing `Glass` spring morphing.
- **Studio controls:** Toggle Tusky Island and individual activities (`Idle clock`, `Music and controls`, `Volume indicator`, `Charging indicator`, `Focus timer`, `Notifications`) under *Studio → Layout*. Full English/Polish localization and reduced-motion support.

<p align="center">
  <img src="docs/images/island-idle-dark.png" width="17%" alt="Tusky Island compact idle state">
  <img src="docs/images/island-music-dark.png" width="29%" alt="Tusky Island expanded music controls in dark theme">
  <img src="docs/images/island-music-light.png" width="29%" alt="Tusky Island expanded music controls in light theme">
  <img src="docs/images/island-charging-dark.png" width="22%" alt="Tusky Island charging indicator">
</p>

## What’s New in v0.2.0–v0.2.1

### Security & Reliability Hardening (`v0.2.1`)
- Bounded memory/buffer/dimension limits across clipboard, image decoding, registry, store, profile, tray-icon, and updater paths; TLS 1.2/1.3 floor with HTTPS→HTTP redirect downgrade blocking; Win32 `catch_unwind` FFI guards, handle leak fixes, dedicated STA icon picker thread, and path/parser hardening.

### Motion 2.0
- **Five spring presets:** `Fluid`, `Snappy`, `Elastic`, `Cinematic`, and `Minimal`, plus bounded **Stiffness**, **Damping**, and **Motion speed** tuning with one-click Reset.
- **Analytical continuity:** Interrupted animations preserve exact position and velocity without jumps or velocity spikes.
- **Dock & glass transitions:** Quintic distance-based icon magnification falloff, direct scalar lens tracking across sweeps, preset-tuned hover/press feedback and launch bounce, non-overshooting panel contraction, clamped animated corner radii, interruptible pop-in/pop-out transitions, and Dark/Light page crossfades with cached brushes and unit-strength animated shadow opacity.
- **Reduced motion:** Respects Windows’ “Animation effects” setting by snapping transitions immediately.

### Tusky Studio & Customization
- **Redesigned native settings (`920 × 660`):** Recessed sidebar grouped into **Studio** (`Appearance`, `Layout`, `Glass`, `Icons`, `Motion`, `Colors`, `Adaptive Themes`, `Profiles`), **Shell**, and **System** with DPI-adaptive row heights, keyboard navigation, UI Automation support, and English/Polish localization.
- **Live dock preview:** Real miniature bar using native rendering primitives, active icons, running indicators, zones, glass tint, edge placement, and magnification falloff.
- **Advanced controls:** Extra blur, saturation, material opacity, rim strength, shadow softness/intensity/elevation, corner rounding, vertical padding, icon spacing, magnification intensity, running-indicator toggle, and foreground/border color swatches with automatic contrast blending and per-group resets.
- **Named profiles & history:** Save, load, rename, and delete profiles, or import/export versioned `.tusky-profile` files (atomic writes, size-limited schema validation, personal pins/feeds excluded) via an out-of-process file picker (`--studio-picker`). Undo and redo cover appearance edits, presets, profile loads, and resets.

<p align="center">
  <img src="docs/images/settings-bar-dark.png" width="49%" alt="Tusky Studio Layout page in dark theme">
  <img src="docs/images/settings-glass-light.png" width="49%" alt="Tusky Studio Glass page in light theme">
</p>
<p align="center">
  <img src="docs/images/settings-profiles-dark.png" width="49%" alt="Tusky Studio Profiles page in dark theme">
  <img src="docs/images/settings-bar-light.png" width="49%" alt="Tusky Studio Layout page in light theme">
</p>

## Built-In Presets (*Studio → Profiles*)
| Preset | Edge | Style & Highlights |
| --- | --- | --- |
| **Tusky Default** | Bottom | Centered floating glass islands with wallpaper accent |
| **Liquid Glass Dock** | Bottom | Clear frosted floating dock (`tint 0.30`) with `36 px` icons and snappy bounce |
| **macOS Top Split** | Top | Slim top menu bar with centered clock and crisp calm motion |
| **Windows 11 Classic** | Bottom | Flush taskbar layout with Fluent blue (`#60cdff`) accent and steady spacing |
| **Catppuccin Mocha** | Bottom | Three dark island groups with soft mauve (`#cba6f7`) accent |
| **Tokyo Night Dev** | Top | Compact wallpaper-glass telemetry bar with CPU, RAM, disk, network, and AI |
| **Obsidian Minimal** | Bottom | Auto-hiding matte dark solid bar with warm gold (`#e5c07b`) highlights |
| **Nordic Frost** | Top | Light icy top bar (`#88c0d0`) with relaxed motion and centered clock |
| **Cyberpunk Neon** | Bottom | High-contrast dark solid dock with magenta (`#ff2a85`) accent and telemetry |
| **Rosé Pine Zen** | Bottom | Auto-hiding wide-spaced dock with calm rose-gold (`#ebbcba`) accents |

Presets update layout, edge, auto-hide, material, colors, and motion while preserving your pinned apps, hidden apps, custom icons, language, and feeds.

## Core Shell Features
- **3-zone layout & split status:** Place `apps`, the `pill`, and status modules into **Left**, **Center**, or **Right** zones; split status into independent **Clock**, **Battery**, **Internet**, **Volume**, and **Weather** modules with automatic sensor detection and overflow priority dropping.
- **Home panel:** Media player with seek bar, timer/focus mode, clipboard stash/drop shelf, to-do list, notifications, and calendar.
- **Quick settings, Start & search, clipboard history (`Win+V`), and `Alt+Tab`:** Each opt-in when you want Tusky to replace Windows shortcuts.
- **Safety guard:** Saves the prior taskbar state (`taskbar.txt`) before hiding and runs a detached `--watch` guard process to restore the Windows taskbar automatically on exit or crash.
- **Safe side-by-side defaults:** `replace_taskbar`, `win_key`, `alt_tab`, `media_keys`, `clips_key`, and `updates` default to `false` under `%LOCALAPPDATA%\Tusky\config.toml` (override with `TUSKY_HOME`).

<p align="center">
  <img src="docs/images/home-dark.png" width="58%" alt="Tusky home panel in dark theme">
  <img src="docs/images/welcome.png" width="38%" alt="Tusky welcome screen">
</p>

## Download & Installation

Download `tusky.exe` and `tusky.exe.sha256` from the **[v0.2.2 Release](https://github.com/krishch1/Tusky/releases/tag/v0.2.2)** (or [latest release](https://github.com/krishch1/Tusky/releases/latest)) for **Windows 11 x64**.

```powershell
# Optional integrity check
Get-Content tusky.exe.sha256
certutil -hashfile tusky.exe SHA256

tusky.exe --try        # safe preview beside the Windows taskbar
tusky.exe              # start Tusky (or open settings if already running)
tusky.exe --quit       # stop the running instance
tusky.exe --restore    # restore the Windows taskbar if hidden
tusky.exe --install    # copy to %LOCALAPPDATA%\Programs\Tusky + Start Menu shortcut
tusky.exe --uninstall  # remove the installed copy
tusky.exe --version    # print version (stdout)
```

> The executable is unsigned, so Windows SmartScreen may show a warning on first launch.

## Verified Benchmarks (`v0.2.2`, Windows 11 Build 26300, 16 CPUs)

Measured with `target\release\tusky.exe --try` (isolated `TUSKY_HOME`, 30 s settle, 10 s CPU window) unless noted:

| Metric | Observed |
| --- | --- |
| Release executable (`tusky.exe`) | **3,808,768 B** (**3.63 MiB**) |
| `default` idle (`--try`, Tusky Island enabled) | **70.31 MiB** WS · **27.55 MiB** Private · **0.000%** of 1 core (`0.0000s` / 10 s) |
| `split-telemetry` idle (`--try`) | **69.42 MiB** WS · **27.14 MiB** Private · **0.000%** of 1 core (`0.0000s` / 10 s) |
| Installed live (`main` + `--watch` guard) | **73.50 MiB** WS (`73.32` + `0.18`) · **28.13 MiB** Private · `crash.txt=False` |
| 120 Hz DWM `FrameId` p95 during 8 s pointer sweep (`v0.2.0`) | **8.74 ms** (0 intervals > 12.5 ms) |

*Note: one initial post-build `default` cold launch transiently reached `100.04 MiB` WS (`52.57 MiB` Private) before settling to `79.97–80.80 MiB` on subsequent runs; Studio open/close stress tests peaked at `104.75–107.00 MiB` while open and returned to `90.25 MiB` closed (`41` GDI objects flat).*

## Architecture & Building from Source

Requires Windows 11 x64, [Rust](https://rustup.rs) 1.90+, and Visual Studio C++ Build Tools.

| Path | Purpose |
| --- | --- |
| [`crates/core`](crates/core) | OS-free config, `BarMetrics`, presets, profiles, i18n (`pl.txt`), release parsing |
| [`crates/motion`](crates/motion) | Analytical damped springs, 5 presets, interruption continuity |
| [`crates/shapes`](crates/shapes) | Colors, wallpaper accents, palettes, rectangles |
| [`crates/compose`](crates/compose) | WARP-first D3D11/D2D `Gfx`, glass, shadows, text, compositor animations |
| [`crates/platform`](crates/platform) | Win32/WinRT integration (windows, DWM fullscreen, audio, tray, taskbar worker) |
| [`crates/shell`](crates/shell) | `tusky.exe`, detached guard, out-of-process picker, UI/UIA, views, `--render` |
| [`scripts/bench-tusky.ps1`](scripts/bench-tusky.ps1) | Isolated idle RAM/CPU benchmark harness |
| [`docs/DESIGN.md`](docs/DESIGN.md) | Core architecture and design rules |
| [`.github/workflows`](.github/workflows) | CI checks (`ci.yml`) and tag-triggered GitHub Releases (`release.yml`) |

```powershell
git clone https://github.com/krishch1/Tusky.git
cd Tusky

cargo fmt --all --check
cargo clippy --workspace --all-targets --locked
cargo test --workspace --locked          # 160 passing tests
cargo build -p smooth-shell --release --locked
```

See [CONTRIBUTING.md](CONTRIBUTING.md) for screenshot rendering and release conventions.

## Privacy & Updates
- No telemetry and no account required.
- Automatic update checks default to **off** (`updates = false`). When enabled, Tusky checks [`krishch1/Tusky`](https://github.com/krishch1/Tusky/releases) for `tusky.exe`, verifies GitHub’s SHA-256 digest, and retains the previous binary for rollback if the new build fails to start.
- Optional integrations (Open-Meteo weather, GitHub contributions, `.ics` calendars, custom AI-limit endpoints) only connect when configured and enabled.

## Known Limitations
- **Adaptive Themes:** Only existing Windows light/dark theme sync and album-cover tinting are implemented; per-monitor and scheduled dynamic palettes are **not** included in `v0.2.x`.
- Virtual desktops and `Win+Tab` stay with Windows.
- Night light and casting tiles open Windows’ built-in settings pages.
- Global hotkeys cannot intercept elevated (administrator) windows.
- `tusky.exe` uses `windows_subsystem = "windows"`; `--version` writes cleanly to redirected stdout/pipes but may appear blank in inline PowerShell subexpressions.
- Not yet tested live across multi-monitor mixed-DPI transitions, exclusive fullscreen games, touchscreens, screen readers, or ARM64.
- Desktop DWM pacing numbers reflect whole-desktop `FrameId` intervals, not hardware input-to-photon latency.

## Upstream Attribution & License

Tusky is based on **[Smooth](https://github.com/fursonek/smooth)** (`0.4.1`) by **fursonek** and Smooth contributors.

Tusky is free software licensed under the **[GNU General Public License v3.0 only (GPL-3.0-only)](LICENSE)** (`crates/motion`, `crates/shapes`, and `crates/compose` are dual-licensed MIT or Apache-2.0). Weather data (when enabled) by [Open-Meteo](https://open-meteo.com) (CC BY 4.0). Tusky is an independent project and is not affiliated with or endorsed by Microsoft.
