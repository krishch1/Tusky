//! Built-in static bar and look presets spanning glass styles, motion, layout zones, and palettes.
use crate::config::{Config, Edge, Glass, Hide, Island, MotionSpeed, MotionStyle, Theme, Zone};
use crate::layout::{DEFAULT_EDGE_MARGIN, DEFAULT_ICON_SIZE, DEFAULT_ISLAND_GAP};

#[derive(Clone, Copy, Debug)]
pub struct Preset {
    pub id: &'static str,
    pub name: &'static str,
    pub summary: &'static str,
    pub edge: Edge,
    pub hide: Hide,
    pub icon_size: f32,
    pub island_gap: f32,
    pub edge_margin: f32,
    pub magnify: bool,
    pub split_status: bool,
    pub island: bool,
    pub order: &'static [Island],
    pub zones: &'static [(Island, Zone)],
    pub theme: Theme,
    pub glass: Glass,
    pub tint: f32,
    pub accent: &'static str,
    pub style: MotionStyle,
    pub speed: MotionSpeed,
    pub album_colour: bool,
}

use Island::*;
use Zone::{Left, Right};

pub const ALL: &[Preset] = &[
    Preset {
        id: "tusky-default",
        name: "Tusky Default",
        summary: "Centered floating glass islands with wallpaper accent",
        edge: Edge::Bottom,
        hide: Hide::Never,
        icon_size: DEFAULT_ICON_SIZE,
        island_gap: DEFAULT_ISLAND_GAP,
        edge_margin: DEFAULT_EDGE_MARGIN,
        magnify: true,
        split_status: false,
        island: true,
        order: &[Disk, Memory, Cpu, Status, Pill, Apps, Ai],
        zones: &[],
        theme: Theme::Auto,
        glass: Glass::Live,
        tint: 0.62,
        accent: "",
        style: MotionStyle::Springy,
        speed: MotionSpeed::Normal,
        album_colour: true,
    },
    Preset {
        id: "liquid-glass-dock",
        name: "Liquid Glass Dock",
        summary: "Clear frosted floating dock with large icons and snappy bounce",
        edge: Edge::Bottom,
        hide: Hide::Never,
        icon_size: 36.0,
        island_gap: 8.0,
        edge_margin: 14.0,
        magnify: true,
        split_status: true,
        island: false,
        order: &[Pill, Apps, Weather, Connection, Volume, Battery, Clock],
        zones: &[(Pill, Left), (Weather, Right), (Connection, Right), (Volume, Right), (Battery, Right), (Clock, Right)],
        theme: Theme::Auto,
        glass: Glass::Live,
        tint: 0.30,
        accent: "",
        style: MotionStyle::Springy,
        speed: MotionSpeed::Snappy,
        album_colour: true,
    },
    Preset {
        id: "macos-top-split",
        name: "macOS Top Split",
        summary: "Slim top menu bar with centered clock and crisp calm motion",
        edge: Edge::Top,
        hide: Hide::Never,
        icon_size: 22.0,
        island_gap: 6.0,
        edge_margin: 4.0,
        magnify: false,
        split_status: true,
        island: false,
        order: &[Apps, Pill, Clock, Weather, Connection, Volume, Battery],
        zones: &[(Apps, Left), (Pill, Left), (Weather, Right), (Connection, Right), (Volume, Right), (Battery, Right)],
        theme: Theme::Auto,
        glass: Glass::Live,
        tint: 0.50,
        accent: "",
        style: MotionStyle::Calm,
        speed: MotionSpeed::Snappy,
        album_colour: true,
    },
    Preset {
        id: "windows-classic",
        name: "Windows 11 Classic",
        summary: "Flush taskbar layout with Fluent blue accent and steady spacing",
        edge: Edge::Bottom,
        hide: Hide::Never,
        icon_size: 26.0,
        island_gap: 4.0,
        edge_margin: 0.0,
        magnify: false,
        split_status: true,
        island: false,
        order: &[Apps, Pill, Weather, Connection, Volume, Battery, Clock],
        zones: &[(Apps, Left), (Weather, Right), (Connection, Right), (Volume, Right), (Battery, Right), (Clock, Right)],
        theme: Theme::Auto,
        glass: Glass::Live,
        tint: 0.78,
        accent: "#60cdff",
        style: MotionStyle::Calm,
        speed: MotionSpeed::Normal,
        album_colour: false,
    },
    Preset {
        id: "catppuccin-mocha",
        name: "Catppuccin Mocha",
        summary: "Three dark island groups with soft mauve accent",
        edge: Edge::Bottom,
        hide: Hide::Never,
        icon_size: 28.0,
        island_gap: 8.0,
        edge_margin: 10.0,
        magnify: true,
        split_status: true,
        island: false,
        order: &[Cpu, Memory, Pill, Apps, Connection, Volume, Battery, Clock],
        zones: &[(Cpu, Left), (Memory, Left), (Connection, Right), (Volume, Right), (Battery, Right), (Clock, Right)],
        theme: Theme::Dark,
        glass: Glass::Live,
        tint: 0.72,
        accent: "#cba6f7",
        style: MotionStyle::Springy,
        speed: MotionSpeed::Normal,
        album_colour: false,
    },
    Preset {
        id: "tokyo-night-dev",
        name: "Tokyo Night Dev",
        summary: "Compact top telemetry bar with CPU, RAM, disk, network and AI",
        edge: Edge::Top,
        hide: Hide::Never,
        icon_size: 22.0,
        island_gap: 6.0,
        edge_margin: 6.0,
        magnify: false,
        split_status: true,
        island: false,
        order: &[Apps, Ai, Pill, Cpu, Memory, Disk, Network, Connection, Volume, Clock],
        zones: &[(Apps, Left), (Ai, Left), (Cpu, Right), (Memory, Right), (Disk, Right), (Network, Right), (Connection, Right), (Volume, Right), (Clock, Right)],
        theme: Theme::Dark,
        glass: Glass::Wallpaper,
        tint: 0.68,
        accent: "#7aa2f7",
        style: MotionStyle::Calm,
        speed: MotionSpeed::Snappy,
        album_colour: false,
    },
    Preset {
        id: "obsidian-minimal",
        name: "Obsidian Minimal",
        summary: "Auto-hiding matte dark bar with warm gold highlights",
        edge: Edge::Bottom,
        hide: Hide::Covered,
        icon_size: 24.0,
        island_gap: 10.0,
        edge_margin: 8.0,
        magnify: false,
        split_status: true,
        island: false,
        order: &[Pill, Apps, Battery, Clock],
        zones: &[(Pill, Left), (Battery, Right), (Clock, Right)],
        theme: Theme::Dark,
        glass: Glass::Solid,
        tint: 0.90,
        accent: "#e5c07b",
        style: MotionStyle::Calm,
        speed: MotionSpeed::Snappy,
        album_colour: false,
    },
    Preset {
        id: "nordic-frost",
        name: "Nordic Frost",
        summary: "Light icy top bar with relaxed motion and centered clock",
        edge: Edge::Top,
        hide: Hide::Never,
        icon_size: 24.0,
        island_gap: 10.0,
        edge_margin: 8.0,
        magnify: false,
        split_status: true,
        island: false,
        order: &[Apps, Weather, Clock, Connection, Volume, Battery, Pill],
        zones: &[(Apps, Left), (Connection, Right), (Volume, Right), (Battery, Right), (Pill, Right)],
        theme: Theme::Light,
        glass: Glass::Live,
        tint: 0.58,
        accent: "#88c0d0",
        style: MotionStyle::Calm,
        speed: MotionSpeed::Relaxed,
        album_colour: false,
    },
    Preset {
        id: "cyberpunk-neon",
        name: "Cyberpunk Neon",
        summary: "High-contrast dark solid dock with magenta glow and telemetry",
        edge: Edge::Bottom,
        hide: Hide::Never,
        icon_size: 30.0,
        island_gap: 10.0,
        edge_margin: 12.0,
        magnify: true,
        split_status: true,
        island: false,
        order: &[Cpu, Network, Ai, Pill, Apps, Connection, Volume, Clock],
        zones: &[(Cpu, Left), (Network, Left), (Ai, Left), (Connection, Right), (Volume, Right), (Clock, Right)],
        theme: Theme::Dark,
        glass: Glass::Solid,
        tint: 0.86,
        accent: "#ff2a85",
        style: MotionStyle::Springy,
        speed: MotionSpeed::Snappy,
        album_colour: false,
    },
    Preset {
        id: "rose-pine-zen",
        name: "Rosé Pine Zen",
        summary: "Auto-hiding wide-spaced dock with calm rose-gold accents",
        edge: Edge::Bottom,
        hide: Hide::Covered,
        icon_size: 24.0,
        island_gap: 12.0,
        edge_margin: 14.0,
        magnify: true,
        split_status: true,
        island: false,
        order: &[Pill, Apps, Battery, Connection, Clock],
        zones: &[(Battery, Right), (Connection, Right), (Clock, Right)],
        theme: Theme::Dark,
        glass: Glass::Wallpaper,
        tint: 0.56,
        accent: "#ebbcba",
        style: MotionStyle::Calm,
        speed: MotionSpeed::Relaxed,
        album_colour: false,
    },
];

impl Preset {
    pub fn apply(&self, cfg: &mut Config) {
        cfg.bar.edge = self.edge;
        cfg.bar.hide = self.hide;
        cfg.bar.icon_size = self.icon_size;
        cfg.bar.island_gap = self.island_gap;
        cfg.bar.edge_margin = self.edge_margin;
        cfg.bar.magnify = self.magnify;
        cfg.bar.split_status = self.split_status;
        cfg.bar.island.enabled = self.island;
        cfg.bar.order = self.order.to_vec();
        cfg.bar.zones = self.zones.iter().copied().filter(|(_, z)| *z != Zone::Center).collect();
        cfg.look.theme = self.theme;
        cfg.look.glass = self.glass;
        cfg.look.tint = self.tint;
        cfg.look.accent = self.accent.into();
        cfg.look.style = self.style;
        cfg.look.speed = self.speed;
        cfg.look.album_colour = self.album_colour;
        cfg.repair();
    }
    pub fn matches(&self, cfg: &Config) -> bool {
        let b = &cfg.bar;
        let l = &cfg.look;
        b.edge == self.edge
            && b.hide == self.hide
            && b.icon_size == self.icon_size
            && b.island_gap == self.island_gap
            && b.edge_margin == self.edge_margin
            && b.magnify == self.magnify
            && b.split_status == self.split_status
            && b.island.enabled == self.island
            && b.order.as_slice() == self.order
            && b.zones.len() == self.zones.len()
            && self.zones.iter().all(|(i, z)| b.zone(*i) == *z)
            && l.theme == self.theme
            && l.glass == self.glass
            && (l.tint - self.tint).abs() < 1e-4
            && l.accent == self.accent
            && l.style == self.style
            && l.speed == self.speed
            && l.album_colour == self.album_colour
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::color::Color;
    use crate::config::Lang;

    #[test]
    fn every_preset_applies_cleanly_matches_and_preserves_user_data() {
        let mut base = Config::default();
        base.general.name = "Ada".into();
        base.general.language = Lang::Pl;
        base.general.win_key = false;
        base.bar.pins = Some(vec!["app.one".into()]);
        base.bar.hidden_apps = vec!["app.hidden".into()];
        base.bar.icons.insert("app.one".into(), "C:\\icon.png".into());
        base.feeds.github = "ada".into();

        assert_eq!(ALL.len(), 10);
        assert!(ALL[0].matches(&Config::default()));

        for p in ALL {
            if !p.accent.is_empty() {
                assert!(Color::parse(p.accent).is_some(), "invalid accent color in preset {}: {}", p.id, p.accent);
            }
            let mut c = base.clone();
            p.apply(&mut c);
            assert!(p.matches(&c), "preset {} did not match after apply", p.id);
            let mut repaired = c.clone();
            repaired.repair();
            assert_eq!(repaired, c, "preset {} changed under repair()", p.id);
            // User data survives preset switching.
            assert_eq!(c.general.name, "Ada");
            assert_eq!(c.general.language, Lang::Pl);
            assert!(!c.general.win_key);
            assert_eq!(c.bar.pins.as_deref(), Some(&["app.one".to_string()][..]));
            assert_eq!(c.bar.hidden_apps, vec!["app.hidden".to_string()]);
            assert_eq!(c.bar.icons.get("app.one").map(String::as_str), Some("C:\\icon.png"));
            assert_eq!(c.feeds.github, "ada");
            // Modifying one preset field stops it from matching.
            c.bar.edge_margin = if p.edge_margin == 0.0 { 1.0 } else { 0.0 };
            assert!(!p.matches(&c), "preset {} still matched after edit", p.id);
            // Preset labels and descriptions must have Polish translations.
            assert!(crate::i18n::known(p.name), "missing translation for preset name: {}", p.name);
            assert!(crate::i18n::known(p.summary), "missing translation for preset summary: {}", p.summary);
        }
    }
}
