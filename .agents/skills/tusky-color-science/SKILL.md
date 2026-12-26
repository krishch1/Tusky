---
name: tusky-color-science
description: >-
  Deterministic perceptual color-science skill for Tusky Chameleon (crates/shapes/src/color.rs and
  crates/platform/src/wallpaper.rs). Covers sRGB/linear RGB, OKLab/OKLCH, relative luminance,
  WCAG contrast, perceptual interpolation, downscaled wallpaper palette extraction, cached icon
  accent extraction, per-monitor palettes, scheduled themes, gamut mapping, and translucent glass
  readability. Use when changing colors, palettes, themes, contrast, or wallpaper/icon extraction.
---

# Tusky Color Science

Use lightweight, pure, deterministic floating-point math inside `crates/shapes/src/color.rs` (zero OS deps, zero ML, zero extra crates). Load [oklch-and-contrast-math.md](./references/oklch-and-contrast-math.md) for exact formulas and current `Palette`/`accent()` structure.

## Existing Foundation
- `crates/shapes/src/color.rs`: `Color { r, g, b, a }`, `rgb()`, `luminance()` (IEC 61966-2-1 sRGB → linear), `contrast()`, `hsl()` / `from_hsl()`, `mix()`, `accent(&[u8])` (36-bin weighted hue histogram), `vivid()`, `Palette::new(dark, accent, strength)`.
- `crates/platform/src/wallpaper.rs`: `current(x, y)` (per-monitor `IDesktopWallpaper`, `TranscodedWallpaper` fallback, solid color fallback), `pixels(&Picture, w, h)` cropped downscaled readback.
- `crates/shell/src/overlay.rs`: per-monitor `Overlay` instances ready for per-monitor palettes.

## Mandatory Rules
1. **Perceptual correctness:** Prefer linear RGB and **OKLab / OKLCH** (Björn Ottosson) for interpolation, lightness tuning, hue rotation, and gamut mapping—avoid naive sRGB mixing or HSL lightness assumptions (blues/violets appear far darker in HSL than yellows at equal `L`).
2. **Contrast & translucent readability:** Guarantee WCAG contrast against **worst-case composited glass** (both tinted over dark `#000` and tinted over light `#fff`, not just `p.solid`!). Target ≥ **4.5:1** for normal body text, ≥ **3.0:1** for large text/UI glyphs/active controls.
3. **Bounded, downscaled extraction:** Never read full-resolution 4K/8K bitmaps continuously. Extract wallpaper palettes once on wallpaper/display change from a small downscaled buffer (e.g., ≤ `64–128 px` longest side). Never run continuous screenshots or ML clustering.
4. **Cached icon extraction:** Key extracted app-icon accents by icon/path hash inside a bounded cache; compute once lazily when loaded, never per frame or per hover.
5. **Per-monitor & scheduled themes:** Isolate per-monitor palette state per `m.id` with safe fallback to primary/default palette. Drive scheduled light/dark switches from a single one-shot timer targeting the next transition (zero polling!).
6. **Gamut mapping:** Map out-of-gamut OKLCH colors cleanly into linear sRGB `[0, 1]` (chroma reduction at constant `L` and `h` beats hard RGB channel clipping, which shifts hue).
7. **Zero extra dependencies:** Pure `f32` math using `std` (`powf`, `cbrt`, `sin_cos`, `atan2`, `hypot`).

## Official References
- OKLab / OKLCH (Björn Ottosson): https://bottosson.github.io/posts/oklab/
- WCAG 2.2 Relative Luminance & Contrast: https://www.w3.org/TR/WCAG22/#dfn-relative-luminance
- CSS Color 4 OKLab/Gamut concepts (math reference only—implement in Rust, never CSS): https://www.w3.org/TR/css-color-4/#ok-lab

## Verification
- Unit-test round-trips (`sRGB ↔ linear ↔ OKLab ↔ OKLCH`), gamut clamping into `[0, 1]`, grayscale/empty/all-transparent image handling, deterministic output, and worst-case contrast across all 360° hues for **both** dark and light themes (`alpha` composited over black and white at min/max `tint`).
- Measure extraction time and memory on representative wallpapers/icons to stay well within Tusky's idle RAM gate (`≤ 100 MB`).
