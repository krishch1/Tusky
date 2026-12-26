# Changes

The section matching each tag becomes the GitHub release notes and what Tusky shows before updating, written in plain language.

## 0.2.0

Major update adding **Motion 2.0**, the redesigned **Tusky Studio**, advanced glass and layout customization, named appearance profiles with undo/redo, and tighter memory and responsiveness across the dock.

### New

- **Motion 2.0:** Five spring presets (`Fluid`, `Snappy`, `Elastic`, `Cinematic`, `Minimal`) with bounded stiffness, damping, and speed tuning, analytical interruption continuity, reduced-motion instant snapping, and Polish localization.
- **Dock & panel motion:** Quintic distance-based magnification falloff, direct scalar lens tracking while sweeping across icons, preset-tuned hover/press feedback and launch bounce, non-overshooting panel contraction, clamped animated corner radii, interruptible pop-in/pop-out transitions, and smooth Dark/Light page crossfades.
- **Tusky Studio:** Redesigned `920 × 660` native settings interface grouped into Studio (`Appearance`, `Layout`, `Glass`, `Icons`, `Motion`, `Colors`, `Adaptive Themes`, `Profiles`), Shell, and System sections with a live dock preview using native bar rendering, refined hairline controls, and DPI-adaptive sidebar sizing.
- **Advanced customization:** Extra blur, saturation, material opacity, rim strength, shadow softness/intensity/elevation, corner rounding, vertical padding, icon spacing, magnification intensity, running-indicator toggle, and foreground/border color swatches with automatic contrast blending and per-group resets.
- **Profiles & history:** Save, load, rename, and delete named profiles plus versioned `.tusky-profile` import/export (atomic writes, size-limited validation, personal pins and feeds excluded). Undo and redo cover appearance changes, presets, profile loads, and resets.

### Better

- Out-of-process file picker (`--studio-picker`) releases Windows shell dialog and GDI caches immediately after import/export.
- Shared compositor backdrop brushes, reused wallpaper and unit-strength shadow textures (animating opacity instead of rebuilding bitmaps), coalesced 42 ms drag paints, and lazy scroll-strip cleanup keep steady-state idle RAM well under 85 MiB.
- Retains WARP-first Direct3D 11 rendering (with hardware fallback) after Windows measurements showed lower idle memory and handle count with matching 120 Hz DWM frame pacing.

### Credits

- Based on [Smooth](https://github.com/fursonek/smooth) (`0.4.1`), licensed under GPL-3.0-only.

## 0.1.1

### Fixed

- Auto-hide bar can now be revealed reliably when normal titled, resizable apps (such as Electron/Chromium windows like Antigravity) fill the screen. Fullscreen detection now uses visible DWM frame bounds and no longer misclassifies `WS_CAPTION | WS_THICKFRAME` windows as fullscreen games or videos.

### Better

- Expanded built-in bar presets from 7 to 10 (Tusky Default, Liquid Glass Dock, macOS Top Split, Windows 11 Classic, Catppuccin Mocha, Tokyo Night Dev, Obsidian Minimal, Nordic Frost, Cyberpunk Neon, Rosé Pine Zen).
- Presets now also configure motion style, speed, dock magnification, and album-cover tinting across Live, Wallpaper, and Solid glass styles.
- Updated `README.md` wording and refreshed Settings → Bar screenshots.

## 0.1.0

First standalone release of **Tusky**, a lightweight Windows 11 shell forked from Smooth `0.4.1` with customizable bar zones, split status modules, built-in presets, and safe side-by-side defaults.

### New

- Seven built-in presets under *Settings → Bar → Presets*: Tusky Default, DockLike Glass, Windows Classic, Top Split, Adaptive Islands, Developer Telemetry, and Calm Minimal.
- Three-zone bar layout (`Left`, `Center`, `Right`) so you can place apps, the pill, and status items on whichever side you prefer.
- Split status mode with five independent modules: Clock, Battery, Connection, Volume, and Weather. Missing sensors stay hidden and low-width bars drop modules by priority tier.
- Size and spacing controls under *Settings → Bar* for app icon size, spacing between islands, and distance from the screen edge, with live apply and Reset.
- Complete OS isolation from Smooth: separate executable (`tusky.exe`), data folder (`%LOCALAPPDATA%\Tusky`), mutex, window classes, env vars (`TUSKY_HOME`, `TUSKY_TEST`, `TUSKY_SCREEN`), and install/uninstall entries.

### Safety & Defaults

- `replace_taskbar`, `win_key`, `alt_tab`, `media_keys`, `clips_key`, and `updates` default to `false`, so Tusky can run beside the Windows taskbar or Smooth without taking over keys or hiding anything.
- Release checks target `krishch1/Tusky` when updates are enabled, with SHA-256 verification and automatic rollback if a new build fails to start.

### Credits

- Based on [Smooth](https://github.com/fursonek/smooth) (`0.4.1`), licensed under GPL-3.0.
