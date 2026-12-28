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

## Dock responsiveness audit

- The old lens started a compositor spring for each same-hit mouse move and skipped the coordinate update on icon boundaries. It also used the target island position while the visible page could still be sliding. Each changed pointer coordinate now updates one scalar in overlay pixels. The compositor evaluates the existing quintic falloff using the live page and icon offsets. Entry and exit retarget a separate, nearly critically damped strength spring with the analytical starting position and velocity. Reduced motion and the magnification setting gate the effect.
- Hit testing keeps the menu, sheet, popover, open-island, resting-island priority and uses the existing layout hitboxes without allocating temporary lists. Dragging reads the existing spots and reorders the cached task list when a slot is crossed. Normal Win32 window enumeration remains on the window-update path. Unchanged icon destinations no longer restart their move springs.
- The island carrier owns auto-hide and reveal transforms, including the island wave. The icon visual keeps press and launch feedback. Panel content crossfades from the start of a morph and the glass owns the geometry. A reversing popover keeps its scale pivot. Updating the lens coordinate creates no drawing surface, timer, or animation object. Hit changes still drive highlights and previews.
- An isolated trial tested rapid sweeps, persisted icon reordering, and eight interrupted panel open/close cycles for each of Fluid, Snappy, Elastic, Cinematic, and Minimal. The auto-hide input region measured 2 px hidden, 54 px revealed, and 2 px after leaving. At a fixed hover point the Start glyph covered approximately 25 × 24 colored pixels with magnification enabled and 21 × 20 with it disabled, returning to baseline at the far sample.
- Verification used `RUSTFLAGS=-Dwarnings` with `cargo fmt --all --check`, workspace Clippy and tests with `--locked`, and `cargo build -p smooth-shell --release --locked`. All 152 tests passed.

### Windows measurements

Windows 11 build 26300, 16 logical CPUs, 120 Hz AMD Radeon 680M display. Each active run posted 2,880 mouse messages over 12 seconds to an isolated trial dock using the same path. Frame intervals are system-wide DWM FrameId events captured through user-mode ETW. GPU values are Windows GPU Engine counters, averaged over nine samples of the busiest engine per PID. WPR's CPU, GPU, and DesktopComposition profiles returned `0xc5585011`, so input-to-photon latency and app-specific presentation timing were unavailable.

| Build, 240 Hz paced input | Tusky CPU time | Active WS (MiB) | DWM p50 / p95 (ms) | DWM busiest GPU engine |
| --- | ---: | ---: | ---: | ---: |
| Installed baseline, WARP | 140.62 ms | 65.54 | 8.35 / 8.77 | 8.70% |
| New release, WARP | 531.25 ms | 65.28 | 8.35 / 8.82 | 8.92% |
| New release, hardware-first experiment | 531.25 ms | 79.68 | 8.35 / 8.76 | 8.79% |

All three paced traces had zero observed DWM intervals over 12.5 ms during the sweep. Tusky's sampled GPU engines rounded to 0% for all three. A separate burstier pointer run used 359.38 ms CPU on the baseline and 250 ms on the new WARP build. CPU cost depends on input cadence, and the paced sample increased by 3.25 percentage points of one core while delivering every changed coordinate to the lens. Hardware-first reached 113.96 MiB WS in the burstier run with comparable timing. Its default idle run reached 98.83 MiB WS, 60.45 MiB private bytes, and 1,453 handles. Retained the existing WARP-first device order and hardware fallback.

The existing `scripts\bench-tusky.ps1` used isolated `--try` homes, a 30 s settle, and a 10 s CPU window. Neither build generated a crash file.

| Trial scenario | Baseline WS / private (MiB) | Release WS / private (MiB) | Baseline / release CPU time |
| --- | ---: | ---: | ---: |
| Default | 67.37 / 24.43 | 67.78 / 24.38 | 15.6 / 0 ms |
| Split telemetry | 69.03 / 26.59 | 70.12 / 30.60 | 15.6 / 15.6 ms |

Release SHA-256 `3b16eecc4094ae2603f2b4559b653430e5e3e8a7ba3304db81bb53befc1dc8fd` (3,594,752 B).

The running installation restarted cleanly with its existing auto-hide and taskbar-replacement settings. Configuration and stash hashes matched after restart, and the new guard recreated the taskbar recovery journal. At 30 s settle plus a 10 s CPU window, working set was **66.23 MiB combined** (65.93 main + 0.30 guard), private bytes were 24.61 MiB combined, and CPU time was 15.6 ms. The previous long-running instance measured 78.06 MiB combined (76.02 main + 2.04 guard) in a 10 s window. Those live samples have different process ages. The old executable and data snapshots are in `target\motion-baseline\live-backup-20261226-183823`.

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

### 2. Tusky Studio — `Profiles and preview`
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
#### Advanced customization

- **Glass** keeps the existing tint and backdrop selector and adds extra blur, saturation, material opacity, rim strength, and shadow softness, intensity, and elevation. Extra blur starts at zero so existing Live and Wallpaper materials keep their base blur. Solid mode exposes opacity, tint, rim, and shadows.
- **Layout** adds corner rounding and vertical padding alongside the existing island spacing and edge margin. General padding flows through `BarMetrics`, including the dock footprint, reveal reach, and reserved strip. **Icons** is the single place for app icon size and adds icon spacing, magnification intensity, and running-indicator visibility. **Colors** keeps the accent swatches and adds foreground and border swatches. A foreground override uses the nearest blend toward its theme's default text color when it needs more contrast.
- Each group resets its own controls. Older TOML keeps the previous visuals, and numeric values are repaired at load time. New settings reuse existing native sliders, keyboard navigation, UI Automation, and Polish translations.
- Pointer drags coalesce expensive paints on a one-shot 42 ms update. Compositor backdrop brushes are shared per overlay and only rebuilt for a changed source or filter. Wallpaper textures are reused, and shadow textures are replaced only when their pixel reach or device changes. Color, opacity and elevation changes reuse the shadow texture.
- Studio tab switches reuse the chrome layer and navigation ring, and release the previous tab's scrolling body. Theme flips still crossfade and preserve scroll. The preview wallpaper cache is bounded to one 240 × 72 thumbnail, reused across tabs, and released when Studio is closed or replaced.
- Inspected dark and light renders of Layout, Glass, Icons, and Colors, plus the Polish Glass render. Live UI Automation at 125% DPI exercised every new slider, material mode, running-indicator toggle, color choice, and group reset in dark and light, and confirmed saved values and pins in isolated homes. Formatting, workspace Clippy, all 153 tests, and the locked release build passed with `RUSTFLAGS=-Dwarnings`.
- In the dark stress run, after changing all four pages and reopening and closing Studio 20 times, combined main + guard WS was **83.69 MiB** at 6 seconds closed and **85.10 MiB** 10 seconds later. The latter included 24.14 MiB of main private working set and 40.44 MiB of main private bytes (29.03 MiB at the first closed sample). GDI stayed at 41, USER moved from 26 after warmup to 27, and main handles went from 695 to 719. Open WS peaked at 109.15 MiB in the sampled cycles. The comparable previous release's 20-cycle navigation-only run closed at 88.25 MiB combined. The samples show a higher warm footprint than a fresh start and stable GDI counts over the measured interval. They do not establish the source of every retained handle.
- The tuned idle trial used 24 px extra blur, 125% saturation, 150% shadow softness, 200% elevation, and maximum icon size, spacing, padding, and magnification. After a 30-second settle and 10-second sample it measured **70.88 MiB combined** (70.55 main + 0.33 guard), 27.48 MiB main private bytes, and no sampled main CPU time. Release binary `target\release\tusky.exe` is 3,625,472 B, SHA-256 `e8e5b3b98128655609a36d458274889258c218bb3637067909bf1fd8f7595d45`.
- The existing release benchmark script passed its 30-second settle and 10-second idle window in both isolated `--try` scenarios. Default used 71.19 MiB WS, 27.20 MiB private bytes, and 15.6 ms CPU. Split telemetry used 70.31 MiB WS, 28.09 MiB private bytes, and 46.9 ms CPU. Neither trial generated a crash file.

#### Profiles, preview, and resource lifetime

- Studio saves named profiles and imports or exports versioned `.tusky-profile` files. A profile contains appearance, motion, and dock layout, with app pins, app icon paths, feeds, and Windows integration excluded. Imports are size-limited and checked for schema and valid settings before entering the library. Colliding imports receive a distinct name. Profile saves, config saves, and exports flush a uniquely created temporary file and atomically replace the destination in the same directory.
- Undo and redo cover appearance changes, including presets, profile loads, and reset. A slider drag or island reorder records one starting snapshot. The Profiles reset restores appearance defaults while retaining saved profiles, pins, and unrelated config.
- The miniature uses the real island layout and native bar drawing, actual app icons and running indicators, and the same magnification falloff for its sample. Studio chrome uses separate sidebar and header surfaces. A repaint loads only visible scroll strips, with prefetch during scrolling. Retiring bodies detach strip visuals whose masks reference their scroller.
- The previous release reached **109.84 MiB** combined open and **89.69 MiB** after closing in the matched 20-cycle run. An intermediate build with in-process file dialogs closed at **106.75 MiB**, with GDI rising from 41 to 73 and USER from 24 to 54. The picker now opens in a short-lived instance of the same executable so the shell dialog and extension caches leave when it exits. The picker also exits if its parent closes the pipe.
- Final trial with a guard measured **69.86 MiB** combined before Studio, **107.00 MiB** after exercising the controls and profile dialogs, and **104.75 MiB** at the last sampled open cycle. Those active samples exclude the modal picker, which had already exited. After closing for 6 seconds the main used 90.63 MiB WS and the guard 0.31 MiB. Ten seconds later combined WS was **90.25 MiB**. Main GDI stayed at 41 throughout; USER and handle counts ended at 32 and 741 versus 25 and 652 before the run. Active and warmed idle exceeded their preferred targets in this stress test. The closed samples passed the 100 MiB ceiling.
- The standard release idle script used 30 seconds of settling and a 10-second CPU window. Default measured **71.02 MiB WS**, 27.83 MiB private bytes, and 0 ms CPU. Split telemetry measured **71.32 MiB WS**, 28.03 MiB private bytes, and 31.2 ms CPU. Those isolated `--try` benchmark runs measure the main process.
- Dark/light and Polish previews rendered at release settings. Live Windows UI Automation exercised profile save, export and import through the native dialogs, loading, reset, undo, and redo. Exported profiles excluded the test pins. The two picker processes used 55.23 MiB and 54.46 MiB respectively and exited after the selection. The main process stayed at 41 GDI objects after both dialogs.
- Formatting, workspace Clippy, all 155 tests, and the release build passed with `RUSTFLAGS=-Dwarnings`. The 3,770,880-byte release executable has SHA-256 `ecf2f27cae4387a69f9259cc695019322eb90498221d7d558d8daf5b11e3b0e2`.
- At 120 Hz, paired eight-second sweeps of 1,920 posted pointer messages produced whole-desktop DWM FrameId p95 intervals of 8.61 ms before and 8.74 ms after, with no observed intervals above 12.5 ms in either run. These are desktop pacing samples, not input-to-photon measurements. The final release also passed the live pin-reorder check and eight interrupted panel cycles.
- The installed release and guard restarted from `%LOCALAPPDATA%\Programs\Tusky\tusky.exe`. After 30 seconds of settling and a 10-second idle window, they used **66.12 MiB combined WS** (65.80 main + 0.32 guard), 22.35 MiB combined private bytes, and 31.25 ms main CPU. The restart preserved the configuration and all existing stash entries. The prior executable and data snapshots are in `target\motion-baseline\live-backup-20261227-003212`.

### 3. Tusky Chameleon — `Not started`
- **Primary skills:** `tusky-color-science`, `rust-memory-optimization`
- **Build on:** `crates/shapes/src/color.rs`, `crates/platform/src/wallpaper.rs`, `crates/shell/src/overlay.rs`
- **Scope:** Pure-`f32` sRGB ↔ linear ↔ OKLab/OKLCH pipeline, chroma-preserving gamut mapping, worst-case translucent contrast checks (over black and white across `tint` range), downscaled wallpaper extraction, bounded cached icon accent extraction, per-monitor palettes, one-shot scheduled light/dark switching.
- **Exit gate:** Round-trip, gamut, grayscale/empty, and 360°-hue translucent contrast tests; extraction timing measured; idle WS ≤ 100 MB.

## Pre-Track Checklist
- [ ] Commit or adjust the 3 pending shadow/icon-overflow edits (`glass.rs`, `overlay.rs`, `surface.rs`).
- [ ] Verify `tusky.exe --release` non-trial combined main + guard WS ≤ 100 MB (and check Handle/GDI/USER stability over 20× panel cycles).

## Security & Reliability Audit (Sanitized Summary, 2026-12-27)
- **Scope:** Sequential evidence-based audit across the six-crate workspace (`core`, `motion`, `shapes`, `compose`, `platform`, `shell`), CI/release workflows, and offline `Cargo.lock` advisory scan (`cargo audit --no-fetch`: `0` advisories across `1,654` loaded advisories).
- **Remediated categories (19 source files, minimal hardening):**
  - Bounded buffer, image, registry, store, clipboard, tray-icon, and updater probe allocations and dimension/arithmetic checks (`clipboard.rs`, `image.rs`, `util.rs`, `store.rs`, `profiles.rs`, `tray.rs`, `clips.rs`, `update.rs`).
  - WinHTTP transport hardening: TLS 1.2/1.3 floor, HTTPS→HTTP redirect downgrade blocking (preserving GitHub HTTPS→HTTPS asset redirects), upfront `Content-Length` check, strict response-size enforcement, and URL pointer bounds checks (`web.rs`).
  - Native handle/memory leak fixes and FFI/hook boundary guards: `GlobalFree` on clipboard/OLE drag error paths, `HRGN`/`SafeArray` cleanup, `catch_unwind` at Win32 window procedures, null/length checks in window/hook/version callbacks, dedicated STA thread for icon picker, cached `powrprof.dll` handle, and `child.wait()` on taskbar helper timeout (`win.rs`, `tray.rs`, `pick.rs`, `keys.rs`, `take.rs`, `uia.rs`, `wins.rs`, `power.rs`, `taskbar.rs`).
  - Path, flag, and parser hardening: control/quote rejection on Explorer reveal paths, `ParentDir` rejection on stash picture cleanup, strict updater asset API prefix and flag checks with `create_new` staging, `to_ascii_lowercase` index fix in MSI command rewriting, `checked_mul` overflow guard in recurrence rules, and scoped `AllowSetForegroundWindow(pid)` (`util.rs`, `clips.rs`, `update.rs`, `removal.rs`, `ics.rs`, `win.rs`).
- **Verification (`RUSTFLAGS=-Dwarnings`):** `cargo fmt --all` clean, `cargo clippy --workspace --all-targets --locked` (`0` warnings), `cargo test --workspace --locked` (`157/157` passed, incl. 2 new test functions and 3 expanded regression tests), `cargo build -p smooth-shell --release --locked` (`3,786,240` B, SHA-256 `586016f69167d9c1ba0dbb65441d3266cc41dd483e87d7cbef974d83729cc8e1`).
- **Idle benchmarks (`scripts\bench-tusky.ps1`, `--try`, isolated `TUSKY_HOME`, 30 s settle, 10 s CPU):**
  - `default`: **`66.31 MB` WS** | `23.07 MB` Private | `636` Handles | `41` GDI | `24` USER | `0.156%` of 1 core | `crash=False` (`PASS`)
  - `split-telemetry`: **`67.54 MB` WS** | `25.27 MB` Private | `635` Handles | `41` GDI | `23` USER | `0.469%` of 1 core | `crash=False` (`PASS`)
- **Known residual risks & coverage gaps:** releases remain unsigned (verified via SHA-256 over HTTPS), `TuskyShellCall` allows cross-integrity `Show`/`Quit` by design, CI actions use tag pins instead of SHA pins, `update::hand_over` retains a theoretical PID-recycling window, and undocumented DWM/audio COM interfaces remain with existing fallbacks. UI view modules (`views/*.rs`) and large shell orchestration files (`app.rs`, `input.rs`, `overlay.rs`, `surface.rs`, `render.rs`) received targeted sink scans rather than full line-by-line review; live OSV network scanning was not executed. Do not treat this audit as a guarantee of complete security.

### 4. Tusky Island — `Implemented & installed (2026-12-28)`
- **Primary skills:** `tusky-motion-engine`, `tusky-ui-design`, `ponytail`
- **Implemented (zero new dependencies, background services, or idle loops):**
  - `crates/core/src/config.rs`, `presets.rs`, `profiles.rs`, `pl.txt`: added `TuskyIsland` (`enabled`, `clock`, `media`, `volume`, `charging`, `timer`, `notifications`), defaulting **on** in `Config::default()` / `Tusky Default` preset and **off** in all 9 other presets; preserved backwards-compatible `#[serde(default)]` deserialization for legacy configs and `.tusky-profile` files; added Polish localization.
  - `crates/shell/src/state.rs`, `app.rs`, `input.rs`, `views/mod.rs`: added `Pill::Charging`, `charging_until`, `pill_expanded`, and `island_media_expanded()`; wired volume changes from `Msg::Sound` and plug/charge transitions from `App::power()` with single-shot `Tick::Pill` expiration and auto-hide `news()` support; kept `Tick::Second` active only for a running timer or hovered playing media card; respected `island.*` visibility toggles and `Motion::reduced`.
  - `crates/shell/src/views/bar.rs`, `settings.rs`, `render.rs`: replaced the `Tusky Default` idle pill with a sleek compact capsule (status dot + tabular clock + mute/low-battery/charging indicator), added hover-expandable `318 × 72` dynamic music card (artwork, marquee title, artist, compositor `Wave`, hairline progress bar, `Prev`/`Play`/`Pause`/`Next` buttons), `Charging` capsule (`Charging`/`Plugged in`/`On battery`, fill bar, `%`), and timer `Stop` button while preserving the original pill identically when disabled; reused existing `Glass` spring morphing into `What::Home` and added `Tusky Island` toggles under *Studio → Layout*; added `pill-music-open`, `pill-charging`, and clean `pill-idle`/`pill-classic` `--render` modes.
- **Verification (`RUSTFLAGS=-Dwarnings`):** `cargo fmt --all --check`, `cargo clippy --workspace --all-targets --locked` (`0` warnings), `cargo test --workspace --locked` (**`160/160` passed**, incl. new config, profile compat, state priority/visibility, and bar size tests), `cargo build -p smooth-shell --release --locked` (`3,808,768` B, SHA-256 `f1227b6638b65408389705c8dd37490ca1c1a8c8598aa5fbad6b781c79ad1a8a`).
- **Visual checks (`--render`, `exit=0`):** inspected `true-idle-dark`, `true-idle-light`, `true-classic-dark`, `music-compact-dark`, `music-open-dark`, `music-open-light`, `charging-dark`, `charging-pl`, `volume-dark`, `timer-dark`, `bar-dark`, `bar-light`, `settings-bar-dark`, and `settings-bar-pl`.
- **Idle benchmarks (`scripts\bench-tusky.ps1`, `--try`, isolated `TUSKY_HOME`, 30 s settle, 10 s CPU, pre-`render.rs`-fix identical runtime build `bc45e755…`):**
  - `default`: **`70.31 MB` WS** (`+4.00 MB` vs prior `66.31 MB`, **`< 5 MiB` delta PASS**) | `27.55 MB` Private | `657` Handles | `41` GDI | `26` USER | `0.0000s` CPU / 10 s | `crash=False` (`PASS`)
  - `split-telemetry`: **`69.42 MB` WS** (`+1.88 MB` vs prior `67.54 MB`) | `27.14 MB` Private | `657` Handles | `41` GDI | `26` USER | `0.0000s` CPU / 10 s | `crash=False` (`PASS`)
- **Live installation updated:** `%LOCALAPPDATA%\Programs\Tusky\tusky.exe` (`PID 12004` main `74.28 MB` WS + `PID 17452` guard `0.20 MB` WS = **`74.48 MB` combined WS** / `29.67 MB` PM, `config.toml` & `stash.json` preserved, `crash.txt=False`); rollback backup at `%LOCALAPPDATA%\Tusky-rollback\v0.2.1-prev\tusky.exe`.
