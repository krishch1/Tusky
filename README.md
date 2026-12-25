<h1 align="center">Tusky</h1>
<p align="center">A lightweight, customizable Windows 11 glass bar and shell written in Rust — built to stay well under 250 MB of RAM.</p>

<p align="center">
  <img src="docs/images/settings-bar-dark.png" width="49%" alt="Tusky Settings → Bar in dark theme showing presets and layout controls">
  <img src="docs/images/settings-bar-light.png" width="49%" alt="Tusky Settings → Bar in light theme showing presets and layout controls">
</p>

<p align="center">
  <img src="docs/images/bar-dark.png" width="100%" alt="Tusky floating glass bar rendered in dark theme">
</p>

Tusky is a standalone Windows 11 shell written in Rust. It renders directly with the Windows compositor (no Electron, no browser engine, no background service) and combines **three-zone bar placement**, **split status modules**, **ten built-in presets**, and **live size/spacing controls** with safe side-by-side defaults so you can run it alongside the Windows taskbar.

> **Early release (`0.1.1`).** `tusky.exe --try` starts beside the Windows taskbar without hiding it or grabbing shortcuts.

## What Tusky Offers

### 10 Built-In Presets (*Settings → Bar → Presets*)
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

Presets configure edge, auto-hide mode, icon size, island gap, screen margin, magnification, zones, theme, glass backdrop, tint, accent, motion style/speed, and album coloring — while preserving your personal data, pinned apps, hidden apps, custom icons, language, and feed settings.

### 3-Zone Bar Layout & Split Status
- Place `apps`, the `pill`, and status modules into **Left**, **Center**, or **Right** zones under *Settings → Bar → Layout and status*.
- Toggle **split status** to break the combined status area into five independent modules: **Clock**, **Battery**, **Connection**, **Volume**, and **Weather**.
- Missing hardware sensors (e.g., Battery on a desktop) stay hidden automatically, and narrower screens drop lower-priority modules gracefully.

### Size & Spacing Controls (*Settings → Bar → Size and spacing*)
- **App icon size**
- **Spacing between islands**
- **Distance between the bar and the screen edge**

Changes apply live as you adjust them, persist in `config.toml`, stay synced across rendering, hit-testing, auto-hide, and reserved taskbar space, and include a one-click **Reset**.

### Safe Side-by-Side Isolation
- Separate binary (`tusky.exe`), data directory (`%LOCALAPPDATA%\Tusky`), mutex (`Local\TuskyShell-*`), window classes, env vars (`TUSKY_HOME`, `TUSKY_TEST`, `TUSKY_SCREEN`), and install/uninstall entries.
- `replace_taskbar`, `win_key`, `alt_tab`, `media_keys`, `clips_key`, and `updates` all default to `false` out of the box. Enable only what you want in Settings.

## Core Shell Features

- **Floating glass bar & dynamic pill:** wallpaper-adaptive colors, dark/light themes, English and Polish localization, drag-to-reorder islands and apps, live window previews, and optional auto-hide.
- **Home panel:** media player with seek bar, timer/focus mode, stash/drop shelf, to-do list, notifications, and calendar.
- **Quick settings, Start & search, clipboard history (`Win+V`), and Alt+Tab** — each opt-in when you want Tusky to replace Windows shortcuts.
- **Safety guard:** when replacing the taskbar, Tusky saves the previous taskbar state first and uses a tiny guard process to restore it automatically if Tusky exits or crashes.

<p align="center">
  <img src="docs/images/home-dark.png" width="58%" alt="Tusky home panel rendered in dark theme">
  <img src="docs/images/welcome.png" width="38%" alt="Tusky welcome screen">
</p>

## Download & Usage

Download `tusky.exe` (and optional `tusky.exe.sha256`) from [Releases](https://github.com/krishch1/Tusky/releases/latest). It is a single portable executable for **Windows 11 x64**.

```powershell
tusky.exe --try        # safe preview beside the Windows taskbar
tusky.exe              # start Tusky (or open settings if already running)
tusky.exe --quit       # stop the running instance
tusky.exe --restore    # restore the Windows taskbar if it was hidden
tusky.exe --install    # copy to Programs and create a Start Menu shortcut
tusky.exe --uninstall  # remove the installed copy
tusky.exe --version    # print version (stdout)
```

Settings and data live in `%LOCALAPPDATA%\Tusky\config.toml` (override with `TUSKY_HOME`).

> The executable is unsigned, so Windows SmartScreen may show a warning on first launch.

## Memory Footprint (Target: ≤ 250 MB)

Measured on Windows 11 with `--profile fast` running `tusky.exe --try`:

| Metric | Observed |
| --- | --- |
| Private memory (idle `--try`) | **24.6 MB** |
| Working set (idle `--try`) | **68.0 MB** |
| Local `--profile fast` binary | **4.87 MB** |
| Release binary (`--release`) | **3.37 MB** |

The interface sleeps between window messages instead of polling on a frame loop.

## Building from Source

Requires Windows 11 x64, [Rust](https://rustup.rs) 1.90+, and Visual Studio C++ Build Tools.

```powershell
git clone https://github.com/krishch1/Tusky.git
cd Tusky

cargo build -p smooth-shell --profile fast   # quick dev build -> target\fast\tusky.exe
cargo build -p smooth-shell --release        # optimized build -> target\release\tusky.exe
```

Run checks before committing:

```powershell
cargo fmt --all --check
cargo clippy --workspace --all-targets --locked
cargo test --workspace --locked
```

See [CONTRIBUTING.md](CONTRIBUTING.md) for screenshot rendering and release instructions.

## Privacy & Updates

- No telemetry and no account required.
- Automatic update checks are **off by default** (`updates = false`). If enabled in Settings, Tusky checks [`krishch1/Tusky`](https://github.com/krishch1/Tusky/releases) for `tusky.exe`, verifies GitHub's SHA-256 digest, and keeps the previous binary for rollback if the new build fails to start.
- Optional integrations (weather via Open-Meteo, GitHub contributions, `.ics` calendars, custom AI-limit endpoints) only talk to the network when you configure and enable them.

## Repository Layout

| Path | Purpose |
| --- | --- |
| [`crates/core`](crates/core) | OS-free config, layout math, presets, localization, release parsing, unit tests |
| [`crates/motion`](crates/motion) | Interruptible spring physics |
| [`crates/shapes`](crates/shapes) | Colors, wallpaper palettes, geometry helpers |
| [`crates/compose`](crates/compose) | Windows compositor rendering (glass, shadows, text, animations) |
| [`crates/platform`](crates/platform) | Win32/WinRT integration (windows, audio, media, tray, taskbar) |
| [`crates/shell`](crates/shell) | `tusky.exe` binary, views, input handling, installer, updater |
| [`docs/DESIGN.md`](docs/DESIGN.md) | Core architecture and design rules |
| [`.github/workflows`](.github/workflows) | CI checks (`ci.yml`) and tag-triggered GitHub Releases (`release.yml`) |

## Known Limits

- Virtual desktops and `Win+Tab` stay with Windows.
- Night light and casting tiles open Windows' built-in pages.
- Global hotkeys cannot intercept elevated (administrator) windows.
- `tusky.exe` builds with `windows_subsystem = "windows"`, so `--version` outputs to redirected stdout/pipes cleanly (e.g., bash/CI) but may not display inline in some PowerShell subexpressions.
- Not yet tested live across multi-monitor mixed-DPI transitions, exclusive fullscreen games, touchscreens, or ARM64.

## License & Credits

Tusky is licensed under the **[GNU GPL, version 3](LICENSE)** (`motion`, `shapes`, and `compose` are dual-licensed MIT or Apache-2.0). Weather data (when enabled) by [Open-Meteo](https://open-meteo.com) (CC BY 4.0). Tusky is an independent project and is not affiliated with or endorsed by Microsoft.
