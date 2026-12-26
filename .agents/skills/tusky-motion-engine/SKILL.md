---
name: tusky-motion-engine
description: >-
  Analytical spring physics and Windows.UI.Composition animation skill for Tusky Motion 2.0.
  Covers damped harmonic oscillators, position/velocity continuity, numerical stability, bounded
  spring parameters, interruptibility, compositor keyframes, refresh-rate independence, frame
  pacing, dock magnification, panel morphing, reduced motion, and animation disposal. Use when
  modifying crates/motion, crates/compose/src/{glass,play,parts}.rs, or overlay/surface animations.
---

# Tusky Motion Engine

Extend and refine Tusky's existing engine (`crates/motion` + `crates/compose`). Do **not** introduce a competing animation runtime, JS engine, or CPU `requestAnimationFrame`-style loop. Load [spring-math-and-compositor.md](./references/spring-math-and-compositor.md) for equations and exact file mappings.

## Core Architecture
- `crates/motion/src/lib.rs` (OS-free, unit-tested): `Spring { omega, zeta }`, `Animated` (analytical position/velocity tracking), `Motion { style, speed, reduced }`.
- `crates/compose/src/glass.rs`: property-set expression animations (`px`, `py`, `w`, `h`, `r`, `ax`, `ay`), `drive()`, `go()`, `fade()`, `zoom()`, `scale()`, `put()`.
- `crates/compose/src/play.rs`: `Carrier` hide/reveal choreography, `hop()`, `dip()`, `Held`, `fly()`.
- `crates/compose/src/parts.rs`: `glide()`, `Frame`, `Lens` (dock magnification), `Wave`, `Marquee`.
- `crates/shell/src/overlay.rs`: `carry()` wave choreography, `lift()`, `magnify()`, `tick()` disposal of finished `leaving`/`flights`.

## Mandatory Rules
1. **Analytical continuity:** Every retarget starts from exact `(x, v) = animated.at(now)` so interrupted springs never teleport or spike velocity.
2. **Numerical stability & bounded params:** Guard `(zeta - 1.0).abs() < 1e-3` (critical damping branch), clamp/validate finite `omega > 0` and `zeta > 0` (reject NaN/Inf/negative values), and bound settle durations to prevent runaway or stalled compositor animations.
3. **Refresh-rate independence:** Drive continuous motion inside `Windows.UI.Composition` (`CreateSpringScalarAnimation` / `CreateScalarKeyFrameAnimation` / `ExpressionAnimation`). Keep the UI thread asleep when nothing is changing.
4. **Windows period quirk:** Keep `Spring::period()` = `Duration::from_secs_f32(1.0 / omega)` (inverse angular frequency, measured against `Windows.UI.Composition` — do not replace with `2π / omega` without re-measuring).
5. **Reduced motion:** When `Motion::reduced` is `true` (Windows "Animation effects" off), every transition snaps immediately (`None` spring / `Duration::ZERO`).
6. **Resource disposal:** Every temporary `Visual`, `Layer`, or `Surface` created for flights, blooms, pop-outs, or leaving islands must be removed in `tick()` once settled, without scheduling wakeups past completion.
7. **Contain dock & panel bounds:** Keep `GROWTH` / `Lens` magnification and spring overshoot visually clean against island borders and active windows (currently `GROWTH = 1.18` in `crates/shell/src/surface.rs`).
8. **Zero extra dependencies:** Use `std` math + `windows-rs` composition APIs only.

## Official References
- Composition Animations & Springs: https://learn.microsoft.com/en-us/windows/apps/desktop/modernize/ui/visual-layer-in-desktop-apps and https://docs.rs/windows/0.62.2/windows/UI/Composition/struct.SpringScalarNaturalMotionAnimation.html
- Expression animations: https://learn.microsoft.com/en-us/windows/uwp/composition/expression-animations

## Verification
- Unit-test underdamped (`zeta < 1`), critically damped (`zeta ≈ 1`), and overdamped (`zeta > 1`) branches in `crates/motion` for continuity across mid-flight retargets, NaN/extreme-parameter clamping, finite settle time, and `Motion::reduced`.
- Verify zero residual CPU/timer wakeups after animations settle (no permanent `tick()` reschedule).
- Verify compositor animations visually in live `target\fast\tusky.exe --try` (remember `--render` is static software rendering).
