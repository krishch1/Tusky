# Tusky v0.2 Development Tracker

Baseline date: `2026-12-26` | Base commit: `2944f7f` (`Tusky 0.1.1` + uncommitted `glass.rs`, `overlay.rs`, `surface.rs` fixes) | OS: Windows 11 `26H2` (`26300.10251`, 16 logical CPUs).

## Architecture Snapshot
Six-crate native Rust workspace (`25,831` lines across `91` `.rs` files; `windows = "=0.62.2"`, `edition = "2021"`, `rust-version = "1.90"`, `panic = "unwind"`):

| Crate | Files / Lines | Existing Capabilities |
| --- | --- | --- |
| `crates/core` | 22 / 4,503 | OS-free config, `BarMetrics`, `zoned_row`/`grow_zoned`, 10 `presets`, i18n (`pl.txt`), release parser |
| `crates/motion` | 1 / 271 | Analytical `Spring { omega, zeta }` (under/critical/overdamped), `Animated`, `Motion { style, speed, reduced }` |
| `crates/shapes` | 3 / 304 | `Color`, `rgb()`, `luminance()`, `contrast()`, `hsl`/`from_hsl`, `accent()`, `vivid()`, `Palette` |
| `crates/compose` | 8 / 1,931 | WARP-first D3D11/D2D `Gfx`, `Glass`/`GlassStyle` (`bar` + `new`), `Effect` (blur/saturation), `Carrier`, `Lens`, `Wave`, `Marquee`, `Thumbs` |
| `crates/platform` | 22 / 4,732 | Win32/WinRT windows, `DWMWA_EXTENDED_FRAME_BOUNDS` fullscreen check, `IDesktopWallpaper`, taskbar worker, audio, tray, clipboard |
| `crates/shell` | 35 / 14,090 | `tusky.exe`, detached `guard`, `Overlay`/`Surface`, `ui`/`uia`, native `views/*` (incl. `settings.rs`), headless `--render` |

## Release Baseline (`target\release\tusky.exe`)
- **Executable:** `3,536,896` bytes (`3.37 MB`) | SHA-256: `7df26d6a0221220f1ddb0b05ae3aecaecbc1df729ffb2087afae6571dd42709c`
- **Hard gate:** Combined steady-state idle **WS ≤ 100 MB** (**75–85 MB** preferred). Never trim main process WS.

| Scenario | WS (MB) | Private (MB) | Handles | GDI | USER | Idle CPU (1 core / total) |
| --- | --- | --- | --- | --- | --- | --- |
| `default` (`--release --try`, 30 s settle, 10 s CPU) | **73.94** | **29.93** | 700 | 41 | 28 | 1.094% / 0.068% |
| `split-telemetry` (`--release --try`, 30 s settle, 10 s CPU) | **72.97** | **32.01** | 660 | 41 | 25 | 2.031% / 0.127% |
| Live user `target\fast\tusky.exe` (non-trial: main + guard) | **83.99** (`81.96` + `2.03`) | **44.25** (`42.18` + `2.07`) | — | — | — | — |

Re-run anytime: `scripts\bench-tusky.ps1 -Scenario default` or `-Scenario split-telemetry` (uses isolated `TUSKY_HOME` + `--try`; add `--watch` guard cost `~2.0 MB` WS when estimating non-trial runs).

## v0.2 Tracks

### 1. Tusky Motion 2.0 — `Foundation + Dock + Glass/Panel complete (2026-12-26)`
- **Primary skills:** `tusky-motion-engine`, `tusky-native-windows`, `rust-engineering`
- **Foundation implemented:**
  - `crates/motion/src/lib.rs`: added `Preset::{Fluid, Snappy, Elastic, Cinematic, Minimal}`, bounded custom multipliers (`STIFFNESS_RANGE = 0.5..=2.0`, `DAMPING_RANGE = 0.4..=1.8`, `SPEED_RANGE = 0.5..=2.0`, `OMEGA_RANGE = 2.0..=80.0`, `ZETA_RANGE = 0.15..=3.0`), `0.05`-step quantization (`clamp_factor`), `to_slider`/`from_slider`, non-finite/extreme-`t`/critical-band guards in `Spring`, position+velocity residual settling in `Animated` (`SETTLE_POS = 0.0005`, `SETTLE_VEL = 0.005`), preserved `Style::{Springy, Calm}` & `Speed::{Relaxed, Normal, Snappy}`, enforced `retreat()`/`sink()` zero overshoot, `Calm`/`Minimal` zero hop/flight, and `Motion::reduced` instant snap.
  - `crates/core/Cargo.toml`: internal workspace edge `smooth-motion.workspace = true` (zero external crates).
  - `crates/core/src/config.rs`: added `MotionPreset` + `Look.{motion_preset, motion_stiffness, motion_damping, motion_speed}` with `#[serde(default)]` backwards compatibility and `repair()` clamping.
  - `crates/shell/src/{state,input,app}.rs`, `crates/shell/src/views/settings.rs`, `crates/core/src/pl.txt`: wired `MotionPreset` picker, `Stiffness`/`Damping`/`Motion speed` sliders, `Reset` button, and Polish translations (`Elastic = Elastyczny` verified untruncated in `look-pl-fixed.png`).
- **Dock animations implemented:**
  - `crates/motion/src/lib.rs`: tuned `Preset::Snappy` from `(1.35, 1.12, 0.72, true)` to `(1.45, 1.0, 0.72, true)` (fixes overdamped `sink()` settling slower than `Fluid`: now `0.112s` vs `0.163s` vs `Cinematic` `0.311s`); added `hop_gain()`, `press_scale()` (`1.0` reduced, `0.90` Minimal, `0.88` Calm, `0.86` Cinematic, `0.82` Fluid/Snappy, `0.78` Elastic), and `hide_settle()` (`sink().settle(0.02).clamp(0.05, 0.9)`, `ZERO` when reduced). Added `dock_helpers_match_presets_and_reduced_motion`.
  - `crates/compose/src/parts.rs`: upgraded `Lens` with `active: Cell<bool>`, C² quintic smootherstep falloff (`n³(n(6n-15)+10)`), spring-driven `follow(x, spring)` (snaps on initial entry when inactive, spring-tracks while active), and spring-driven `strength(k, spring)`.
  - `crates/compose/src/play.rs`: `hop(v, up, time, gain)` scales bounce height and squash/stretch cleanly with clamped `gain` (`0.0..=1.4`).
  - `crates/shell/src/surface.rs`: re-attaches `Lens` on `(fresh || changed)` with DPI/slot-scaled reach `slot * 2.5 * k` (preserving `GROWTH = 1.18`); wired `press_scale()` and `hop_gain()` into `poke()`. Existing icon-reorder path glides neighbors with `motion.follow()` while held and springs dropped icon on release.
  - `crates/shell/src/overlay.rs` & `crates/shell/src/input.rs`: `refresh()` picks `motion.follow()` for pure position slides (`|dw| < 0.5 && |dh| < 0.5`), `motion.retreat()` when contracting, and `motion.panel()` when expanding; `magnify()`/`lens_to(x, motion)` pass `motion.follow()`; `carry()`/`step_aside()` wait `longest + motion.popover().max(motion.hide_settle())` when leaving and skip the `60 ms` pad under `motion.reduced`.
- **Glass & panel transitions implemented:**
  - `crates/motion/src/lib.rs`: added `theme()` (`220 ms` scaled by preset, `ZERO` when reduced), `pop_scale()` (`1.0` reduced, `0.97` Minimal, `0.96` Calm, `0.94` Cinematic, `0.93` Fluid/Snappy, `0.90` Elastic), `pop_spring()` (`spring(21.0, 0.88)`), and `glass_and_theme_helpers_match_presets_and_reduced_motion`.
  - `crates/compose/src/glass.rs`: unit-strength shadow bitmap (`shadow_opacity` animated via `fade`, avoiding Dark↔Light texture rebuilds); `GlassStyle::with_backdrop`; cached `tint_stops`/`rim_stops`/`solid_brush`/`live_dark`/`frost_state`/`shadow_reach`/`shadow_opacity` animated via `ColorKeyFrameAnimation` (`CompositionColorSpace::RgbLinear`, interruptible from live value, fixed initial `RefCell` borrow by cloning cached stop handles before `replace()`); clamped `CornerRadius` expressions with `Max(0, Min(g.r, Min(g.w, g.h) / 2))` (and `- 0.5` on rim) so narrow morphs never go negative; interruptible `pop_in(from, time, spring, start_scale)` avoiding 1-frame `1.0` flash and continuing from current opacity/scale when `was_leaving`. Added `unit_shadow_stays_bounded_for_opacity_scaling`.
  - `crates/shell/src/surface.rs`: `Surface::redo` crossfades pages smoothly on Dark↔Light flips while keeping tint/accent drags snappy (`page_time = ZERO`), caps `self.old` to avoid stacked fading pages on rapid toggles (`update` capped at 2).
  - `crates/shell/src/overlay.rs` & `crates/shell/src/app.rs`: cached shadow textures by `shadow_scale`, cleared `self.wall = None` when leaving `Glass::Wallpaper`, added `morph_spring()` so panel-to-smaller-panel contractions also use non-overshooting `motion.retreat()`, wired `pop_spring()`/`pop_scale()` to `pop_in`, and added `restyle_with(animate)` (`true` for `Tick::Restyle`, `Ev::Settings`, `Msg::Wallpaper`; `false` for `build()`/`rebuild()`/`gfx.recover()`).
- **Tests passed (`RUSTFLAGS=-Dwarnings`):** `fmt --all --check` + `clippy -p smooth-compose -p smooth-shell --all-targets --locked` (`0` warnings; prior run also checked `smooth-motion`); `smooth-motion` `10/10`, `smooth-compose` `2/2`, `smooth-shell` `21/21`.
- **Visual checks:** `tusky.exe --render` exited `0` for `bar-dark.png`, `bar-light.png`, `home-dark.png`, `home-light.png` (tight bar shadows, balanced panel shadows, clean borders/typography; note `--render` is software-only).
- **3 comparable idle benchmarks + spike trace (`target\release\tusky.exe --try`, `default`, 30 s settle, 10 s CPU, Win 11 `26300.10251`, 16 CPUs):**
  - Binary: Dock `3,567,104` B (`3.40 MB`) → **Glass/Panel `3,579,392` B (`3.41 MB`, `+12.3 KB` vs Dock / `+42.5 KB` vs Baseline)**, SHA-256 `6ef8082117db3639f7f5f2d8d7d90d7913a6dfc787d0a8d392cbeb48a87c6999`
  - Run 1: `66.90 MB` WS | `24.26 MB` Private | `637` Handles | `41` GDI | `24` USER | `0.313%` of 1 core (`0.0313s`) | `crash=False`
  - Run 2: `66.28 MB` WS | `23.70 MB` Private | `638` Handles | `41` GDI | `25` USER | `0.000%` of 1 core (`0.0000s`) | `crash=False`
  - Run 3: `66.79 MB` WS | `24.10 MB` Private | `639` Handles | `41` GDI | `25` USER | `0.625%` of 1 core (`0.0625s`) | `crash=False`
  - Mean: **`66.66 MB` WS** (`-7.28 MB` vs Baseline `73.94 MB`, **`PASS < 85 MB`**) | **`24.02 MB` Private** | `638` Handles | `41` GDI | `24.7` USER | `0.313%` of 1 core
  - Timeline trace (`t=2..40s`): `67.87` → `67.89` → `67.29` → `67.38` → `67.20` → `67.07` → `67.11 MB` WS (`PM 25.78` → `23.99 MB`, `Handles 638–644`, `Threads 34`, `CPU 0.6563s → 0.7500s`, `TRACE_CRASH=False`).
  - **Spike investigation:** Earlier Dock Run 1 (`92.71 MB` WS / `43.34 MB` PM / `661` Handles / `44` GDI / `31` USER) did **not** recur in 3 runs + 40 s trace (`0.62 MB` spread). Eliminated duplicate shadow bitmaps, leaked `self.wall`, uncached effect/gradient brushes, and unbounded `self.old` stacking; exact cause of the earlier one-off spike remains unconfirmed (capture WPR/ETW if it ever recurs on desktop).
- **Next (not started yet):** optional live interactive mouse/theme-toggle QA (including `Wallpaper` mode & Dark↔Light mid-flight interruption); move to Tusky Studio or Chameleon when instructed.

### 2. Tusky Studio — `UI foundation complete (2026-12-26)`
- **Primary skills:** `tusky-ui-design`, `tusky-native-windows`
- **Implemented (no new customization controls, Chameleon, or external dependencies):**
  - `crates/shell/src/state.rs`: expanded `Page` (`Page::STUDIO` 8 pages: `Look`, `Bar`, `Glass`, `Icons`, `Motion`, `Colors`, `Adaptive`, `Profiles`; `Page::SHELL` 7 preserved pages; `Page::SYSTEM` 2 preserved pages; kept all 11 prior variant names intact); added lazy `studio_wall: Option<Rc<Bitmap>>` (`None` whenever settings are closed).
  - `crates/shell/src/app.rs`: added `preview_thumb()` (downscales `st.wallpaper` to ≤ `240×72 px` only while `What::Settings(_)` is open; updates on `Msg::Wallpaper` if open; drops `self.st.studio_wall = None` on `close()`).
  - `crates/shell/src/ui.rs`: added `g::LAYER` (`\u{E81E}`); refined hairline `c.line` outlines on `button(Kind::Normal)`, `toggle` (off state), `slider` (plus clean knob circle when `glyph` is `None`), and `segments` (`well` + active `raised` pill).
  - `crates/shell/src/views/settings.rs` & `crates/core/src/pl.txt`: redesigned `920×660` (`NAV = 228 px`) Studio interface with recessed sidebar rail, grouped `Studio`/`Shell`/`System` headers, gliding selection ring + left accent bar (`3.5 px` inset), DPI-adaptive `nav_row_h()` (`24..=31 px` for 100–200% DPI), page header subtitles, compact non-interactive **Live dock preview** (`96 px` stage using existing `Painter` primitives, real `BarMetrics`, zones, `Edge`, `hide`, `glass`, `tint`, `rim`, `accent`, and loaded app icons; zero `ui.spot` calls so Tab/UIA order stays clean), `Tint` `%` readout (`Default: 62%`), and full Polish translation parity. Re-verified `layout-dark`/`look-dark`/`look-light`/`look-pl` after fixing `Hide by itself` subtitle truncation, `Apps` preview right padding, and sidebar accent-bar inset. Added `studio_groups_cover_all_pages_and_fit_dpi_heights`.
- **Tests passed (`RUSTFLAGS=-Dwarnings`):** `fmt --all --check`, `clippy -p smooth-core -p smooth-shell --all-targets --locked` (`0` warnings), `smooth-core` `87/87` + `garbage.rs` `6/6`, `smooth-shell` `22/22` (incl. `everything_has_a_translation`).
- **Release build:** `target\release\tusky.exe` — `3,598,848` B (`3.43 MB`, `+19.5 KB` vs Glass/Panel), SHA-256 `1b208c01cd7811ea0d89e4899d6bd4aca4613b563f36fa91ef09c0d4c504c176`.
- **Visual checks (`--render`, `exit=0`):** `look-dark`, `look-light`, `look-pl`, `layout-dark`, `glass-light`, `motion-dark`, `adaptive-light`, `profiles-dark`, `colors-dark`, `icons-light` (final 4 re-rendered after polish tweaks).
- **Memory benchmark — Studio closed vs open (`target\release\tusky.exe --try`, isolated `TUSKY_HOME`, prior identical-size `2b3d900e…` build before 3 minor layout tweaks):**
  - `CLOSED_INITIAL_20s`: **`67.66 MB` WS** / `24.97 MB` PM | `637` Handles | `41` GDI | `25` USER | `34` Threads
  - `STUDIO_OPEN_5s` (via `Call::Show` → `Page::General`): **`77.54 MB` WS** / `34.57 MB` PM | `656` Handles | `44` GDI | `31` USER | `41` Threads *(still `< 85 MB` target!)*
  - `STUDIO_OPEN_15s`: **`77.16 MB` WS** / `32.90 MB` PM | `657` Handles | `44` GDI | `31` USER | `41` Threads
  - `CLOSED_AFTER_8s` (`VK_ESCAPE`): **`68.80 MB` WS** / `27.92 MB` PM | `653` Handles | `44` GDI | `31` USER | `41` Threads
  - `CLOSED_AFTER_18s`: **`68.95 MB` WS** / `27.00 MB` PM | `653` Handles | `44` GDI | `31` USER | `41` Threads | `CPU` delta `0.0000s` (10 s) | `CRASH=False` | `CLEAN_QUIT=True EXIT_CODE=0`
- **Next (not started yet):** original signature presets, additional Studio controls, and live DPI/keyboard interactive QA on desktop.

### 3. Tusky Chameleon — `Not started`
- **Primary skills:** `tusky-color-science`, `rust-memory-optimization`
- **Build on:** `crates/shapes/src/color.rs`, `crates/platform/src/wallpaper.rs`, `crates/shell/src/overlay.rs`
- **Scope:** Pure-`f32` sRGB ↔ linear ↔ OKLab/OKLCH pipeline, chroma-preserving gamut mapping, worst-case translucent contrast checks (over black and white across `tint` range), downscaled wallpaper extraction, bounded cached icon accent extraction, per-monitor palettes, one-shot scheduled light/dark switching.
- **Exit gate:** Round-trip, gamut, grayscale/empty, and 360°-hue translucent contrast tests; extraction timing measured; idle WS ≤ 100 MB.

## Pre-Track Checklist
- [ ] Commit or adjust the 3 pending shadow/icon-overflow edits (`glass.rs`, `overlay.rs`, `surface.rs`).
- [ ] Verify `tusky.exe --release` non-trial combined main + guard WS ≤ 100 MB (and check Handle/GDI/USER stability over 20× panel cycles).
