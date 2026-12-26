//! Where the islands go: side by side, the whole row in the middle of the screen.

use crate::{rect, Rect};

pub const DEFAULT_ICON_SIZE: f32 = 26.0;
pub const DEFAULT_ISLAND_GAP: f32 = 8.0;
pub const DEFAULT_EDGE_MARGIN: f32 = 8.0;

pub const ICON_SIZE_RANGE: (f32, f32) = (18.0, 38.0);
pub const ISLAND_GAP_RANGE: (f32, f32) = (0.0, 24.0);
pub const EDGE_MARGIN_RANGE: (f32, f32) = (0.0, 24.0);

pub const BASE_BAR_H: f32 = 40.0;
pub const PILL_EXTRA_H: f32 = 6.0;
pub const ICON_SLOT_PAD: f32 = 16.0;
pub const ICON_BAR_PAD: f32 = 14.0;
pub const STRIP_PAD: f32 = 4.0;
pub const MIN_REVEAL_REACH: f32 = 80.0;
pub const REVEAL_PAD: f32 = 26.0;
pub const MIN_HIDE_TRAVEL: f32 = 76.0;
pub const HIDE_PAD: f32 = 22.0;

/// Derived bar dimensions in interface units, shared by drawing, hit testing,
/// auto-hide, and reserved taskbar space.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BarMetrics {
    pub icon: f32,
    pub slot: f32,
    pub bar_h: f32,
    pub pill_h: f32,
    pub gap: f32,
    pub margin: f32,
    /// Height from the screen edge to the inner edge of the pill.
    pub reach: f32,
    /// Height kept free for the bar along the screen edge.
    pub strip: f32,
    /// Pointer distance from the screen edge that keeps a revealed bar open.
    pub reveal_reach: f32,
    /// Vertical distance hidden islands travel past the screen edge.
    pub hide_travel: f32,
    /// Clearance between an app tooltip and its spot so magnified icons stay visible.
    pub app_tip_gap: f32,
}

impl BarMetrics {
    pub fn new(icon_size: f32, island_gap: f32, edge_margin: f32) -> Self {
        Self::with_spacing(icon_size, island_gap, edge_margin, ICON_SLOT_PAD, ICON_BAR_PAD)
    }

    pub fn with_spacing(icon_size: f32, island_gap: f32, edge_margin: f32, icon_spacing: f32, padding: f32) -> Self {
        let icon = clamp_step(icon_size, ICON_SIZE_RANGE, DEFAULT_ICON_SIZE);
        let gap = clamp_step(island_gap, ISLAND_GAP_RANGE, DEFAULT_ISLAND_GAP);
        let margin = clamp_step(edge_margin, EDGE_MARGIN_RANGE, DEFAULT_EDGE_MARGIN);
        let bar_h = icon.max(BASE_BAR_H - ICON_BAR_PAD) + padding;
        let pill_h = bar_h + PILL_EXTRA_H;
        let reach = pill_h + margin;
        Self {
            icon,
            slot: icon + icon_spacing,
            bar_h,
            pill_h,
            gap,
            margin,
            reach,
            strip: reach + STRIP_PAD,
            reveal_reach: MIN_REVEAL_REACH.max(reach + REVEAL_PAD),
            hide_travel: MIN_HIDE_TRAVEL.max(reach + HIDE_PAD),
            app_tip_gap: 9.0 + (icon * 0.4).round().max(10.0),
        }
    }
}

/// Clamp and round a bar dimension to whole interface units; non-finite values fall back.
pub fn clamp_step(value: f32, (min, max): (f32, f32), default: f32) -> f32 {
    if value.is_finite() {
        value.round().clamp(min, max)
    } else {
        default
    }
}

/// Normalise a value inside `(min, max)` to `0.0..=1.0` for a slider.
pub fn to_slider(value: f32, (min, max): (f32, f32)) -> f32 {
    ((value - min) / (max - min)).clamp(0.0, 1.0)
}

/// Convert a normalised slider position `0.0..=1.0` to a whole value in `(min, max)`.
pub fn from_slider(v: f32, (min, max): (f32, f32)) -> f32 {
    if v.is_finite() {
        (min + (max - min) * v.clamp(0.0, 1.0)).round()
    } else {
        min
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Item<K> {
    pub kind: K,
    pub w: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Placed<K> {
    pub kind: K,
    pub x: f32,
    pub w: f32,
}

/// A row of islands, centred as a whole.
pub fn row<K: Copy>(items: &[Item<K>], width: f32, gap: f32) -> Vec<Placed<K>> {
    let total = items.iter().map(|i| i.w + gap).sum::<f32>() - gap;
    let mut x = ((width - total) / 2.0).round();
    let mut out = Vec::with_capacity(items.len());
    for i in items {
        out.push(Placed { kind: i.kind, x, w: i.w });
        x += i.w + gap;
    }
    out
}

/// A row of islands split into left, center, and right zones.
/// When both `left` and `right` are empty, this matches `row(center, width, gap)` exactly.
pub fn zoned_row<K: Copy>(left: &[Item<K>], center: &[Item<K>], right: &[Item<K>], width: f32, gap: f32, margin: f32) -> Vec<Placed<K>> {
    if left.is_empty() && right.is_empty() {
        return row(center, width, gap);
    }
    let span = |items: &[Item<K>]| if items.is_empty() { 0.0 } else { items.iter().map(|i| i.w).sum::<f32>() + gap * (items.len() - 1) as f32 };
    let (lw, cw, rw) = (span(left), span(center), span(right));
    let min_x = if left.is_empty() { margin } else { margin + lw + gap };
    let max_x = (if right.is_empty() { width - margin } else { width - margin - rw - gap }) - cw;
    let fits = if center.is_empty() { left.is_empty() || right.is_empty() || margin + lw + gap + rw <= width - margin } else { min_x <= max_x };
    let mut out = Vec::with_capacity(left.len() + center.len() + right.len());
    let mut push_from = |items: &[Item<K>], mut x: f32| {
        for i in items {
            out.push(Placed { kind: i.kind, x, w: i.w });
            x += i.w + gap;
        }
        x
    };
    if !fits {
        let mut x = margin;
        if !left.is_empty() {
            x = push_from(left, x);
        }
        if !center.is_empty() {
            x = push_from(center, x);
        }
        push_from(right, x);
        return out;
    }
    push_from(left, margin);
    if !center.is_empty() {
        let cx = ((width - cw) / 2.0).round().clamp(min_x, max_x);
        push_from(center, cx);
    }
    if !right.is_empty() {
        push_from(right, (width - margin - rw).round());
    }
    out
}

/// One island in a zoned row grows to `w`. Its anchor depends on its zone (`Left` = 0,
/// `Center` = 0.5, `Right` = 1), and only colliding neighbours move out of the way.
pub fn grow_zoned<K: Copy + PartialEq>(placed: &[Placed<K>], zone_of: impl Fn(K) -> crate::config::Zone, who: K, w: f32, width: f32, gap: f32, margin: f32) -> Vec<Placed<K>> {
    use crate::config::Zone;
    let Some(at) = placed.iter().position(|p| p.kind == who) else { return placed.to_vec() };
    let hold = match zone_of(who) {
        Zone::Left => 0.0,
        Zone::Center => 0.5,
        Zone::Right => 1.0,
    };
    let (old, last) = (placed[at], (width - margin - w).max(margin));
    let new = Placed { x: (old.x + (old.w - w) * hold).round().clamp(margin, last), w, ..old };
    let mut out = vec![new];
    let mut limit = new.x - gap;
    for p in placed[..at].iter().rev() {
        let x = p.x.min(limit - p.w);
        if x < margin {
            break;
        }
        out.insert(0, Placed { x, ..*p });
        limit = x - gap;
    }
    let mut limit = new.x + new.w + gap;
    for p in &placed[at + 1..] {
        let x = p.x.max(limit);
        if x + p.w > width - margin {
            break;
        }
        out.push(Placed { x, ..*p });
        limit = x + p.w + gap;
    }
    out
}

/// One island of a row takes a different width and the others make room for it. `hold` says which
/// point of it stays where it was: 0 is the left edge, 1 the right one. Who no longer fits is left out.
pub fn grow<K: Copy + PartialEq>(row: &[Placed<K>], who: K, w: f32, hold: f32, width: f32, gap: f32, margin: f32) -> Vec<Placed<K>> {
    let Some(at) = row.iter().position(|p| p.kind == who) else { return row.to_vec() };
    let (old, last) = (row[at], (width - margin - w).max(margin));
    let new = Placed { x: (old.x + (old.w - w) * hold).round().clamp(margin, last), w, ..old };
    let mut out = vec![new];
    let mut x = new.x;
    for p in row[..at].iter().rev() {
        x -= gap + p.w;
        if x < margin {
            break;
        }
        out.insert(0, Placed { x, ..*p });
    }
    let mut x = new.x + new.w + gap;
    for p in &row[at + 1..] {
        if x + p.w > width - margin {
            break;
        }
        out.push(Placed { x, ..*p });
        x += p.w + gap;
    }
    out
}

/// How many apps fit. With overflow one slot goes to the "more" button.
pub fn fit_apps(count: usize, slot: f32, pad: f32, room: f32) -> usize {
    let slots = ((room - pad) / slot).floor().max(1.0) as usize;
    if count <= slots {
        count
    } else {
        slots.saturating_sub(1)
    }
}

/// Where a dragged thing belongs, given the centres of all things in order (its own included).
/// A neighbour gives way only once the pointer passes its centre.
pub fn drop_index(centres: &[f32], from: usize, x: f32) -> usize {
    let mut i = from;
    while i + 1 < centres.len() && x > centres[i + 1] {
        i += 1;
    }
    while i > 0 && x < centres[i - 1] {
        i -= 1;
    }
    i
}

pub fn move_item<T>(v: &mut Vec<T>, from: usize, to: usize) {
    if from != to && from < v.len() && to < v.len() {
        let x = v.remove(from);
        v.insert(to, x);
    }
}

/// Where a window of that size goes when it is dropped at a point: around it, but never over the
/// edges of `work`, and no larger than that.
pub fn land(size: (f32, f32), at: (f32, f32), work: Rect) -> Rect {
    let (w, h) = (size.0.min(work.w), size.1.min(work.h));
    let within = |v: f32, a: f32, b: f32| v.clamp(a, b.max(a)).round();
    rect(within(at.0 - w / 2.0, work.x, work.right() - w), within(at.1 - h / 2.0, work.y, work.bottom() - h), w, h)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_dropped_window_stays_on_its_screen() {
        let work = rect(-1920.0, 360.0, 1920.0, 1040.0);
        assert_eq!(land((800.0, 600.0), (-960.0, 880.0), work), rect(-1360.0, 580.0, 800.0, 600.0));
        assert_eq!(land((800.0, 600.0), (-1919.0, 361.0), work), rect(-1920.0, 360.0, 800.0, 600.0));
        assert_eq!(land((800.0, 600.0), (-1.0, 1399.0), work), rect(-800.0, 800.0, 800.0, 600.0));
        assert_eq!(land((2560.0, 1400.0), (-5.0, 900.0), work), work);
    }
    fn it(k: char, w: f32) -> Item<char> {
        Item { kind: k, w }
    }
    fn even(p: &[Placed<char>]) -> bool {
        p.windows(2).all(|w| (w[1].x - w[0].x - w[0].w - 8.0).abs() < 1e-3)
    }
    #[test]
    fn the_row_is_centred_whatever_is_in_it() {
        for items in [vec![it('p', 230.0)], vec![it('s', 232.0), it('p', 230.0), it('a', 346.0), it('i', 96.0)], vec![it('p', 200.0), it('a', 300.0)]] {
            let p = row(&items, 1920.0, 8.0);
            let last = p.last().unwrap();
            assert!(even(&p) && p.len() == items.len(), "{p:?}");
            assert!((p[0].x - (1920.0 - last.x - last.w)).abs() <= 1.0, "{p:?}");
        }
    }
    #[test]
    fn neighbours_step_back_from_the_one_that_grows() {
        let r = row(&[it('s', 200.0), it('p', 200.0), it('a', 300.0)], 1200.0, 8.0);
        let p = grow(&r, 'p', 400.0, 0.5, 1200.0, 8.0, 8.0);
        assert!(even(&p) && p.len() == 3);
        assert_eq!(p[1].x + 200.0, r[1].x + 100.0, "it stays over the same place");
        // The one at the end grows outwards and nobody has to move.
        let p = grow(&r, 's', 300.0, 1.0, 1200.0, 8.0, 8.0);
        assert_eq!((p[0].x + p[0].w, p[1], p[2]), (r[0].x + r[0].w, r[1], r[2]));
    }
    #[test]
    fn what_grows_stays_on_the_screen() {
        let r = row(&[it('w', 100.0), it('s', 200.0), it('p', 200.0), it('a', 300.0)], 1000.0, 8.0);
        let p = grow(&r, 's', 400.0, 1.0, 1000.0, 8.0, 8.0);
        assert_eq!(p[0], Placed { kind: 's', x: 8.0, w: 400.0 });
        assert!(even(&p) && p.last().unwrap().x + p.last().unwrap().w <= 992.0);
        assert_eq!(p.iter().map(|p| p.kind).collect::<String>(), "spa", "the outermost gives way");
    }
    #[test]
    fn overflow_keeps_room_for_more() {
        assert_eq!(fit_apps(5, 40.0, 10.0, 210.0), 5);
        assert_eq!(fit_apps(6, 40.0, 10.0, 210.0), 4);
        assert_eq!(fit_apps(3, 40.0, 10.0, 0.0), 0);
    }
    #[test]
    fn neighbours_wait_for_the_pointer() {
        let c = [20.0, 60.0, 100.0, 140.0];
        assert_eq!(drop_index(&c, 1, 95.0), 1);
        assert_eq!(drop_index(&c, 1, 101.0), 2);
        assert_eq!(drop_index(&c, 1, 500.0), 3);
        assert_eq!(drop_index(&c, 3, 19.0), 0);
        let mut v = vec![1, 2, 3, 4];
        move_item(&mut v, 0, 2);
        assert_eq!(v, [2, 3, 1, 4]);
    }
    #[test]
    fn bar_metrics_keep_current_defaults_and_invariants() {
        let d = BarMetrics::new(DEFAULT_ICON_SIZE, DEFAULT_ISLAND_GAP, DEFAULT_EDGE_MARGIN);
        assert_eq!((d.icon, d.slot, d.bar_h, d.pill_h, d.gap, d.margin), (26.0, 42.0, 40.0, 46.0, 8.0, 8.0));
        assert_eq!((d.reach, d.strip, d.reveal_reach, d.hide_travel, d.app_tip_gap), (54.0, 58.0, 80.0, 76.0, 19.0));

        // Zero margin must still reserve more than the pill height, and big margins must grow reach/strip/reveal/hide together.
        for icon in [18.0, 26.0, 38.0] {
            for gap in [0.0, 8.0, 24.0] {
                for margin in [0.0, 8.0, 24.0] {
                    let m = BarMetrics::new(icon, gap, margin);
                    assert!(m.bar_h >= 40.0 && m.bar_h >= m.icon + ICON_BAR_PAD);
                    assert_eq!(m.pill_h, m.bar_h + PILL_EXTRA_H);
                    assert_eq!(m.reach, m.pill_h + m.margin);
                    assert!(m.strip > m.reach && m.reveal_reach > m.reach && m.hide_travel > m.reach);
                }
            }
        }
    }
    #[test]
    fn slider_mapping_and_clamping_handle_edges_and_bad_floats() {
        assert_eq!(clamp_step(f32::NAN, ICON_SIZE_RANGE, DEFAULT_ICON_SIZE), DEFAULT_ICON_SIZE);
        assert_eq!(clamp_step(f32::INFINITY, ISLAND_GAP_RANGE, DEFAULT_ISLAND_GAP), DEFAULT_ISLAND_GAP);
        assert_eq!(clamp_step(30.6, ICON_SIZE_RANGE, DEFAULT_ICON_SIZE), 31.0);
        assert_eq!(clamp_step(-5.0, EDGE_MARGIN_RANGE, DEFAULT_EDGE_MARGIN), 0.0);
        assert_eq!(clamp_step(99.0, EDGE_MARGIN_RANGE, DEFAULT_EDGE_MARGIN), 24.0);
        assert_eq!(from_slider(f32::NAN, ICON_SIZE_RANGE), ICON_SIZE_RANGE.0);
        for range in [ICON_SIZE_RANGE, ISLAND_GAP_RANGE, EDGE_MARGIN_RANGE] {
            let mut v = range.0;
            while v <= range.1 {
                assert_eq!(from_slider(to_slider(v, range), range), v);
                v += 1.0;
            }
        }
        // Adjacent islands touch cleanly when gap is 0 and stay evenly spaced when gap is 24.
        for gap in [0.0, 24.0] {
            let p = row(&[it('a', 100.0), it('b', 120.0), it('c', 80.0)], 1000.0, gap);
            assert!(p.windows(2).all(|w| (w[1].x - (w[0].x + w[0].w) - gap).abs() < 1e-3));
        }
    }
    #[test]
    fn zoned_row_matches_row_pins_edges_and_avoids_overlap() {
        // Empty left/right matches `row` identically.
        let c = [it('p', 200.0), it('a', 300.0)];
        assert_eq!(zoned_row(&[], &c, &[], 1920.0, 8.0, 8.0), row(&c, 1920.0, 8.0));

        // Left, center, and right pin cleanly with center truly centered when room allows.
        let p = zoned_row(&[it('a', 200.0)], &[it('p', 200.0)], &[it('c', 120.0), it('t', 80.0)], 1200.0, 6.0, 10.0);
        assert_eq!(p[0], Placed { kind: 'a', x: 10.0, w: 200.0 });
        assert_eq!(p[1], Placed { kind: 'p', x: 500.0, w: 200.0 });
        assert_eq!(p[2], Placed { kind: 'c', x: 984.0, w: 120.0 });
        assert_eq!(p[3], Placed { kind: 't', x: 1110.0, w: 80.0 });

        // Wider left zone nudges center right without overlapping.
        let p = zoned_row(&[it('a', 450.0)], &[it('p', 200.0)], &[it('t', 100.0)], 900.0, 8.0, 8.0);
        assert!(p[0].x + p[0].w + 8.0 <= p[1].x + 1e-3 && p[1].x + p[1].w + 8.0 <= p[2].x + 1e-3);

        // Overflowing narrow width packs monotonically without overlap.
        let p = zoned_row(&[it('a', 250.0)], &[it('p', 250.0)], &[it('t', 250.0)], 600.0, 8.0, 8.0);
        assert!(p.windows(2).all(|w| w[1].x >= w[0].x + w[0].w + 8.0 - 1e-3));

        // Empty center only checks one gap between left and right.
        let p = zoned_row(&[it('a', 200.0)], &[], &[it('t', 200.0)], 424.0, 8.0, 8.0);
        assert_eq!((p[0].x, p[1].x), (8.0, 216.0));
    }
    #[test]
    fn grow_zoned_keeps_distant_zones_pinned() {
        use crate::config::Zone;
        let z = |k| match k {
            'a' => Zone::Left,
            'p' => Zone::Center,
            't' => Zone::Right,
            _ => Zone::Center,
        };
        let p = zoned_row(&[it('a', 180.0)], &[it('p', 180.0)], &[it('t', 120.0)], 1200.0, 8.0, 10.0);
        // Growing center without colliding leaves left and right untouched.
        let g = grow_zoned(&p, z, 'p', 420.0, 1200.0, 8.0, 10.0);
        assert_eq!((g[0].x, g[2].x), (p[0].x, p[2].x));
        assert_eq!(g[1].x + g[1].w / 2.0, p[1].x + p[1].w / 2.0);
        // Growing right anchors its right edge and leaves distant left pinned.
        let g = grow_zoned(&p, z, 't', 360.0, 1200.0, 8.0, 10.0);
        assert_eq!((g[0].x, g[2].x + g[2].w), (10.0, 1190.0));
    }
}
