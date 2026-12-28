//! Settings and Tusky Studio UI foundation. Each page is a list of rows; every change applies at once.
use super::bar::{limit, utc};
use super::welcome::mark;
use crate::state::*;
use crate::studio::{History, ProfileAction};
use crate::ui::*;
use smooth_core::color::{rgb, Color};
use smooth_core::config::*;
use smooth_core::date::minutes;
use smooth_core::i18n::{plural, tr};
use smooth_core::release::Version;
use smooth_core::usage::seats;
use smooth_core::{rect, Rect};
use std::rc::Rc;

pub const W: f32 = 920.0;
pub const H: f32 = 660.0;
pub const NAV: f32 = 228.0;
const PREVIEW_H: f32 = 96.0;

fn page(p: Page) -> (char, &'static str, &'static str) {
    match p {
        Page::Look => (g::BRUSH, tr("Appearance"), tr("Theme, typeface and scale")),
        Page::Bar => (g::APPS, tr("Layout"), tr("Placement, spacing and bar islands")),
        Page::Glass => (g::LAYER, tr("Glass"), tr("Backdrop, rim and shadows")),
        Page::Icons => (g::WINDOW, tr("Icons"), tr("Size, magnification and indicators")),
        Page::Motion => (g::SPEED, tr("Motion"), tr("Presets, physics tuning and text motion")),
        Page::Colors => (g::PICKER, tr("Colors"), tr("Accent, text and borders")),
        Page::Adaptive => (g::SUN, tr("Adaptive Themes"), tr("System theme sync and dynamic palettes")),
        Page::Profiles => (g::STASH, tr("Profiles"), tr("Saved bar and appearance presets")),
        Page::General => (g::SETTINGS, tr("General"), tr("Language, clock and Windows integration")),
        Page::Home => (g::HOME, tr("Home panel"), tr("Choose modules and focus duration")),
        Page::Search => (g::SEARCH, tr("Start and search"), tr("Web engine, files and Start menu")),
        Page::Alerts => (g::BELL, tr("Notifications"), tr("Banners, codes, screenshots and agents")),
        Page::Keys => (g::KEYBOARD, tr("Shortcuts"), tr("Keys taken over and reference list")),
        Page::Ai => (g::BOLT, tr("AI limits"), tr("Usage sources, accounts and display")),
        Page::Feeds => (g::GLOBE, tr("Weather and accounts"), tr("Choose town, calendars and GitHub")),
        Page::Privacy => (g::SHIELD, tr("Privacy"), tr("Local storage and network access")),
        Page::About => (g::INFO, tr("About"), tr("Version, updates and licence")),
    }
}

fn is_studio(p: Page) -> bool {
    Page::STUDIO.contains(&p)
}

/// Compute sidebar item height so all 17 items fit cleanly from 100% through 200% DPI.
fn nav_row_h(avail_h: f32) -> f32 {
    let fixed = 38.0 + 4.0 + 3.0 * 18.0 + 2.0 * 6.0;
    let count = Page::ALL.len() as f32;
    ((avail_h - fixed) / count).clamp(24.0, 31.0)
}

pub fn draw(ui: &mut Ui, p: Page) {
    let mut area = ui.p.area();
    draw_rail(ui, p, area.cut_left(NAV));
    draw_header(ui, p, area);
}

pub fn header_height(p: Page) -> f32 {
    74.0 + if is_studio(p) { PREVIEW_H + 10.0 } else { 0.0 }
}

pub fn draw_rail(ui: &mut Ui, p: Page, rail: Rect) {
    let c = ui.c;
    // Recessed sidebar tonal surface for clear navigation hierarchy.
    ui.p.fill(rail, 0.0, c.well.alpha(c.well.a * 0.55));
    let mut nav = rail.inset(12.0, 12.0);
    let mut top = nav.cut_top(38.0);
    top.cut_left(8.0);
    mark(ui, top.cut_left(22.0).center(20.0, 20.0));
    top.cut_left(10.0);
    let title_w = ui.p.measure(smooth_core::APP, 15.0, 600);
    ui.text(smooth_core::APP, rect(top.x, top.y, title_w + 4.0, top.h), 15.0, 600, c.text);
    ui.text(tr("Studio"), rect(top.x + title_w + 8.0, top.y + 1.0, top.w - title_w - 8.0, top.h), 12.5, 400, c.dim);
    nav.cut_top(4.0);

    let row_h = nav_row_h(nav.h + 42.0);
    let groups: [(&str, &[Page]); 3] = [(tr("Studio"), &Page::STUDIO), (tr("Shell"), &Page::SHELL), (tr("System"), &Page::SYSTEM)];
    for (gi, (label, pages)) in groups.iter().enumerate() {
        if gi > 0 {
            nav.cut_top(6.0);
        }
        let hr = nav.cut_top(18.0);
        ui.text(label, hr.inset(10.0, 0.0), 11.5, 600, c.faint);
        for &x in *pages {
            let r = nav.cut_top(row_h).inset(0.0, 1.0);
            let on = x == p;
            let (gl, name, _) = page(x);
            if on {
                ui.out.ring = Some((r, 10.0));
                ui.p.fill(rect(r.x + 3.5, r.cy() - 6.0, 3.0, 12.0), 1.5, c.accent);
            }
            ui.spot(r, name, 10.0, Act::Open(What::Settings(x))).role = Role::Radio(on);
            let mut q = r.inset(12.0, 0.0);
            ui.p.icon(gl, q.cut_left(17.0), 13.5, if on { c.accent } else { c.dim });
            q.cut_left(9.0);
            ui.text(name, q, 12.5, if on { 600 } else { 400 }, if on { c.text } else { c.dim });
            if x == Page::About && ui.st.update.newer().is_some() {
                ui.p.circle(r.right() - 12.0, r.cy(), 3.5, c.accent);
            }
        }
    }

    ui.p.fill(rect(rail.right() - 1.0, rail.y + 12.0, 1.0, rail.h - 24.0), 0.0, c.line);
}

pub fn draw_header(ui: &mut Ui, p: Page, area: Rect) {
    let c = ui.c;
    let mut a = area.inset(26.0, 16.0);
    let (_, title, subtitle) = page(p);
    let mut head = a.cut_top(48.0);
    ui.icon_button(head.cut_right(34.0).center(32.0, 32.0), g::CLOSE, tr("Close"), Act::Close);
    if is_studio(p) {
        if ui.st.studio.can_redo() {
            ui.icon_button(head.cut_right(34.0).center(32.0, 32.0), g::RIGHT, tr("Redo customization"), Act::StudioHistory(History::Redo));
        }
        if ui.st.studio.can_undo() {
            ui.icon_button(head.cut_right(34.0).center(32.0, 32.0), g::BACK, tr("Undo customization"), Act::StudioHistory(History::Undo));
        }
    }
    ui.text(title, head.cut_top(26.0), 20.0, 600, c.text);
    ui.text(subtitle, head, 12.5, 400, c.dim);
    a.cut_top(10.0);

    if is_studio(p) {
        let preview = a.cut_top(PREVIEW_H);
        draw_preview(ui, preview);
        a.cut_top(10.0);
    }

    // Measure the page by laying it out without painting.
    let h = {
        let mut l = List { ui, a: rect(0.0, 0.0, a.w, 1e5), dry: true };
        rows(&mut l, p);
        1e5 - l.a.h
    };
    ui.out.body = Some((a, h + 14.0));
}

/// Compact non-interactive dock preview reusing existing Painter primitives and live config values.
/// Adds no spots so keyboard Tab order and UI Automation remain clean.
fn draw_preview(ui: &mut Ui, stage: Rect) {
    let st = ui.st;
    let cfg = &st.cfg;
    let c = ui.c;
    let solid = cfg.look.glass == Glass::Solid || !st.look.transparency;
    // Stage backdrop reflecting glass mode (lazy-loaded thumbnail when available, gradient fallback otherwise).
    if solid {
        ui.p.fill(stage, 16.0, c.well);
    } else if let Some(wall) = &st.studio_wall {
        ui.p.image(wall, stage, 16.0, 1.0);
        let dim = if c.dark { rgb(0x0c0c12).alpha(0.32) } else { Color::WHITE.alpha(0.18) };
        ui.p.fill(stage, 16.0, dim);
    } else {
        let stops = if c.dark { [(0.0, rgb(0x28304d)), (0.55, rgb(0x4b3b5c)), (1.0, rgb(0x6b4560))] } else { [(0.0, rgb(0x9fb4e0)), (0.55, rgb(0xcab6d4)), (1.0, rgb(0xdfb2c3))] };
        ui.p.fill_gradient(stage, 16.0, &stops, true);
    }
    ui.p.stroke(stage, 16.0, 1.0, c.line);

    let top_edge = cfg.bar.edge == Edge::Top;
    let badge_y = if top_edge { stage.bottom() - 22.0 } else { stage.y + 8.0 };
    let mode_label = match cfg.bar.hide {
        Hide::Never if top_edge => format!("{} · {}", tr("Live preview"), tr("Top")),
        Hide::Never => format!("{} · {}", tr("Live preview"), tr("Bottom")),
        _ => format!("{} · {}", tr("Live preview"), tr("Auto-hide")),
    };
    let badge_fg = if solid { c.dim } else { Color::WHITE.alpha(0.88) };
    let badge_bg = if solid { c.card } else { rgb(0x101018).alpha(0.45) };
    let bw = ui.p.measure(&mode_label, 10.5, 600) + 16.0;
    let br = rect(stage.x + 12.0, badge_y, bw, 16.0);
    ui.p.fill(br, 8.0, badge_bg);
    ui.center(&mode_label, br, 10.5, 600, badge_fg);

    let m = crate::layout::metrics(st);
    let mut ctx = ui.ctx;
    let places = crate::layout::islands(st, ui.p.shared(), &mut ctx, None);
    let height = places.iter().map(|(_, r)| r.h).fold(m.bar_h, f32::max);
    let scale = ((stage.w - 16.0).max(1.0) / ctx.w.max(1.0)).min(56.0 / (height + m.margin));
    let origin = stage.cx() - ctx.w * scale / 2.0;
    ui.p.clip(stage);
    for (island, r) in places {
        let depth = if top_edge { r.y } else { ctx.h - r.bottom() };
        let y = if top_edge { stage.y + depth * scale } else { stage.bottom() - (depth + r.h) * scale };
        let at = rect(origin + r.x * scale, y, r.w * scale, r.h * scale);
        ui.p.scaled_inner(at, scale, |p| {
            let area = rect(0.0, 0.0, r.w, r.h);
            let radius = super::radius(st, &What::Island(island), r.h);
            let look = &cfg.look;
            let opacity = look.opacity / 100.0;
            let lift = look.shadow_elevation * 0.025;
            for i in [7.0, 4.0, 2.0] {
                let g = i * look.shadow_softness / 100.0;
                let alpha = look.shadow_intensity / 100.0 * if c.dark { 0.13 } else { 0.055 };
                p.fill(rect(-g, lift - g, r.w + 2.0 * g, r.h + 2.0 * g), radius + g, Color::BLACK.alpha(alpha));
            }
            if solid {
                p.fill(area, radius, c.solid.alpha(opacity));
            }
            p.fill_gradient(area, radius, &[(0.0, c.tint.0.alpha(c.tint.0.a * opacity)), (1.0, c.tint.1.alpha(c.tint.1.a * opacity))], false);
            p.stroke(area, radius, 1.0, c.rim);
            let mut preview = Ui::new(p, st, ctx);
            super::bar::draw(&mut preview, island);
            let sample = preview.out.sprites.iter().filter(|s| s.magnify).nth(1).map(|s| s.r.cx());
            for sprite in preview.out.sprites {
                let mut r = sprite.r;
                if let Some(x) = sample.filter(|_| sprite.magnify && cfg.bar.magnify && st.look.animations) {
                    let n = (1.0 - (r.cx() - x).abs() / (m.slot * 2.5)).clamp(0.0, 1.0);
                    let falloff = n.powi(3) * (n * (n * 6.0 - 15.0) + 10.0);
                    let growth = r.h * falloff * cfg.bar.magnification / 100.0;
                    r = rect(r.x - growth / 2.0, if top_edge { r.y } else { r.y - growth }, r.w + growth, r.h + growth);
                }
                draw_sprite(preview.p, &c, &sprite.draw, r);
            }
        });
    }
    ui.p.unclip();
}

pub fn body(ui: &mut Ui, p: Page) {
    let a = ui.p.area();
    rows(&mut List { ui, a, dry: false }, p);
}

struct List<'u, 'a, 'p> {
    ui: &'u mut Ui<'a, 'p>,
    a: Rect,
    dry: bool,
}

type Pick<'x> = (&'x str, bool, Change);

impl List<'_, '_, '_> {
    fn section(&mut self, s: &str) {
        self.a.cut_top(10.0);
        let r = self.a.cut_top(26.0);
        if !self.dry {
            self.ui.text(s, r.inset(4.0, 0.0), 12.0, 600, self.ui.c.dim);
        }
    }
    /// The frame of one setting, with a control of width `ctl`; returns the place for it.
    fn row(&mut self, title: &str, sub: &str, ctl: f32) -> Option<Rect> {
        let r = self.a.cut_top(if sub.is_empty() { 48.0 } else { 60.0 }).inset(0.0, 3.0);
        if self.dry {
            return None;
        }
        let c = self.ui.c;
        self.ui.p.fill(r, 12.0, c.card);
        self.ui.p.stroke(r, 12.0, 1.0, c.line.alpha(c.line.a * 0.7));
        let q = r.inset(16.0, 0.0);
        let w = q.w - ctl - 14.0;
        if sub.is_empty() {
            self.ui.text(title, rect(q.x, q.y, w, q.h), 13.5, 400, c.text);
        } else {
            self.ui.text(title, rect(q.x, q.y + 8.0, w, 20.0), 13.5, 400, c.text);
            self.ui.text(sub, rect(q.x, q.y + 28.0, w, 18.0), 12.0, 400, c.faint);
        }
        Some(q)
    }
    fn toggle(&mut self, title: &str, sub: &str, on: bool, f: fn(&mut Config)) {
        self.switch(title, sub, on, Act::Set(Rc::new(f)));
    }
    fn switch(&mut self, title: &str, sub: &str, on: bool, act: Act) {
        if let Some(q) = self.row(title, sub, 46.0) {
            self.ui.toggle(q, on, title, act);
        }
    }
    fn pick(&mut self, title: &str, sub: &str, items: &[Pick]) {
        let w = items.iter().map(|i| self.ui.p.measure(i.0, 12.5, 600)).fold(0.0, f32::max) + 26.0;
        let w = (w * items.len() as f32).min((self.a.w - 32.0) * 0.62);
        let Some(q) = self.row(title, sub, w) else { return };
        let r = rect(q.right() - w, q.cy() - 17.0, w, 34.0);
        let v: Vec<_> = items.iter().map(|(l, on, f)| (l.to_string(), *on, Act::Set(f.clone()))).collect();
        let from = self.ui.out.spots.len();
        self.ui.segments(r, &v);
        // Whoever cannot see the row hears which one it is.
        self.ui.out.spots[from..].iter_mut().for_each(|s| s.detail = title.into());
    }
    fn button(&mut self, title: &str, sub: &str, label: &str, act: Act) {
        self.button_kind(title, sub, label, Kind::Normal, act);
    }
    fn button_kind(&mut self, title: &str, sub: &str, label: &str, kind: Kind, act: Act) {
        let w = self.ui.p.measure(label, 13.0, 600) + 32.0;
        if let Some(q) = self.row(title, sub, w) {
            self.ui.button(rect(q.right() - w, q.cy() - 16.0, w, 32.0), None, label, kind, act).detail =
                [title, sub].iter().filter(|s| !s.is_empty()).map(|s| s.to_string()).collect::<Vec<_>>().join(", ");
        }
    }
    fn field(&mut self, title: &str, sub: &str, f: Field, hint: &str) {
        let w = (self.a.w - 32.0) * 0.36;
        if let Some(q) = self.row(title, sub, w) {
            self.ui.field(rect(q.right() - w, q.cy() - 17.0, w, 34.0), f, hint, None, 13.0);
            if let Some(s) = self.ui.out.spots.last_mut() {
                s.detail = title.into();
            }
        }
    }
    fn readout_slider(&mut self, title: &str, sub: &str, text: &str, v: f32, slide: Slide) {
        let Some(q) = self.row(title, sub, 286.0) else { return };
        let r = rect(q.right() - 220.0, q.cy() - 15.0, 220.0, 30.0);
        self.ui.right(text, rect(q.right() - 284.0, q.y, 54.0, q.h), 12.5, 600, self.ui.c.dim);
        self.ui.slider(r, v, None, title, slide);
        if let Some(s) = self.ui.out.spots.last_mut() {
            s.detail = text.into();
        }
    }
    fn slider(&mut self, title: &str, default: f32, val: f32, range: (f32, f32), slide: Slide) {
        let text = format!("{} px", val.round() as i32);
        let sub = tr("Default: {} px").replace("{}", &(default.round() as i32).to_string());
        self.readout_slider(title, &sub, &text, smooth_core::layout::to_slider(val, range), slide);
    }
    fn factor_slider(&mut self, title: &str, default: f32, val: f32, range: (f32, f32), slide: Slide) {
        let text = format!("{val:.2}x");
        let sub = tr("Default: {}x").replace("{}", &format!("{default:.2}"));
        self.readout_slider(title, &sub, &text, smooth_motion::to_slider(val, range), slide);
    }
    fn tuning(&mut self, title: &str, value: StudioValue, pixels: bool) {
        let val = value.get(&self.ui.st.cfg);
        let default = value.default_value();
        let slide = Slide::Studio(value);
        if pixels {
            self.slider(title, default, val, value.range(), slide);
        } else {
            let sub = tr("Default: {}%").replace("{}", &default.to_string());
            self.readout_slider(title, &sub, &format!("{val:.0}%"), smooth_core::layout::to_slider(val, value.range()), slide);
        }
    }
    fn note(&mut self, s: &str) {
        let w = self.a.w - 8.0;
        let h = self.ui.p.shared().measure(s, 12.5, 400, Some(w)).1;
        let r = self.a.cut_top(h + 12.0);
        if !self.dry {
            self.ui.para(s, rect(r.x + 4.0, r.y + 4.0, w, h), 12.5, self.ui.c.dim);
        }
    }
}

macro_rules! picks {
    ($cur:expr, $a:ident . $b:ident; $($label:expr => $val:expr),+ $(,)?) => {
        &[$(($label, $cur == $val, Rc::new(|c: &mut Config| c.$a.$b = $val) as Change)),+]
    };
}

pub fn island_name(i: Island) -> &'static str {
    match i {
        Island::Status => tr("Clock and status"),
        Island::Pill => tr("Pill"),
        Island::Apps => tr("Apps"),
        Island::Memory => tr("Memory"),
        Island::Cpu => tr("Processor"),
        Island::Disk => tr("Disks"),
        Island::Network => tr("Network"),
        Island::Ai => tr("AI limits"),
        Island::Github => "GitHub",
        Island::ScreenTime => tr("Screen time"),
        Island::Wallpaper => tr("Wallpaper"),
        Island::Clock => tr("Clock"),
        Island::Battery => tr("Battery"),
        Island::Connection => tr("Internet"),
        Island::Volume => tr("Volume"),
        Island::Weather => tr("Weather"),
    }
}

fn zone_pick(l: &mut List, cfg: &Config, i: Island) {
    let cur = cfg.bar.zone(i);
    let set = |z: Zone| -> Change {
        Rc::new(move |c: &mut Config| {
            c.bar.set_zone(i, z);
        })
    };
    l.pick(island_name(i), "", &[(tr("Left"), cur == Zone::Left, set(Zone::Left)), (tr("Center"), cur == Zone::Center, set(Zone::Center)), (tr("Right"), cur == Zone::Right, set(Zone::Right))]);
}

fn optional_zone_pick(l: &mut List, cfg: &Config, i: Island) {
    let on = cfg.bar.order.contains(&i);
    let cur = cfg.bar.zone(i);
    let hide: Change = Rc::new(move |c: &mut Config| {
        c.bar.order.retain(|x| *x != i);
    });
    let show = |z: Zone| -> Change {
        Rc::new(move |c: &mut Config| {
            if !c.bar.order.contains(&i) {
                c.bar.order.push(i);
            }
            c.bar.set_zone(i, z);
        })
    };
    l.pick(
        island_name(i),
        "",
        &[
            (tr("Hidden"), !on, hide),
            (tr("Left"), on && cur == Zone::Left, show(Zone::Left)),
            (tr("Center"), on && cur == Zone::Center, show(Zone::Center)),
            (tr("Right"), on && cur == Zone::Right, show(Zone::Right)),
        ],
    );
}

fn rows(l: &mut List, p: Page) {
    let st = l.ui.st;
    let cfg = &st.cfg;
    match p {
        Page::Look => {
            l.section(tr("Appearance"));
            l.pick(tr("Theme"), "", picks!(cfg.look.theme, look.theme; tr("Dark") => Theme::Dark, tr("Light") => Theme::Light, tr("Like Windows") => Theme::Auto));
            l.pick(tr("Size"), "", picks!(cfg.general.size, general.size; tr("Small") => Size::Small, tr("Normal") => Size::Normal, tr("Large") => Size::Large, tr("Larger") => Size::Larger));
            l.section(tr("Appearance of text"));
            l.field(tr("Typeface"), tr("Name of an installed font; empty for the system one"), Field::Font, "Segoe UI");
        }
        Page::Bar => {
            l.section(tr("Position"));
            l.pick(tr("Place on the screen"), "", picks!(cfg.bar.edge, bar.edge; tr("Bottom") => Edge::Bottom, tr("Top") => Edge::Top));
            l.toggle(tr("On every screen"), "", cfg.bar.all_screens, |c| c.bar.all_screens ^= true);
            l.pick(
                tr("Hide by itself"),
                tr("Touch the edge to bring it back"),
                picks!(cfg.bar.hide, bar.hide; tr("Never") => Hide::Never, tr("When in the way") => Hide::Covered, tr("Always") => Hide::Always),
            );
            match cfg.bar.hide {
                Hide::Never => l.toggle(tr("Keep space for the bar"), tr("Maximised windows end above it"), cfg.bar.reserve_space, |c| c.bar.reserve_space ^= true),
                Hide::Covered => l.note(tr("The bar leaves while a window reaches it. The pill still comes out for notifications, codes and the volume.")),
                Hide::Always => l.note(tr("The pill still comes out for notifications, codes and the volume.")),
            }
            l.section(tr("Geometry"));
            l.tuning(tr("Corner rounding"), StudioValue::CornerRounding, false);
            l.tuning(tr("Vertical padding"), StudioValue::Padding, true);
            l.slider(tr("Spacing between islands"), smooth_core::layout::DEFAULT_ISLAND_GAP, cfg.bar.island_gap, smooth_core::layout::ISLAND_GAP_RANGE, Slide::IslandGap);
            l.slider(tr("Distance from screen edge"), smooth_core::layout::DEFAULT_EDGE_MARGIN, cfg.bar.edge_margin, smooth_core::layout::EDGE_MARGIN_RANGE, Slide::EdgeMargin);
            l.button(
                tr("Default geometry"),
                "",
                tr("Reset"),
                Act::Set(Rc::new(|c| {
                    StudioValue::CornerRounding.set(c, StudioValue::CornerRounding.default_value());
                    StudioValue::Padding.set(c, StudioValue::Padding.default_value());
                    c.bar.island_gap = smooth_core::layout::DEFAULT_ISLAND_GAP;
                    c.bar.edge_margin = smooth_core::layout::DEFAULT_EDGE_MARGIN;
                })),
            );
            l.section(tr("Layout and status"));
            let split = cfg.bar.split_status;
            l.switch(tr("Separate clock, battery and internet"), tr("Place each status item on the left, center or right"), split, Act::Set(Rc::new(move |c| c.bar.set_split_status(!split))));
            zone_pick(l, cfg, Island::Apps);
            zone_pick(l, cfg, Island::Pill);
            if split {
                zone_pick(l, cfg, Island::Clock);
                for i in [Island::Battery, Island::Connection, Island::Volume, Island::Weather] {
                    optional_zone_pick(l, cfg, i);
                }
            } else {
                zone_pick(l, cfg, Island::Status);
            }
            l.section(tr("Tusky Island"));
            l.toggle(tr("Tusky Island"), tr("Dynamic capsule for clock, media, alerts and timer"), cfg.bar.island.enabled, |c| c.bar.island.enabled ^= true);
            if cfg.bar.island.enabled {
                l.toggle(tr("Idle clock"), "", cfg.bar.island.clock, |c| c.bar.island.clock ^= true);
                l.toggle(tr("Music and controls"), "", cfg.bar.island.media, |c| c.bar.island.media ^= true);
                l.toggle(tr("Volume indicator"), "", cfg.bar.island.volume, |c| c.bar.island.volume ^= true);
                l.toggle(tr("Charging indicator"), "", cfg.bar.island.charging, |c| c.bar.island.charging ^= true);
                l.toggle(tr("Focus timer"), "", cfg.bar.island.timer, |c| c.bar.island.timer ^= true);
                l.toggle(tr("Notifications"), "", cfg.bar.island.notifications, |c| c.bar.island.notifications ^= true);
            }
            l.section(tr("Islands"));
            l.note(tr("Drag islands along the bar to arrange them."));
            for i in Island::ALL.iter().copied().filter(|i| !i.fixed() && !i.is_split_status()) {
                optional_zone_pick(l, cfg, i);
            }
        }
        Page::Glass => {
            l.section(tr("Material"));
            l.pick(
                tr("Background"),
                tr("Live blurs what is behind; wallpaper costs less"),
                picks!(cfg.look.glass, look.glass; tr("Live") => Glass::Live, tr("Wallpaper") => Glass::Wallpaper, tr("Solid") => Glass::Solid),
            );
            let pct = format!("{}%", (cfg.look.tint * 100.0).round() as i32);
            let sub = tr("Default: {}%").replace("{}", "62");
            l.readout_slider(tr("Tint"), &sub, &pct, (cfg.look.tint - 0.3) / 0.65, Slide::Tint);
            if cfg.look.glass != Glass::Solid {
                l.tuning(tr("Extra blur"), StudioValue::Blur, true);
                l.tuning(tr("Saturation"), StudioValue::Saturation, false);
            }
            l.tuning(tr("Glass opacity"), StudioValue::Opacity, false);
            l.tuning(tr("Rim intensity"), StudioValue::Rim, false);
            l.button(
                tr("Default material"),
                "",
                tr("Reset"),
                Act::Set(Rc::new(|c| {
                    c.look.glass = Glass::Live;
                    c.look.tint = 0.62;
                    for v in [StudioValue::Blur, StudioValue::Saturation, StudioValue::Opacity, StudioValue::Rim] {
                        v.set(c, v.default_value());
                    }
                })),
            );
            l.section(tr("Shadows"));
            l.tuning(tr("Shadow softness"), StudioValue::ShadowSoftness, false);
            l.tuning(tr("Shadow intensity"), StudioValue::ShadowIntensity, false);
            l.tuning(tr("Shadow elevation"), StudioValue::ShadowElevation, false);
            l.button(
                tr("Default shadows"),
                "",
                tr("Reset"),
                Act::Set(Rc::new(|c| {
                    for v in [StudioValue::ShadowSoftness, StudioValue::ShadowIntensity, StudioValue::ShadowElevation] {
                        v.set(c, v.default_value());
                    }
                })),
            );
        }
        Page::Icons => {
            l.section(tr("Bar behaviour"));
            l.slider(tr("App icon size"), smooth_core::layout::DEFAULT_ICON_SIZE, cfg.bar.icon_size, smooth_core::layout::ICON_SIZE_RANGE, Slide::IconSize);
            l.tuning(tr("Spacing between icons"), StudioValue::IconSpacing, true);
            l.toggle(tr("Magnify icons"), "", cfg.bar.magnify, |c| c.bar.magnify ^= true);
            if cfg.bar.magnify {
                l.tuning(tr("Magnification intensity"), StudioValue::Magnification, false);
            }
            l.toggle(tr("Show running indicators"), "", cfg.bar.running_indicators, |c| c.bar.running_indicators ^= true);
            l.toggle(tr("Show names while pointing"), "", cfg.bar.labels, |c| c.bar.labels ^= true);
            l.button(
                tr("Default icon appearance"),
                "",
                tr("Reset"),
                Act::Set(Rc::new(|c| {
                    c.bar.icon_size = smooth_core::layout::DEFAULT_ICON_SIZE;
                    c.bar.magnify = true;
                    c.bar.running_indicators = true;
                    c.bar.labels = true;
                    for v in [StudioValue::IconSpacing, StudioValue::Magnification] {
                        v.set(c, v.default_value());
                    }
                })),
            );
            l.note(tr("Right-click or drag an app on the bar to pin, hide or reorder it."));
            if !cfg.bar.hidden_apps.is_empty() {
                l.section(tr("Apps"));
                for id in &cfg.bar.hidden_apps {
                    let k = id.clone();
                    l.button(&st.app_name(id), tr("Hidden from the bar"), tr("Show again"), Act::Set(Rc::new(move |c| c.bar.hidden_apps.retain(|x| *x != k))));
                }
            }
        }
        Page::Motion => {
            l.section(tr("Motion"));
            l.pick(
                tr("Motion preset"),
                "",
                picks!(
                    cfg.look.motion_preset,
                    look.motion_preset;
                    tr("Fluid") => MotionPreset::Fluid,
                    tr("Snappy") => MotionPreset::Snappy,
                    tr("Elastic") => MotionPreset::Elastic,
                    tr("Cinematic") => MotionPreset::Cinematic,
                    tr("Minimal") => MotionPreset::Minimal
                ),
            );
            l.pick(tr("Character"), "", picks!(cfg.look.style, look.style; tr("Springy") => MotionStyle::Springy, tr("Calm") => MotionStyle::Calm));
            l.pick(tr("Speed"), "", picks!(cfg.look.speed, look.speed; tr("Relaxed") => MotionSpeed::Relaxed, tr("Normal") => MotionSpeed::Normal, tr("Snappy") => MotionSpeed::Snappy));
            l.factor_slider(tr("Stiffness"), 1.0, cfg.look.motion_stiffness, smooth_motion::STIFFNESS_RANGE, Slide::MotionStiffness);
            l.factor_slider(tr("Damping"), 1.0, cfg.look.motion_damping, smooth_motion::DAMPING_RANGE, Slide::MotionDamping);
            l.factor_slider(tr("Motion speed"), 1.0, cfg.look.motion_speed, smooth_motion::SPEED_RANGE, Slide::MotionSpeed);
            l.button(
                tr("Default motion tuning"),
                "",
                tr("Reset"),
                Act::Set(Rc::new(|c| {
                    c.look.motion_preset = MotionPreset::Fluid;
                    c.look.motion_stiffness = 1.0;
                    c.look.motion_damping = 1.0;
                    c.look.motion_speed = 1.0;
                })),
            );
            l.toggle(tr("Scroll long titles"), "", cfg.look.marquee, |c| c.look.marquee ^= true);
            if !st.look.animations {
                l.note(tr("Animation effects are switched off in Windows, so everything appears at once here too."));
            }
        }
        Page::Colors => {
            l.section(tr("Colors"));
            swatches(
                l,
                tr("Accent"),
                tr("Automatic follows the wallpaper"),
                &cfg.look.accent,
                st.accent,
                &["", "#7aa2f7", "#a78bfa", "#f472b6", "#fb7185", "#fb923c", "#facc15", "#4ade80", "#2dd4bf"],
                |look, v| look.accent = v,
            );
            let neutral = if st.pal.dark { rgb(0xf6f6f8) } else { rgb(0x16161a) };
            let text = ["", "#ffffff", "#16161a", "#dbeafe", "#1e3a8a", "#ccfbf1", "#134e4a", "#fce7f3", "#831843"];
            swatches(l, tr("Foreground"), tr("Primary text and icons"), &cfg.look.foreground, neutral, &text, |look, v| look.foreground = v);
            swatches(
                l,
                tr("Border color"),
                tr("Glass rims and control outlines"),
                &cfg.look.border,
                Color::WHITE,
                &["", "#ffffff", "#64748b", "#7aa2f7", "#a78bfa", "#fb923c", "#2dd4bf"],
                |look, v| look.border = v,
            );
            l.button(
                tr("Default colors"),
                "",
                tr("Reset"),
                Act::Set(Rc::new(|c| {
                    c.look.accent.clear();
                    c.look.foreground.clear();
                    c.look.border.clear();
                })),
            );
        }
        Page::Adaptive => {
            l.section(tr("Dynamic palettes"));
            let sync = cfg.look.theme == Theme::Auto;
            let fallback = if st.look.dark { Theme::Dark } else { Theme::Light };
            l.switch(tr("Follow Windows theme"), tr("Switches between dark and light with the system"), sync, Act::Set(Rc::new(move |c| c.look.theme = if sync { fallback } else { Theme::Auto })));
            l.toggle(tr("Colour from the album cover"), "", cfg.look.album_colour, |c| c.look.album_colour ^= true);
            l.note(tr("Per-monitor and scheduled palettes are planned for a later update."));
        }
        Page::Profiles => {
            l.section(tr("Saved profiles"));
            l.field(tr("Profile name"), "", Field::ProfileName, tr("Profile name"));
            l.button(tr("Save current appearance"), tr("A matching name replaces the saved profile."), tr("Save profile"), Act::Profile(ProfileAction::Save));
            l.button(tr("Import from a file"), "", tr("Import profile"), Act::Profile(ProfileAction::Import));
            for (i, profile) in st.studio.profiles.iter().enumerate() {
                if let Some(r) = l.row(&profile.name, "", 270.0) {
                    let mut controls = r;
                    for (label, action) in [(tr("Remove"), ProfileAction::Remove(i)), (tr("Export"), ProfileAction::Export(i)), (tr("Load"), ProfileAction::Load(i))] {
                        let w = l.ui.p.measure(label, 13.0, 600) + 24.0;
                        let b = controls.cut_right(w + 6.0).center(w, 32.0);
                        l.ui.button(b, None, label, Kind::Normal, Act::Profile(action)).detail = profile.name.clone();
                    }
                }
            }
            l.button(tr("Reset Studio appearance"), tr("Saved profiles and app pins are kept."), tr("Reset"), Act::StudioHistory(History::Reset));
            l.section(tr("Presets"));
            for preset in smooth_core::presets::ALL {
                let on = preset.matches(cfg);
                let label = if on { tr("Active") } else { tr("Apply") };
                let kind = if on { Kind::Primary } else { Kind::Normal };
                let p = *preset;
                l.button_kind(tr(p.name), tr(p.summary), label, kind, Act::Set(Rc::new(move |c| p.apply(c))));
            }
        }
        Page::General => {
            l.section(tr("Basics"));
            l.pick(tr("Language"), "", picks!(cfg.general.language, general.language; tr("Automatic") => Lang::Auto, "English" => Lang::En, "Polski" => Lang::Pl));
            l.field(tr("What to call you"), "", Field::Name, st.user.split(' ').next().unwrap_or(""));
            l.pick(tr("Clock"), "", picks!(cfg.general.clock, general.clock; tr("Automatic") => Clock::Auto, "24 h" => Clock::H24, "12 h" => Clock::H12));
            l.toggle(tr("Week starts on Monday"), "", cfg.general.week_starts_monday, |c| c.general.week_starts_monday ^= true);
            l.section("Windows");
            l.switch(tr("Start with Windows"), "", st.autostart, Act::Autostart(!st.autostart));
            l.toggle(tr("Replace the taskbar"), tr("The Windows taskbar hides while this runs"), cfg.general.replace_taskbar, |c| c.general.replace_taskbar ^= true);
            l.toggle(tr("Step aside for games"), tr("Hides everything and lets go of the keyboard while a game is full screen"), cfg.games.step_aside, |c| c.games.step_aside ^= true);
        }
        Page::Home => {
            l.section(tr("What the pill opens"));
            l.toggle(tr("Music"), "", cfg.home.media, |c| c.home.media ^= true);
            l.toggle(tr("Timer and focus"), "", cfg.home.timer, |c| c.home.timer ^= true);
            l.toggle(tr("Stash"), tr("Remembers what you copied"), cfg.home.stash, |c| c.home.stash ^= true);
            l.toggle(tr("To do"), "", cfg.home.todo, |c| c.home.todo ^= true);
            l.toggle(tr("Notifications"), "", cfg.home.notifications, |c| c.home.notifications ^= true);
            l.toggle(tr("Calendar"), "", cfg.home.calendar, |c| c.home.calendar ^= true);
            l.section(tr("Focus"));
            l.pick(tr("Length"), "", picks!(cfg.home.focus_minutes, home.focus_minutes; "15" => 15, "25" => 25, "45" => 45, "60" => 60, "90" => 90));
        }
        Page::Search => {
            l.section(tr("Search"));
            l.pick(
                tr("Search the web with"),
                "",
                picks!(cfg.search.engine, search.engine; "Google" => Engine::Google, "DuckDuckGo" => Engine::DuckDuckGo, "Bing" => Engine::Bing, "Brave" => Engine::Brave),
            );
            l.toggle(tr("Find files"), tr("Uses the index Windows already keeps"), cfg.search.files, |c| c.search.files ^= true);
            l.section(tr("Start"));
            l.toggle(tr("Show recent files"), "", cfg.search.recent, |c| c.search.recent ^= true);
            l.toggle(tr("Show all apps"), tr("Without them only the pinned ones; search still finds everything"), cfg.search.all_apps, |c| c.search.all_apps ^= true);
            l.section(tr("Good to know"));
            l.note(tr("Type a sum to calculate it, “timer 10” to start a timer, “yt”, “gh”, “wiki” or “maps” and a few words to search there."));
        }
        Page::Alerts => {
            l.section(tr("Notifications"));
            l.toggle(tr("Do not disturb"), tr("New ones wait quietly in the home panel"), cfg.alerts.do_not_disturb, |c| c.alerts.do_not_disturb ^= true);
            l.toggle(tr("Show in the pill"), "", cfg.alerts.in_pill, |c| c.alerts.in_pill ^= true);
            l.pick(tr("For how long"), "", picks!(cfg.alerts.seconds, alerts.seconds; "4 s" => 4, "6 s" => 6, "10 s" => 10, "20 s" => 20));
            l.toggle(tr("Offer login codes"), tr("A code from a message is one click from the clipboard"), cfg.alerts.codes, |c| c.alerts.codes ^= true);
            l.toggle(tr("Screenshots"), tr("They wait in the pill for a moment, to be dragged where you need them"), cfg.alerts.shots, |c| c.alerts.shots ^= true);
            l.section("T3 Code");
            l.pick(
                tr("Agents"),
                if st.found.t3.is_some() { tr("The pill tells, a click opens the thread") } else { tr("T3 Code is not on this computer") },
                picks!(cfg.alerts.agents, alerts.agents; tr("Off") => Agents::Off, tr("When needed") => Agents::Needed, tr("Also when done") => Agents::All),
            );
            l.section(tr("From other programs"));
            for id in &cfg.alerts.muted {
                let k = id.clone();
                l.button(&st.app_name(id), tr("Muted"), tr("Unmute"), Act::Set(Rc::new(move |c| c.alerts.muted.retain(|x| *x != k))));
            }
            if st.notes_denied {
                l.button(tr("Windows is not sharing notifications"), tr("Allow access in Windows settings"), tr("Open settings"), Act::Url("ms-settings:privacy-notifications".into()));
            }
            l.button(tr("Windows shows its own banners too"), tr("You can switch them off there"), tr("Open settings"), Act::Url("ms-settings:notifications".into()));
        }
        Page::Keys => {
            l.section(tr("Taken over from Windows"));
            l.toggle(tr("Windows key"), tr("Start, Win+1–9, Win+A, Win+B, Win+S"), cfg.general.win_key, |c| c.general.win_key ^= true);
            l.toggle("Alt+Tab", tr("Live window switcher; type to filter, Del closes"), cfg.general.alt_tab, |c| c.general.alt_tab ^= true);
            l.toggle(tr("Volume keys"), tr("The pill shows the volume instead of the Windows bubble"), cfg.general.media_keys, |c| c.general.media_keys ^= true);
            l.toggle(
                "Win+V",
                if cfg.feeds.clipboard { tr("What you copied, with pictures and a search") } else { tr("Needs “Remember what I copy”, under Privacy") },
                cfg.general.clips_key,
                |c| c.general.clips_key ^= true,
            );
            l.section(tr("All shortcuts"));
            for (k, t) in [
                ("Win", tr("Start and search")),
                ("Win + 1…9", tr("Open or switch to an app on the bar")),
                ("Win + Shift + 1…9", tr("New window of that app")),
                ("Win + A", tr("Quick settings")),
                ("Win + B", tr("Apps in the background")),
                ("Win + V", tr("What you copied")),
                ("Alt + Tab", tr("Switch windows")),
                ("Ctrl + ↵", tr("Open a result as administrator")),
                ("Esc", tr("Close")),
            ] {
                if let Some(q) = l.row(t, "", 190.0) {
                    let w = l.ui.p.measure(k, 12.5, 600) + 20.0;
                    let r = rect(q.right() - w, q.cy() - 13.0, w, 26.0);
                    l.ui.p.fill(r, 8.0, l.ui.c.track);
                    l.ui.center(k, r, 12.5, 600, l.ui.c.dim);
                }
            }
            l.note(tr("While a window that runs as administrator is in front, Windows keeps these keys to itself."));
        }
        Page::Ai => {
            l.section(tr("Where the numbers come from"));
            match st.found.t3 {
                Some(n) => {
                    let sub = format!("{} {}", tr("Found:"), plural(n as u64, "account with limits", "accounts with limits", ["konto z limitami", "konta z limitami", "kont z limitami"]));
                    l.toggle("T3 Code", &sub, cfg.ai.t3, |c| c.ai.t3 ^= true)
                }
                None => {
                    l.row("T3 Code", tr("Not on this PC. It knows the limits of all accounts you use in it"), 0.0);
                }
            }
            if st.claude_ready {
                l.row("Claude Code", tr("Connected: limits update while you use it"), 0.0);
            } else {
                l.button("Claude Code", tr("Reads your limits from its status line, never your account"), tr("Connect"), Act::ClaudeSetup);
            }
            l.toggle("Codex", tr("Reads what it writes down on this PC"), cfg.ai.codex, |c| c.ai.codex ^= true);
            for (i, s) in cfg.ai.sources.iter().enumerate() {
                let name = if s.starts_with("https://") { short_url(s) } else { smooth_platform::util::file_stem(s) };
                let sub = match st.found.own.get(i) {
                    Some(0) => tr("No limits in there").to_string(),
                    Some(n) => plural(*n as u64, "account with limits", "accounts with limits", ["konto z limitami", "konta z limitami", "kont z limitami"]),
                    None => String::new(),
                };
                let gone = s.clone();
                l.button(&name, &sub, tr("Remove"), Act::Set(Rc::new(move |c| c.ai.sources.retain(|x| *x != gone))));
            }
            l.field(tr("Something else"), tr("A JSON file or an https:// address"), Field::Limits, "C:\\…\\limits.json");
            l.button(tr("Example of such a file"), tr("Any program or script can write one"), tr("Copy"), Act::Copy(EXAMPLE.into()));
            if !st.accounts.is_empty() {
                l.section(tr("Accounts"));
                for (p, seat) in st.accounts.iter().zip(seats(&cfg.ai, &st.accounts)) {
                    let used = p.main(cfg.ai.number, utc(st)).map_or(String::new(), |w| limit(&cfg.ai, w.used));
                    let sub = if p.maker == p.name { used } else { format!("{}, {used}", p.maker) };
                    let to = |s: Seat| -> Change {
                        let id = p.id.clone();
                        Rc::new(move |c: &mut Config| {
                            c.ai.accounts.insert(id.clone(), s);
                        })
                    };
                    l.pick(&p.name, &sub, &[(tr("On the bar"), Seat::Bar), (tr("In the panel"), Seat::Panel), (tr("Hidden"), Seat::Hidden)].map(|(n, s)| (n, seat == s, to(s))));
                }
            }
            l.section(tr("On the bar"));
            l.pick(
                tr("How much to show"),
                tr("A click always shows everything"),
                picks!(cfg.ai.detail, ai.detail; tr("Only rings") => Detail::Rings, tr("Numbers") => Detail::Numbers, tr("Names too") => Detail::Names),
            );
            l.pick(tr("Numbers and rings show"), "", picks!(cfg.ai.count, ai.count; tr("What is left") => Count::Left, tr("What is used") => Count::Used));
            l.pick(tr("Which limit"), "", picks!(cfg.ai.number, ai.number; tr("The most used") => Number::Fullest, tr("Session") => Number::Session, tr("Week") => Number::Week));
            let on = cfg.bar.order.contains(&Island::Ai);
            l.switch(tr("Show this island"), "", on, Act::Set(Rc::new(move |c| if on { c.bar.order.retain(|x| *x != Island::Ai) } else { c.bar.order.push(Island::Ai) })));
            l.section(tr("Notifications"));
            l.toggle(tr("Tell me about my limits"), tr("When one is nearly used up, and when it is back"), cfg.ai.warn, |c| c.ai.warn ^= true);
        }
        Page::Feeds => {
            l.section(tr("Weather"));
            match &cfg.weather.town {
                Some(t) => l.button(&t.name, &t.region, tr("Remove"), Act::Set(Rc::new(|c| c.weather.town = None))),
                None => {
                    l.field(tr("Town"), tr("Weather comes from Open-Meteo once you choose one"), Field::Town, tr("Search for a town"));
                    for t in st.towns.iter().take(6) {
                        l.button(&t.name, &t.region, tr("Choose"), Act::Town(t.clone()));
                    }
                }
            }
            l.pick(tr("Units"), "", picks!(cfg.weather.units, weather.units; "°C" => Units::Celsius, "°F" => Units::Fahrenheit));
            l.section(tr("Calendars"));
            for (i, u) in cfg.feeds.calendars.iter().enumerate() {
                l.button(
                    &short_url(u),
                    tr("Refreshes every half hour"),
                    tr("Remove"),
                    Act::Set(Rc::new(move |c| {
                        if i < c.feeds.calendars.len() {
                            c.feeds.calendars.remove(i);
                        }
                    })),
                );
            }
            l.field(tr("Add a calendar"), tr("Private .ics address from Google, Outlook or Apple"), Field::Calendar, "https://…");
            l.section(tr("Accounts"));
            l.field("GitHub", tr("Shows public contributions of this user"), Field::Github, tr("User name"));
        }
        Page::Privacy => {
            l.section(tr("What stays here"));
            l.note(tr("There is no account and no tracking. Notes, codes, clipboard and screen time live in one folder on this PC and are never sent anywhere."));
            l.toggle(tr("Remember what I copy"), tr("Passwords from password managers are always skipped"), cfg.feeds.clipboard, |c| c.feeds.clipboard ^= true);
            l.section(tr("What goes online"));
            l.note(tr("GitHub is asked for new versions, unless you switch that off. The rest only if you switch it on: weather (Open-Meteo), calendars at the addresses you add, public contributions from GitHub. Web searches open in your browser."));
            l.button(tr("Your data"), "", tr("Open folder"), Act::Url(smooth_platform::util::data_dir().to_string_lossy().into_owned()));
        }
        Page::About => {
            l.section(smooth_core::APP);
            let u = &st.update;
            let title = format!("{} {}", tr("Version"), Version::own());
            let last = || u.looked.map_or(String::new(), |t| format!("{} {}", tr("looked at"), st.clock(minutes(t))));
            match (&u.stage, u.newer()) {
                (Stage::Fetching(_) | Stage::Ready, _) => drop(l.row(&title, tr("Fetching the new version"), 0.0)),
                (_, Some(r)) => l.button(&title, &tr("Tusky {} is here").replace("{}", &r.version.to_string()), tr("See what is new"), Act::Open(What::Update)),
                (Stage::Looking, _) => drop(l.row(&title, tr("Looking for a new version…"), 0.0)),
                (Stage::Failed(e), _) => l.button(&title, e, tr("Look again"), Act::LookForUpdate),
                (Stage::Rest, None) if u.looked.is_some() => l.button(&title, &format!("{} · {}", tr("This is the newest version"), last()), tr("Look again"), Act::LookForUpdate),
                (Stage::Rest, None) => l.button(&title, "", tr("Look for a new one"), Act::LookForUpdate),
            }
            l.toggle(tr("Look for new versions"), tr("Asks GitHub a few times a day; nothing is installed by itself"), cfg.general.updates, |c| c.general.updates ^= true);
            l.note(tr("Free software under the GPL 3.0 licence. An independent project, not connected with Microsoft."));
            l.button(tr("Quit"), tr("The Windows taskbar comes back at once"), tr("Quit"), Act::Quit);
        }
    }
}

/// Limits from anywhere, in the format of `usage::own`.
const EXAMPLE: &str = r#"{"name": "Budget", "windows": [{"label": "Tokens", "used": 40, "of": 200, "resets_at": "2027-02-01", "minutes": 43200}]}"#;

fn swatches(l: &mut List, title: &str, sub: &str, cur: &str, auto: Color, choices: &[&str], set: fn(&mut Look, String)) {
    let Some(q) = l.row(title, sub, 290.0) else { return };
    let c = l.ui.c;
    let mut x = q.right();
    for hex in choices.iter().rev() {
        let r = rect(x - 28.0, q.cy() - 13.0, 26.0, 26.0);
        x -= 31.0;
        let col = Color::parse(hex).unwrap_or(auto);
        l.ui.p.circle(r.cx(), r.cy(), 10.0, col);
        if hex.is_empty() {
            l.ui.center("A", r, 11.0, 600, if col.luminance() > 0.4 { Color::BLACK } else { Color::WHITE });
        }
        if *hex == cur {
            l.ui.p.ring(r.cx(), r.cy(), 12.6, 1.8, 1.0, c.text, c.text);
        }
        let v = hex.to_string();
        let name = if hex.is_empty() { tr("Automatic") } else { hex };
        let spot = l.ui.spot(r, title, 13.0, Act::Set(Rc::new(move |c| set(&mut c.look, v.clone()))));
        spot.role = Role::Radio(*hex == cur);
        spot.detail = name.into();
    }
}

fn short_url(u: &str) -> String {
    let host = u.split("//").nth(1).unwrap_or(u).split('/').next().unwrap_or(u);
    format!("{host}/…")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn studio_groups_cover_all_pages_and_fit_dpi_heights() {
        let grouped: Vec<Page> = Page::STUDIO.into_iter().chain(Page::SHELL).chain(Page::SYSTEM).collect();
        assert_eq!(grouped.as_slice(), &Page::ALL);
        assert_eq!(Page::STUDIO.len(), 8);
        assert!(Page::STUDIO.iter().all(|p| is_studio(*p)));
        assert!(!is_studio(Page::General) && !is_studio(Page::About));
        for h in [540.0, 630.0, 660.0, 800.0] {
            let rh = nav_row_h(h);
            assert!((24.0..=31.0).contains(&rh));
        }
    }
}
