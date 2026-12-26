//! Where the islands of one screen go.
use crate::state::State;
use crate::ui::Ctx;
use crate::views::bar;
use smooth_compose::painter::Shared;
use smooth_core::config::{Edge, Island, Zone};
use smooth_core::layout::{fit_apps, grow, grow_zoned, zoned_row, BarMetrics, Item, Placed, DEFAULT_EDGE_MARGIN};
use smooth_core::{rect, Rect};
use std::cmp::{Ordering, Reverse};

pub const MARGIN: f32 = DEFAULT_EDGE_MARGIN;

/// Derived dimensions for the current bar settings, shared across drawing, hit testing,
/// auto-hide, and reserved taskbar space.
pub fn metrics(st: &State) -> BarMetrics {
    let b = &st.cfg.bar;
    BarMetrics::with_spacing(b.icon_size, b.island_gap, b.edge_margin, b.icon_spacing, b.padding)
}

/// Islands currently eligible to appear on the bar, respecting `split_status` and live sensors.
pub fn active(st: &State) -> Vec<Island> {
    let split = st.cfg.bar.split_status;
    st.cfg
        .bar
        .order
        .iter()
        .copied()
        .filter(|i| if split { *i != Island::Status && (*i != Island::Battery || st.battery.is_some()) && (*i != Island::Weather || st.weather.is_some()) } else { !i.is_split_status() })
        .collect()
}

/// Which active island hosts microphone/camera privacy indicators.
pub fn privacy_owner(st: &State) -> Option<Island> {
    if !st.cfg.bar.split_status {
        return Some(Island::Status);
    }
    let act = active(st);
    [Island::Connection, Island::Volume, Island::Battery, Island::Clock].into_iter().find(|i| act.contains(i))
}

/// Which island Quick Settings grows out of or anchors to.
pub fn quick_anchor(st: &State) -> Island {
    privacy_owner(st).unwrap_or(Island::Pill)
}

/// Which island Weather anchors to.
pub fn weather_anchor(st: &State) -> Island {
    let act = active(st);
    if act.contains(&Island::Weather) {
        Island::Weather
    } else if act.contains(&Island::Status) {
        Island::Status
    } else {
        Island::Pill
    }
}

/// Overflow priority: telemetry/extra widgets drop first, then weather, then core status icons.
fn drop_tier(i: Island) -> u8 {
    match i {
        Island::Weather => 1,
        Island::Battery | Island::Volume | Island::Connection => 2,
        _ => 0,
    }
}

/// Places in units of the interface, on a screen of `w`×`h` such units. Fills in `ctx.apps`.
/// `grown`: an island that has turned into a panel of that size; the others make room for it.
pub fn islands(st: &State, sh: &Shared, ctx: &mut Ctx, grown: Option<(Island, (f32, f32))>) -> Vec<(Island, Rect)> {
    let m = metrics(st);
    let order = &st.cfg.bar.order;
    let mid = order.iter().position(|i| *i == Island::Pill).unwrap_or(0);
    let mut items: Vec<_> = active(st).into_iter().map(|i| Item { kind: i, w: if i == Island::Apps { 0.0 } else { bar::size(st, sh, *ctx, i).0 } }).collect();
    // The apps take what the others leave.
    let n = st.tasks.len();
    loop {
        let others: f32 = items.iter().filter(|i| i.kind != Island::Apps).map(|i| i.w + m.gap).sum();
        let (least, room) = (10.0 + m.slot, ctx.w - m.margin * 2.0 - others);
        ctx.apps = fit_apps(n, m.slot, least, room);
        if ctx.apps >= n.min(4) && room >= least {
            break;
        }
        // Too tight: drop telemetry widgets before weather and core status icons, furthest from the pill first.
        let far = |i: &Item<Island>| order.iter().position(|o| *o == i.kind).unwrap_or(mid).abs_diff(mid);
        let Some(out) = items.iter().filter(|i| !i.kind.fixed()).min_by_key(|i| (drop_tier(i.kind), Reverse(far(i)))).map(|i| i.kind) else { break };
        items.retain(|i| i.kind != out);
    }
    for i in items.iter_mut().filter(|i| i.kind == Island::Apps) {
        i.w = bar::size(st, sh, *ctx, Island::Apps).0;
    }
    let (mut left, mut center, mut right) = (vec![], vec![], vec![]);
    for i in items {
        match st.cfg.bar.zone(i.kind) {
            Zone::Left => left.push(i),
            Zone::Center => center.push(i),
            Zone::Right => right.push(i),
        }
    }
    let all_center = left.is_empty() && right.is_empty();
    let mut placed = zoned_row(&left, &center, &right, ctx.w, m.gap, m.margin);
    if let Some((i, s)) = grown {
        if all_center {
            // A panel stays over its island, and one from the side opens away from the pill.
            let at = order.iter().position(|o| *o == i).unwrap_or(mid);
            let hold = match at.cmp(&mid) {
                Ordering::Less => 1.0,
                Ordering::Equal => 0.5,
                Ordering::Greater => 0.0,
            };
            placed = grow(&placed, i, s.0, hold, ctx.w, m.gap, m.margin);
        } else {
            placed = grow_zoned(&placed, |k| st.cfg.bar.zone(k), i, s.0, ctx.w, m.gap, m.margin);
        }
    }
    let bottom = st.cfg.bar.edge == Edge::Bottom;
    let line = if bottom { ctx.h - m.margin - m.pill_h / 2.0 } else { m.margin + m.pill_h / 2.0 };
    let place = |p: Placed<Island>| {
        let rest = if p.kind == Island::Pill { m.pill_h } else { m.bar_h };
        let h = match grown {
            Some((i, s)) if i == p.kind => s.1,
            _ if p.kind == Island::Pill => bar::size(st, sh, *ctx, Island::Pill).1,
            _ => m.bar_h,
        };
        // Panels grow away from the edge.
        (p.kind, rect(p.x, if bottom { line + rest / 2.0 - h } else { line - rest / 2.0 }, p.w, h))
    };
    placed.into_iter().map(place).collect()
}

/// A panel of size `s` that floats next to `from`, away from the edge.
pub fn above(st: &State, ctx: Ctx, from: Rect, s: (f32, f32), gap: f32) -> Rect {
    let m = metrics(st);
    let x = (from.cx() - s.0 / 2.0).clamp(MARGIN, (ctx.w - s.0 - MARGIN).max(MARGIN));
    let bottom = ctx.h - m.margin - m.pill_h;
    let y = if st.cfg.bar.edge == Edge::Bottom { from.y.min(bottom + 3.0) - gap - s.1 } else { from.bottom().max(m.margin + m.pill_h - 3.0) + gap };
    rect(x, y.clamp(MARGIN, (ctx.h - s.1 - MARGIN).max(MARGIN)), s.0, s.1)
}
/// A menu at a point: beside the pointer, or next to the bar, never off the screen.
pub fn at(st: &State, ctx: Ctx, x: f32, y: f32, s: (f32, f32)) -> Rect {
    let m = metrics(st);
    let bottom = st.cfg.bar.edge == Edge::Bottom;
    if if bottom { y > ctx.h - m.strip } else { y < m.strip } {
        return above(st, ctx, rect(x, if bottom { ctx.h - m.strip } else { m.strip }, 0.0, 0.0), s, 4.0);
    }
    let top = if y + s.1 > ctx.h - MARGIN { y - s.1 } else { y };
    rect(x.clamp(MARGIN, (ctx.w - s.0 - MARGIN).max(MARGIN)), top.clamp(MARGIN, (ctx.h - s.1 - MARGIN).max(MARGIN)), s.0, s.1)
}
pub fn middle(ctx: Ctx, s: (f32, f32)) -> Rect {
    rect(((ctx.w - s.0) / 2.0).round(), ((ctx.h - s.1) / 2.0 - 12.0).max(MARGIN).round(), s.0, s.1)
}

#[cfg(test)]
mod tests {
    use super::*;
    use smooth_compose::Gfx;
    fn screen(w: f32, h: f32) -> (Ctx, State) {
        let look = smooth_platform::util::SystemLook { dark: true, transparency: true, animations: true, h24: true, polish: false };
        (Ctx { apps: 0, monitor: 0, w, h }, State::new(Default::default(), look))
    }
    fn shared() -> Shared {
        Gfx::fonts().unwrap()
    }
    #[test]
    fn neighbours_make_room_for_an_open_panel() {
        let sh = shared();
        for (w, h) in [(1920.0, 1080.0), (2560.0, 1440.0), (1366.0, 768.0), (1080.0, 1920.0)] {
            for grown in [None, Some((Island::Pill, (456.0, 700.0))), Some((Island::Status, (384.0, 500.0)))] {
                let (mut ctx, st) = screen(w, h);
                let v = islands(&st, &sh, &mut ctx, grown);
                assert!(v.iter().any(|i| i.0 == Island::Pill));
                if let Some((i, s)) = grown {
                    let r = v.iter().find(|x| x.0 == i).unwrap().1;
                    assert_eq!((r.w, r.h), s);
                }
                for (i, r) in &v {
                    assert!(r.x >= 0.0 && r.right() <= w && r.y >= 0.0 && r.bottom() <= h, "{i:?} {r:?} on {w}x{h}");
                }
            }
        }
    }
    #[test]
    fn a_full_bar_gives_up_widgets_before_apps() {
        let sh = shared();
        let mut st = screen(0.0, 0.0).1;
        st.cfg.bar.order = Island::ALL.to_vec();
        for w in [1920.0, 1366.0, 1080.0, 800.0] {
            let mut ctx = screen(w, 900.0).0;
            let v = islands(&st, &sh, &mut ctx, None);
            for must in [Island::Pill, Island::Status, Island::Apps] {
                assert!(v.iter().any(|i| i.0 == must), "{must:?} on {w}");
            }
            let (first, last) = (v[0].1, v[v.len() - 1].1);
            assert!(first.x >= MARGIN && (first.x - (w - last.right())).abs() <= 1.0, "{first:?} {last:?} on {w}");
        }
    }
    #[test]
    fn panels_and_menus_stay_on_the_screen() {
        let (ctx, st) = screen(1366.0, 768.0);
        for x in [0.0, 700.0, 1366.0] {
            let r = above(&st, ctx, rect(x, 720.0, 40.0, 40.0), (400.0, 600.0), 10.0);
            assert!(r.x >= MARGIN && r.right() <= ctx.w - MARGIN && r.y >= MARGIN && r.bottom() < 720.0);
            let r = at(&st, ctx, x, 767.0, (200.0, 300.0));
            assert!(r.x >= MARGIN && r.right() <= ctx.w - MARGIN && r.bottom() <= ctx.h);
        }
    }
    #[test]
    fn custom_bar_metrics_sync_edges_gaps_panels_and_scaling() {
        let sh = shared();
        for edge in [Edge::Bottom, Edge::Top] {
            for (icon, gap, margin) in [(18.0, 0.0, 0.0), (26.0, 8.0, 8.0), (38.0, 24.0, 24.0)] {
                let (mut ctx, mut st) = screen(1920.0, 1080.0);
                st.cfg.bar.edge = edge;
                st.cfg.bar.icon_size = icon;
                st.cfg.bar.island_gap = gap;
                st.cfg.bar.edge_margin = margin;
                let m = metrics(&st);
                let placed = islands(&st, &sh, &mut ctx, None);
                assert!(placed.len() >= 3);
                // Adjacent islands respect the configured gap.
                for w in placed.windows(2) {
                    assert!((w[1].1.x - w[0].1.right() - m.gap).abs() < 1e-3, "{w:?} gap={gap}");
                }
                let pill = placed.iter().find(|p| p.0 == Island::Pill).unwrap().1;
                let status = placed.iter().find(|p| p.0 == Island::Status).unwrap().1;
                assert_eq!((pill.h, status.h), (m.pill_h, m.bar_h));
                // Distance to the bar edge and the floating panel clearance match both top and bottom placement.
                let pop = above(&st, ctx, status, (300.0, 200.0), 10.0);
                let menu = at(&st, ctx, 500.0, if edge == Edge::Bottom { ctx.h - 1.0 } else { 1.0 }, (200.0, 160.0));
                if edge == Edge::Bottom {
                    assert!((ctx.h - pill.bottom() - m.margin).abs() < 1e-3);
                    assert!(pop.bottom() <= status.y - 10.0 + 1e-3);
                    assert!(menu.bottom() <= ctx.h - m.strip + 1e-3);
                } else {
                    assert!((pill.y - m.margin).abs() < 1e-3);
                    assert!(pop.y >= status.bottom() + 10.0 - 1e-3);
                    assert!(menu.y >= m.strip - 1e-3);
                }
                // Scaled reserved strip always encloses the scaled pill across monitor DPIs.
                for scale in [1.0f32, 1.25, 1.5, 2.0] {
                    let pill_edge = (m.reach * scale).round() as i32;
                    let strip_px = (m.strip * scale).round() as i32;
                    assert!(strip_px > pill_edge, "scale={scale} strip={strip_px} reach={pill_edge}");
                }
            }
        }
        // Large icon size and island gap still drop outer widgets before apps on narrow displays.
        let (mut ctx, mut st) = screen(800.0, 900.0);
        st.cfg.bar.order = Island::ALL.to_vec();
        st.cfg.bar.icon_size = 38.0;
        st.cfg.bar.island_gap = 24.0;
        st.cfg.bar.edge_margin = 24.0;
        let placed = islands(&st, &sh, &mut ctx, None);
        for must in [Island::Pill, Island::Status, Island::Apps] {
            assert!(placed.iter().any(|i| i.0 == must));
        }
        assert!(placed[0].1.x >= MARGIN && placed.last().unwrap().1.right() <= ctx.w - MARGIN);
    }
    #[test]
    fn split_status_filters_missing_sensors_routes_privacy_and_drops_by_tier() {
        let sh = shared();
        let (mut ctx, mut st) = screen(1920.0, 1080.0);
        smooth_core::presets::ALL[3].apply(&mut st.cfg); // Top Split
        assert!(!active(&st).contains(&Island::Status));
        assert!(!active(&st).contains(&Island::Battery));
        assert!(!active(&st).contains(&Island::Weather));
        assert_eq!(privacy_owner(&st), Some(Island::Connection));
        assert_eq!(quick_anchor(&st), Island::Connection);

        // Hiding Connection falls back to Volume, then Clock.
        st.cfg.bar.order.retain(|i| *i != Island::Connection);
        assert_eq!(privacy_owner(&st), Some(Island::Volume));
        st.cfg.bar.order.retain(|i| *i != Island::Volume);
        assert_eq!(privacy_owner(&st), Some(Island::Clock));
        assert_eq!(quick_anchor(&st), Island::Clock);

        // Developer Telemetry overflow drops telemetry before Weather and Weather before Battery/Volume/Connection.
        smooth_core::presets::ALL[5].apply(&mut st.cfg); // dev-telemetry
        st.battery = Some(smooth_platform::power::Battery { percent: 80, charging: false, plugged: false, saver: false, minutes: None });
        st.weather = Some(smooth_core::feeds::Weather { temp: 20.0, feels: 20.0, wind: 0.0, humidity: 50.0, sky: smooth_core::feeds::Sky::Clear, day: true, hours: vec![], days: vec![] });
        st.cfg.bar.order.insert(st.cfg.bar.order.len() - 1, Island::Weather);
        ctx.w = 620.0;
        let placed = islands(&st, &sh, &mut ctx, None);
        let kinds: Vec<_> = placed.iter().map(|p| p.0).collect();
        for must in [Island::Pill, Island::Apps, Island::Clock] {
            assert!(kinds.contains(&must), "{must:?} missing in {kinds:?}");
        }
        assert!(kinds.contains(&Island::Connection) || kinds.contains(&Island::Battery));
        assert!(!kinds.contains(&Island::Cpu) || kinds.contains(&Island::Weather));
        assert!(placed.windows(2).all(|w| w[1].1.x >= w[0].1.right() + metrics(&st).gap - 1e-3), "{placed:?}");

        // Top and bottom zoned presets keep edge margin and scaled reserved strip synced.
        for preset in [smooth_core::presets::ALL[1], smooth_core::presets::ALL[2], smooth_core::presets::ALL[3]] {
            let (mut ctx, mut st) = screen(1920.0, 1080.0);
            preset.apply(&mut st.cfg);
            let m = metrics(&st);
            let placed = islands(&st, &sh, &mut ctx, None);
            let pill = placed.iter().find(|p| p.0 == Island::Pill).unwrap().1;
            let clock = placed.iter().find(|p| p.0 == Island::Clock).unwrap().1;
            if st.cfg.bar.edge == Edge::Bottom {
                assert!((ctx.h - pill.bottom() - m.margin).abs() < 1e-3);
                assert!((clock.cy() - pill.cy()).abs() < 1e-3);
            } else {
                assert!((pill.y - m.margin).abs() < 1e-3);
                assert!((clock.cy() - pill.cy()).abs() < 1e-3);
            }
            assert!(placed.first().unwrap().1.x >= m.margin - 1e-3);
            assert!(placed.last().unwrap().1.right() <= ctx.w - m.margin + 1e-3);
            for scale in [1.0f32, 1.25, 1.5, 2.0] {
                assert!((m.strip * scale).round() as i32 > (m.reach * scale).round() as i32);
            }
        }
    }
}
