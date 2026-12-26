//! Springs that can be interrupted at any moment without a jump, and the motion
//! tokens the shell is built from. No OS code.

use std::time::{Duration, Instant};

pub const OMEGA_RANGE: (f32, f32) = (2.0, 80.0);
pub const ZETA_RANGE: (f32, f32) = (0.15, 3.0);
pub const STIFFNESS_RANGE: (f32, f32) = (0.5, 2.0);
pub const DAMPING_RANGE: (f32, f32) = (0.4, 1.8);
pub const SPEED_RANGE: (f32, f32) = (0.5, 2.0);

const SETTLE_POS: f32 = 0.0005;
const SETTLE_VEL: f32 = 0.005;
const CRIT_EPS: f32 = 1e-3;
const ENV_CUTOFF: f32 = 1e-6;

/// Clamp a finite float into `(min, max)`, falling back to `default` for NaN/Inf.
pub fn clamp_finite(value: f32, (min, max): (f32, f32), default: f32) -> f32 {
    if value.is_finite() {
        value.clamp(min, max)
    } else {
        default
    }
}

/// Clamp and quantize a tuning multiplier to `0.05` steps for crisp sliders and stable TOML.
pub fn clamp_factor(value: f32, range: (f32, f32), default: f32) -> f32 {
    let v = clamp_finite(value, range, default);
    ((v * 20.0).round() / 20.0).clamp(range.0, range.1)
}

/// Normalise a tuning factor inside `(min, max)` to `0.0..=1.0`.
pub fn to_slider(value: f32, (min, max): (f32, f32)) -> f32 {
    if value.is_finite() {
        ((value - min) / (max - min)).clamp(0.0, 1.0)
    } else {
        0.5
    }
}

/// Convert a normalised slider position `0.0..=1.0` to a quantized factor in `(min, max)`.
pub fn from_slider(v: f32, (min, max): (f32, f32)) -> f32 {
    if v.is_finite() {
        clamp_factor(min + (max - min) * v.clamp(0.0, 1.0), (min, max), 1.0)
    } else {
        1.0
    }
}

/// A mass-1 spring. `omega` is the undamped angular frequency in rad/s, `zeta` the damping ratio.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Spring {
    pub omega: f32,
    pub zeta: f32,
}

impl Spring {
    pub fn new(omega: f32, zeta: f32) -> Self {
        Self { omega: clamp_finite(omega, OMEGA_RANGE, 15.0), zeta: clamp_finite(zeta, ZETA_RANGE, 1.0) }
    }

    /// What Windows calls the period of a spring animation. Despite the name it is not the time of
    /// one oscillation but the inverse of the angular frequency (measured, not documented).
    pub fn period(&self) -> Duration {
        let w = clamp_finite(self.omega, OMEGA_RANGE, 15.0);
        Duration::from_secs_f32(1.0 / w)
    }

    /// Position and velocity `t` seconds after starting at `x0` with velocity `v0`.
    pub fn sample(&self, x0: f32, v0: f32, target: f32, t: f32) -> (f32, f32) {
        if !x0.is_finite() || !v0.is_finite() || !target.is_finite() {
            return (if target.is_finite() { target } else { 0.0 }, 0.0);
        }
        if t.is_nan() || t <= 0.0 {
            return (x0, v0);
        }
        if t.is_infinite() {
            return (target, 0.0);
        }
        let w = clamp_finite(self.omega, OMEGA_RANGE, 15.0);
        let z = clamp_finite(self.zeta, ZETA_RANGE, 1.0);
        let d = x0 - target;
        if d.abs() <= 1e-7 && v0.abs() <= 1e-7 {
            return (target, 0.0);
        }
        if t >= Self::settle_for(w, z, ENV_CUTOFF) {
            return (target, 0.0);
        }
        let critical = |w: f32, d: f32, v0: f32, t: f32| {
            let c = v0 + w * d;
            let e = (-w * t).exp();
            let p = d + c * t;
            (target + p * e, (c - w * p) * e)
        };
        if (z - 1.0).abs() < CRIT_EPS {
            return critical(w, d, v0, t);
        }
        if z < 1.0 {
            let wd = w * (1.0 - z * z).max(1e-6).sqrt();
            let e = (-z * w * t).exp();
            let b = (v0 + z * w * d) / wd;
            let (s, c) = (wd * t).sin_cos();
            let x = e * (d * c + b * s);
            let v = -z * w * x + e * wd * (b * c - d * s);
            return (target + x, v);
        }
        let q = w * (z * z - 1.0).max(0.0).sqrt();
        let (r1, r2) = (-z * w + q, -z * w - q);
        let denom = r2 - r1;
        if denom.abs() < 1e-6 {
            return critical(w, d, v0, t);
        }
        let c2 = (v0 - r1 * d) / denom;
        let c1 = d - c2;
        let (e1, e2) = ((r1 * t).exp(), (r2 * t).exp());
        (target + c1 * e1 + c2 * e2, c1 * r1 * e1 + c2 * r2 * e2)
    }

    fn settle_for(w: f32, z: f32, eps: f32) -> f32 {
        let eps = clamp_finite(eps, (1e-7, 0.5), SETTLE_POS);
        let decay = if z <= 1.0 { z * w } else { w * (z - (z * z - 1.0).max(0.0).sqrt()) };
        -eps.ln() / decay.max(1e-4)
    }

    /// Time until the envelope is within `eps` of the travelled distance.
    pub fn settle(&self, eps: f32) -> f32 {
        let w = clamp_finite(self.omega, OMEGA_RANGE, 15.0);
        let z = clamp_finite(self.zeta, ZETA_RANGE, 1.0);
        Self::settle_for(w, z, eps)
    }

    pub fn overshoot(&self) -> f32 {
        let z = clamp_finite(self.zeta, ZETA_RANGE, 1.0);
        if z >= 1.0 {
            0.0
        } else {
            (-z * std::f32::consts::PI / (1.0 - z * z).max(1e-6).sqrt()).exp()
        }
    }
}

/// A value on a spring. Mirrors what the compositor runs, so a new target can start
/// from the exact position and velocity on screen.
#[derive(Clone, Copy, Debug)]
pub struct Animated {
    pub spring: Spring,
    from: f32,
    velocity: f32,
    target: f32,
    start: Instant,
    instant: bool,
}

impl Animated {
    pub fn new(value: f32) -> Self {
        let v = if value.is_finite() { value } else { 0.0 };
        Self { spring: Spring::new(15.0, 1.0), from: v, velocity: 0.0, target: v, start: Instant::now(), instant: true }
    }
    pub fn target(&self) -> f32 {
        self.target
    }
    pub fn at(&self, now: Instant) -> (f32, f32) {
        if self.instant {
            return (self.target, 0.0);
        }
        let t = now.saturating_duration_since(self.start).as_secs_f32();
        if t >= self.spring.settle(SETTLE_POS) {
            return (self.target, 0.0);
        }
        let (x, v) = self.spring.sample(self.from, self.velocity, self.target, t);
        if (x - self.target).abs() <= SETTLE_POS && v.abs() <= SETTLE_VEL {
            (self.target, 0.0)
        } else {
            (x, v)
        }
    }
    pub fn value(&self, now: Instant) -> f32 {
        self.at(now).0
    }
    pub fn settled(&self, now: Instant) -> bool {
        if self.instant {
            return true;
        }
        let t = now.saturating_duration_since(self.start).as_secs_f32();
        if t >= self.spring.settle(SETTLE_POS) {
            return true;
        }
        let (x, v) = self.spring.sample(self.from, self.velocity, self.target, t);
        (x - self.target).abs() <= SETTLE_POS && v.abs() <= SETTLE_VEL
    }
    pub fn set(&mut self, value: f32) {
        let v = if value.is_finite() { value } else { self.target };
        *self = Self { target: v, from: v, velocity: 0.0, instant: true, ..*self };
    }
    /// Head for `target`, keeping position and velocity. Returns the starting velocity.
    pub fn go(&mut self, now: Instant, target: f32, spring: Option<Spring>) -> f32 {
        let target = if target.is_finite() { target } else { self.target };
        let Some(spring) = spring else {
            self.set(target);
            return 0.0;
        };
        let (x, v) = self.at(now);
        let instant = (x - target).abs() <= SETTLE_POS && v.abs() <= SETTLE_VEL;
        let (from, velocity) = if instant { (target, 0.0) } else { (x, v) };
        *self = Self { spring, from, velocity, target, start: now, instant };
        velocity
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Style {
    #[default]
    Springy,
    Calm,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Speed {
    Relaxed,
    #[default]
    Normal,
    Snappy,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Preset {
    /// Balanced organic motion matching the default Tusky feel.
    #[default]
    Fluid,
    /// Fast, crisp settle with restrained overshoot.
    Snappy,
    /// Expressive underdamped rebound.
    Elastic,
    /// Weighted, unhurried glide.
    Cinematic,
    /// Critically damped, zero bounce, tight fades, no hops or flights.
    Minimal,
}

impl Preset {
    /// `(omega_mul, zeta_mul, time_mul, allow_playful)`.
    fn tune(self) -> (f32, f32, f32, bool) {
        match self {
            Preset::Fluid => (1.0, 1.0, 1.0, true),
            Preset::Snappy => (1.45, 1.0, 0.72, true),
            Preset::Elastic => (1.08, 0.68, 1.05, true),
            Preset::Cinematic => (0.74, 1.06, 1.38, true),
            Preset::Minimal => (1.45, 1.0, 0.62, false),
        }
    }
}

/// Every duration and spring in the shell comes from here.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Motion {
    pub style: Style,
    pub speed: Speed,
    pub preset: Preset,
    /// Frequency multiplier in `STIFFNESS_RANGE` (`1.0` = neutral).
    pub stiffness: f32,
    /// Damping ratio multiplier in `DAMPING_RANGE` (`1.0` = neutral).
    pub damping: f32,
    /// Speed multiplier in `SPEED_RANGE` (`1.0` = neutral).
    pub speed_scale: f32,
    /// Windows' "Animation effects" is off: everything arrives at once.
    pub reduced: bool,
}

impl Default for Motion {
    fn default() -> Self {
        Self { style: Style::Springy, speed: Speed::Normal, preset: Preset::Fluid, stiffness: 1.0, damping: 1.0, speed_scale: 1.0, reduced: false }
    }
}

impl Motion {
    fn k(&self) -> f32 {
        let base = match self.speed {
            Speed::Relaxed => 0.72,
            Speed::Normal => 1.0,
            Speed::Snappy => 1.4,
        };
        base * clamp_factor(self.speed_scale, SPEED_RANGE, 1.0)
    }
    fn calm_only(&self) -> bool {
        self.style == Style::Calm || self.preset == Preset::Minimal
    }
    fn spring(&self, omega: f32, zeta: f32) -> Option<Spring> {
        if self.reduced {
            return None;
        }
        let (pw, pz, _, _) = self.preset.tune();
        let stf = clamp_factor(self.stiffness, STIFFNESS_RANGE, 1.0);
        let dmp = clamp_factor(self.damping, DAMPING_RANGE, 1.0);
        let w = omega * self.k() * pw * stf;
        let z = zeta * pz * dmp;
        let z = if self.calm_only() { z.max(1.0) } else { z };
        Some(Spring::new(w, z))
    }
    fn time(&self, ms: f32) -> Duration {
        if self.reduced || !ms.is_finite() || ms <= 0.0 {
            Duration::ZERO
        } else {
            let (_, _, pt, _) = self.preset.tune();
            Duration::from_secs_f32((ms * pt / 1000.0 / self.k()).max(0.001))
        }
    }
    /// The pill growing into a panel, an island opening.
    pub fn panel(&self) -> Option<Spring> {
        self.spring(15.0, 0.78)
    }
    /// Shrinking back never overshoots: a bounce on the way out reads as a glitch.
    pub fn retreat(&self) -> Option<Spring> {
        self.spring(19.0, 1.0).map(|s| Spring::new(s.omega, s.zeta.max(1.0)))
    }
    /// Selection rings and dragged things finding their place.
    pub fn follow(&self) -> Option<Spring> {
        self.spring(22.0, 0.82)
    }
    /// A quick, bounded entrance or exit for the cursor's magnification field.
    pub fn hover(&self) -> Option<Spring> {
        self.spring(38.0, 1.0).map(|s| Spring::new(s.omega, s.zeta.clamp(0.95, 1.15)))
    }
    pub fn content_in(&self) -> Duration {
        self.time(150.0)
    }
    pub fn content_out(&self) -> Duration {
        self.time(80.0)
    }
    pub fn popover(&self) -> Duration {
        self.time(140.0)
    }
    /// Coming over the edge of the screen. `near` is 1 at the pointer and falls to 0 far from it:
    /// what is close swings the most, so the bar looks fullest where the pointer is.
    pub fn emerge(&self, near: f32) -> Option<Spring> {
        let near = clamp_finite(near, (0.0, 1.0), 0.0);
        self.spring(23.0 + 4.0 * near, 0.78 - 0.24 * near)
    }
    /// Going back over it.
    pub fn sink(&self) -> Option<Spring> {
        self.spring(24.0, 1.0).map(|s| Spring::new(s.omega, s.zeta.max(1.0)))
    }
    /// When the wave that starts at the pointer gets `far` away from it.
    pub fn wave(&self, far: f32) -> Duration {
        self.time((clamp_finite(far, (0.0, 960.0), 0.0) / 8.0).clamp(0.0, 120.0))
    }
    /// Something small that was let go, or has just appeared.
    pub fn bounce(&self) -> Option<Spring> {
        self.spring(25.0, 0.42)
    }
    /// What hangs on the pointer swings back.
    pub fn swing(&self) -> Option<Spring> {
        self.spring(13.0, 0.5)
    }
    /// One hop of an icon, from the ground to the ground.
    pub fn hop(&self) -> Duration {
        if self.calm_only() || !self.preset.tune().3 {
            Duration::ZERO
        } else {
            self.time(520.0)
        }
    }
    /// Light spreading from a click.
    pub fn bloom(&self) -> Duration {
        self.time(420.0)
    }
    /// A picture on its way across the screen; not at all for those who like it calm.
    pub fn flight(&self) -> Duration {
        if self.calm_only() || !self.preset.tune().3 {
            Duration::ZERO
        } else {
            self.time(560.0)
        }
    }
    /// Hover and press feedback drawn by the app itself.
    pub fn feedback(&self) -> Option<Spring> {
        self.spring(32.0, 1.0)
    }
    /// Amplitude multiplier for icon launch hops (`0.0` disables hop in Calm/Minimal/reduced).
    pub fn hop_gain(&self) -> f32 {
        if self.reduced || self.calm_only() || !self.preset.tune().3 {
            return 0.0;
        }
        let base = match self.preset {
            Preset::Fluid => 1.0,
            Preset::Snappy => 0.85,
            Preset::Elastic => 1.25,
            Preset::Cinematic => 0.9,
            Preset::Minimal => 0.0,
        };
        let stf = clamp_factor(self.stiffness, STIFFNESS_RANGE, 1.0).powf(0.15);
        (base * stf).clamp(0.0, 1.4)
    }
    /// Pressed-icon scale target tuned to the active motion preset.
    pub fn press_scale(&self) -> f32 {
        if self.reduced {
            return 1.0;
        }
        match self.preset {
            Preset::Minimal => 0.90,
            Preset::Cinematic => 0.86,
            Preset::Fluid | Preset::Snappy if self.style == Style::Calm => 0.88,
            Preset::Elastic if self.style != Style::Calm => 0.78,
            _ if self.style == Style::Calm => 0.88,
            _ => 0.82,
        }
    }
    /// Light/dark theme, glass tint, and rim transition duration.
    pub fn theme(&self) -> Duration {
        self.time(220.0)
    }
    /// Initial scale for popping panels, sheets, menus, and tooltips.
    pub fn pop_scale(&self) -> f32 {
        if self.reduced {
            return 1.0;
        }
        match self.preset {
            Preset::Minimal => 0.97,
            Preset::Cinematic => 0.94,
            Preset::Elastic if self.style != Style::Calm => 0.90,
            _ if self.style == Style::Calm => 0.96,
            _ => 0.93,
        }
    }
    /// Spring driving panel/popover pop-in scale.
    pub fn pop_spring(&self) -> Option<Spring> {
        self.spring(21.0, 0.88)
    }
    /// Bounded settle time for auto-hide retreats so compositor slides are not clipped early.
    pub fn hide_settle(&self) -> Duration {
        match self.sink() {
            Some(s) => Duration::from_secs_f32(s.settle(0.02).clamp(0.05, 0.9)),
            None => Duration::ZERO,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn arrives_and_overshoots_as_configured() {
        let s = Spring::new(15.0, 0.7);
        let peak = (0..2000).map(|i| s.sample(0.0, 0.0, 1.0, i as f32 / 1000.0).0).fold(0.0, f32::max);
        assert!((peak - 1.0 - s.overshoot()).abs() < 1e-3);
        assert!((s.sample(0.0, 0.0, 1.0, 3.0).0 - 1.0).abs() < 1e-4);
    }

    #[test]
    fn velocity_is_the_derivative() {
        for z in [0.5, 0.8, 1.0, 1.0015, 1.6] {
            let s = Spring::new(12.0, z);
            let h = 1e-3;
            for t in [0.05f32, 0.2, 0.5] {
                let d = (s.sample(3.0, -4.0, 8.0, t + h).0 - s.sample(3.0, -4.0, 8.0, t - h).0) / (2.0 * h);
                assert!((d - s.sample(3.0, -4.0, 8.0, t).1).abs() < 0.05, "zeta {z} t {t}");
            }
        }
    }

    #[test]
    fn interrupting_does_not_jump() {
        let t0 = Instant::now();
        let mut a = Animated::new(0.0);
        a.go(t0, 100.0, Some(Spring::new(15.0, 0.75)));
        let mid = t0 + Duration::from_millis(90);
        let (x, v) = a.at(mid);
        a.go(mid, 20.0, Some(Spring::new(19.0, 1.0)));
        let (x2, v2) = a.at(mid);
        assert!((x - x2).abs() < 1e-3 && (v - v2).abs() < 1e-2 && v > 0.0);
    }

    #[test]
    fn reduced_motion_is_instant() {
        for preset in [Preset::Fluid, Preset::Snappy, Preset::Elastic, Preset::Cinematic, Preset::Minimal] {
            let m = Motion { preset, stiffness: 2.0, damping: 0.4, speed_scale: 0.5, reduced: true, ..Default::default() };
            assert!(m.panel().is_none() && m.content_in().is_zero() && m.hop().is_zero() && m.flight().is_zero());
            let mut a = Animated::new(0.0);
            a.go(Instant::now(), 5.0, m.panel());
            assert_eq!(a.value(Instant::now()), 5.0);
        }
    }

    #[test]
    fn the_wave_starts_at_the_pointer() {
        let m = Motion::default();
        assert!(m.wave(0.0).is_zero() && m.wave(-5.0).is_zero());
        assert!(m.wave(100.0) < m.wave(300.0) && m.wave(1e6) <= Duration::from_millis(121));
        assert!(m.emerge(1.0).unwrap().overshoot() > m.emerge(0.0).unwrap().overshoot());
    }

    #[test]
    fn calm_and_minimal_never_overshoot() {
        for m in
            [Motion { style: Style::Calm, preset: Preset::Elastic, damping: 0.4, ..Default::default() }, Motion { style: Style::Springy, preset: Preset::Minimal, damping: 0.4, ..Default::default() }]
        {
            assert_eq!(m.panel().unwrap().overshoot(), 0.0);
            assert_eq!(m.emerge(1.0).unwrap().overshoot(), 0.0);
            assert!(m.hop().is_zero() && m.flight().is_zero());
        }
    }

    #[test]
    fn presets_have_distinct_dynamics_and_bounds() {
        let fluid = Motion { preset: Preset::Fluid, ..Default::default() };
        let snappy = Motion { preset: Preset::Snappy, ..Default::default() };
        let elastic = Motion { preset: Preset::Elastic, ..Default::default() };
        let cinematic = Motion { preset: Preset::Cinematic, ..Default::default() };
        let minimal = Motion { preset: Preset::Minimal, ..Default::default() };

        assert!(elastic.panel().unwrap().overshoot() > fluid.panel().unwrap().overshoot());
        assert!(snappy.panel().unwrap().settle(0.001) < fluid.panel().unwrap().settle(0.001));
        assert!(cinematic.panel().unwrap().settle(0.001) > fluid.panel().unwrap().settle(0.001));
        assert_eq!(minimal.panel().unwrap().overshoot(), 0.0);
        // Retreat and sink never overshoot even under Elastic with lowest damping.
        let wild = Motion { preset: Preset::Elastic, damping: 0.4, ..Default::default() };
        assert_eq!(wild.retreat().unwrap().overshoot(), 0.0);
        assert_eq!(wild.sink().unwrap().overshoot(), 0.0);
    }

    #[test]
    fn hover_engages_quickly_and_keeps_velocity_on_reversal() {
        for preset in [Preset::Fluid, Preset::Snappy, Preset::Elastic, Preset::Cinematic, Preset::Minimal] {
            let m = Motion { preset, ..Default::default() };
            let spring = m.hover().unwrap();
            assert!(spring.overshoot() < 0.001);
            assert!(spring.sample(0.0, 0.0, 1.0, 0.2).0 > 0.9);
            let now = Instant::now();
            let mut strength = Animated::new(0.0);
            strength.go(now, 1.0, m.hover());
            let turn = now + Duration::from_millis(35);
            let before = strength.at(turn);
            strength.go(turn, 0.0, m.hover());
            assert_eq!(strength.at(turn), before);
            assert!(Motion { reduced: true, ..m }.hover().is_none());
        }
    }

    #[test]
    fn numerical_stability_and_settling_guard_bad_inputs() {
        let s = Spring::new(f32::NAN, -99.0);
        assert!(s.omega.is_finite() && s.zeta >= ZETA_RANGE.0);
        assert!(s.period().as_secs_f32().is_finite() && s.period().as_secs_f32() > 0.0);
        let (x, v) = s.sample(0.0, 0.0, 10.0, f32::INFINITY);
        assert_eq!((x, v), (10.0, 0.0));
        let (x, v) = s.sample(f32::NAN, 1.0, 5.0, 0.1);
        assert_eq!((x, v), (5.0, 0.0));
        let (x, v) = s.sample(0.0, 0.0, 1.0, 1e6);
        assert_eq!((x, v), (1.0, 0.0));
        assert!(Spring::new(15.0, 1.000_5).sample(0.0, 0.0, 1.0, 0.2).0.is_finite());

        let m = Motion { stiffness: f32::INFINITY, damping: f32::NAN, speed_scale: -5.0, ..Default::default() };
        let sp = m.panel().unwrap();
        assert!(sp.omega.is_finite() && sp.zeta.is_finite());
        assert_eq!(clamp_factor(1.23, STIFFNESS_RANGE, 1.0), 1.25);
        assert_eq!(from_slider(to_slider(1.35, DAMPING_RANGE), DAMPING_RANGE), 1.35);

        // Residual check settles cleanly before long overdamped tail finishes.
        let mut a = Animated::new(0.0);
        let t0 = Instant::now();
        a.go(t0, 1.0, Some(Spring::new(20.0, 1.0)));
        assert!(!a.settled(t0 + Duration::from_millis(50)));
        assert!(a.settled(t0 + Duration::from_secs(2)));
        assert_eq!(a.at(t0 + Duration::from_secs(2)), (1.0, 0.0));
    }

    #[test]
    fn dock_helpers_match_presets_and_reduced_motion() {
        let fluid = Motion { preset: Preset::Fluid, ..Default::default() };
        let elastic = Motion { preset: Preset::Elastic, ..Default::default() };
        let snappy = Motion { preset: Preset::Snappy, ..Default::default() };
        let cinematic = Motion { preset: Preset::Cinematic, ..Default::default() };
        let minimal = Motion { preset: Preset::Minimal, ..Default::default() };
        let reduced = Motion { preset: Preset::Elastic, reduced: true, ..Default::default() };

        assert!(elastic.hop_gain() > fluid.hop_gain() && fluid.hop_gain() > snappy.hop_gain());
        assert_eq!(minimal.hop_gain(), 0.0);
        assert_eq!(reduced.hop_gain(), 0.0);
        assert!(elastic.press_scale() < fluid.press_scale() && fluid.press_scale() < minimal.press_scale());
        assert_eq!(reduced.press_scale(), 1.0);
        assert!(cinematic.hide_settle() > fluid.hide_settle() && fluid.hide_settle() > snappy.hide_settle());
        assert!(reduced.hide_settle().is_zero());
    }

    #[test]
    fn glass_and_theme_helpers_match_presets_and_reduced_motion() {
        let m = |preset| Motion { preset, ..Motion::default() };
        assert!(m(Preset::Minimal).theme() < m(Preset::Snappy).theme());
        assert!(m(Preset::Snappy).theme() < m(Preset::Fluid).theme());
        assert!(m(Preset::Fluid).theme() < m(Preset::Cinematic).theme());
        assert!(m(Preset::Elastic).pop_scale() < m(Preset::Fluid).pop_scale());
        assert!(m(Preset::Minimal).pop_scale() > m(Preset::Fluid).pop_scale());
        assert!(m(Preset::Elastic).pop_spring().unwrap().zeta < m(Preset::Fluid).pop_spring().unwrap().zeta);
        assert!(m(Preset::Minimal).pop_spring().unwrap().zeta >= 1.0);
        assert_eq!(Motion { style: Style::Calm, ..m(Preset::Elastic) }.pop_scale(), 0.96);
        let r = Motion { reduced: true, ..m(Preset::Elastic) };
        assert_eq!(r.theme(), Duration::ZERO);
        assert_eq!(r.pop_scale(), 1.0);
        assert_eq!(r.pop_spring(), None);
    }
}
