# OKLab, OKLCH & Contrast Math Reference

## Current Tusky Color Pipeline (`crates/shapes/src/color.rs`)
- `luminance()`: linearizes sRGB (`c <= 0.04045 ? c / 12.92 : ((c + 0.055) / 1.055)^2.4`), weights `0.2126 R + 0.7152 G + 0.0722 B`.
- `contrast(o)`: `(max(L1, L2) + 0.05) / (min(L1, L2) + 0.05)`.
- `accent(rgba)`: 36-bin hue histogram weighted by `s * (1 - |2l - 1|)^0.7`; skips `a <= 128` and `k < 0.06`; returns `None` if dominant bin fails threshold (gray/monochrome wallpaper).
- `vivid(c)`: currently clamps HSL `s` to `0.55..=0.85`, `l` to `0.58..=0.68`, then mixes toward white up to 8× until contrast vs `#131318` ≥ `5.0`.
- `Palette::new(dark, accent, strength)`: clamps `strength` to `0.3..=0.95`. Light glass boosts body opacity (`1.0 - (1.0 - strength) * 0.62`) so dark wallpapers don't muddy light text.

## Exact sRGB ↔ Linear ↔ OKLab ↔ OKLCH (Björn Ottosson)
- **Linear sRGB → LMS:**
  - `l = 0.4122214708 r + 0.5363325363 g + 0.0514459929 b`
  - `m = 0.2119034982 r + 0.6806995451 g + 0.0873969566 b`
  - `s = 0.0883024619 r + 0.2817188376 g + 0.6299787005 b`
- **Cube root:** `l_ = l.cbrt()`, `m_ = m.cbrt()`, `s_ = s.cbrt()`
- **LMS' → OKLab `(L, a, b)`:**
  - `L = 0.2104542553 l_ + 0.7936177850 m_ - 0.0040720468 s_`
  - `a = 1.9779984951 l_ - 2.4285922050 m_ + 0.4505937099 s_`
  - `b = 0.0259040371 l_ + 0.7827717662 m_ - 0.8086757660 s_`
- **Inverse OKLab → LMS':**
  - `l_ = L + 0.3963377774 a + 0.2158037573 b`
  - `m_ = L - 0.1055613458 a - 0.0638541728 b`
  - `s_ = L - 0.0894841775 a - 1.2914855480 b`
  - Cube (`l = l_*l_*l_`, etc.) → linear sRGB:
    - `r = +4.0767416621 l - 3.3077115913 m + 0.2309699292 s`
    - `g = -1.2684380046 l + 2.6097574011 m - 0.3413193965 s`
    - `b = -0.0041960863 l - 0.7034186147 m + 1.7076147010 s`
- **OKLab ↔ OKLCH:** `C = a.hypot(b)`, `h = b.atan2(a).rem_euclid(TAU)`; `a = C * h.cos()`, `b = C * h.sin()`.
- **Encode linear → sRGB:** `x <= 0.0031308 ? 12.92 * x : 1.055 * x^(1/2.4) - 0.055`.

## Gamut Mapping & Translucent Backdrop Check
- **Binary-search chroma reduction** (≤ 12 iterations) at fixed `(L, h)` finds max in-gamut chroma without shifting hue; only clamp tiny float overshoot (`-1e-5..1.00001`).
- **Worst-case glass composite:** For foreground `fg` over translucent tint `(t.r, t.g, t.b, t.a)`, check `fg.contrast(blend(tint, BLACK))` **and** `fg.contrast(blend(tint, WHITE))` across configured tint bounds (`0.30..=0.95`) so readability holds over both bright and dark wallpapers/apps.
