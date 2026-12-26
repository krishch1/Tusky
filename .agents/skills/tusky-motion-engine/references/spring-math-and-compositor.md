# Spring Math & Compositor Notes

## Analytical Damped Spring (`crates/motion/src/lib.rs`)
For mass = 1, undamped angular frequency `ω = omega` (rad/s), damping ratio `ζ = zeta`, displacement `d = x0 - target`:
- **Underdamped (`ζ < 1`):** `ωd = ω√(1 - ζ²)`, `x(t) = target + e^(-ζωt)(d cos(ωd t) + b sin(ωd t))`, where `b = (v0 + ζωd)/ωd`. Exact velocity derivative: `v(t) = -ζω(x(t) - target) + e^(-ζωt)ωd(b cos(ωd t) - d sin(ωd t))`.
- **Critically damped (`|ζ - 1| < 1e-3`):** `c = v0 + ωd`, `x(t) = target + (d + ct)e^(-ωt)`, `v(t) = (c - ω(d + ct))e^(-ωt)`.
- **Overdamped (`ζ > 1`):** `q = ω√(ζ² - 1)`, `r1,2 = -ζω ± q`, `c2 = (v0 - r1 d)/(r2 - r1)`, `c1 = d - c2`, `x(t) = target + c1 e^(r1 t) + c2 e^(r2 t)`.
- **Overshoot (`ζ < 1`):** `exp(-ζπ / √(1 - ζ²))`.
- **Settle time (`eps`):** `-ln(eps) / decay`, where `decay = ζω` (`ζ ≤ 1`) or `ω(ζ - √(ζ² - 1))` (`ζ > 1`).

## Compositor Gotchas in `crates/compose`
1. **Setting a static value over a running animation (`glass::put`):** Stopping an animation and immediately calling `SetOffset` can be skipped by the compositor. Use a 1 ms two-keyframe animation (`glass::put`) to guarantee replacement.
2. **Simultaneous X/Y/Scale transforms:** Animate `Scale.X` and `Scale.Y` individually (`SIDES` in `glass.rs`) so separate systems don't clobber each other.
3. **One property set drives glass geometry:** `px`, `py`, `w`, `h`, `r`, `ax`, `ay` drive clip, backdrop, tint, rim, and shadow via `ExpressionAnimation` so sub-layers never lag apart during resizing/morphing.
4. **Island vs panel shadows:** `GlassStyle::bar` (`reach = 14.0`, `corner = 18.0`, `strength * 0.65`) keeps bar halos tight over open apps; `GlassStyle::new` (`reach = 34.0`) serves floating panels (`Home`, `Start`, `Settings`, `Quick`, `Menu`).
5. **Reusing `Carrier`:** `play::Carrier` separates hide/reveal offsets from `Glass`'s internal resize/hover animations. Keep choreography parameters bounded and skip `after` delay when interrupting an in-progress hide/reveal.

## Bounds Guidance for Motion 2.0
When exposing user/preset-tunable springs, clamp inputs in `crates/core/src/config.rs` (`repair()` + `#[serde(default)]`)—e.g. finite `omega` in a safe responsive band (no zero/negative/infinite frequencies) and `zeta` strictly positive (never `<= 0`, which oscillates forever!). Keep defaults matching existing `Motion { style: Springy, speed: Normal }`.
