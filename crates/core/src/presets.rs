//! Built-in static bar and look presets inspired by popular Windows/Linux bar layouts.
use crate::config::{Config, Edge, Glass, Hide, Island, Theme, Zone};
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
    pub split_status: bool,
    pub order: &'static [Island],
    pub zones: &'static [(Island, Zone)],
    pub theme: Theme,
    pub glass: Glass,
    pub tint: f32,
    pub accent: &'static str,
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
        split_status: false,
        order: &[Disk, Memory, Cpu, Status, Pill, Apps, Ai],
        zones: &[],
        theme: Theme::Auto,
        glass: Glass::Live,
        tint: 0.62,
        accent: "",
    },
    Preset {
        id: "docklike-glass",
        name: "DockLike Glass",
        summary: "Floating dock with clearer blur, larger icons and right status",
        edge: Edge::Bottom,
        hide: Hide::Never,
        icon_size: 32.0,
        island_gap: 6.0,
        edge_margin: 14.0,
        split_status: true,
        order: &[Pill, Apps, Connection, Volume, Battery, Clock],
        zones: &[(Connection, Right), (Volume, Right), (Battery, Right), (Clock, Right)],
        theme: Theme::Auto,
        glass: Glass::Live,
        tint: 0.42,
        accent: "",
    },
    Preset {
        id: "windows-classic",
        name: "Windows Classic",
        summary: "Apps on the left, pill centered, status pinned right",
        edge: Edge::Bottom,
        hide: Hide::Never,
        icon_size: 26.0,
        island_gap: 4.0,
        edge_margin: 2.0,
        split_status: true,
        order: &[Apps, Pill, Weather, Connection, Volume, Battery, Clock],
        zones: &[(Apps, Left), (Weather, Right), (Connection, Right), (Volume, Right), (Battery, Right), (Clock, Right)],
        theme: Theme::Auto,
        glass: Glass::Live,
        tint: 0.72,
        accent: "#7aa2f7",
    },
    Preset {
        id: "top-split",
        name: "Top Split",
        summary: "Waybar and macOS-inspired top bar with a centered clock",
        edge: Edge::Top,
        hide: Hide::Never,
        icon_size: 24.0,
        island_gap: 6.0,
        edge_margin: 4.0,
        split_status: true,
        order: &[Apps, Pill, Clock, Weather, Connection, Volume, Battery],
        zones: &[(Apps, Left), (Pill, Left), (Weather, Right), (Connection, Right), (Volume, Right), (Battery, Right)],
        theme: Theme::Auto,
        glass: Glass::Live,
        tint: 0.58,
        accent: "",
    },
    Preset {
        id: "adaptive-islands",
        name: "Adaptive Islands",
        summary: "Three grouped islands in a Catppuccin Mocha palette",
        edge: Edge::Bottom,
        hide: Hide::Never,
        icon_size: 26.0,
        island_gap: 8.0,
        edge_margin: 10.0,
        split_status: true,
        order: &[Cpu, Memory, Pill, Apps, Connection, Volume, Battery, Clock],
        zones: &[(Cpu, Left), (Memory, Left), (Connection, Right), (Volume, Right), (Battery, Right), (Clock, Right)],
        theme: Theme::Dark,
        glass: Glass::Live,
        tint: 0.68,
        accent: "#cba6f7",
    },
    Preset {
        id: "dev-telemetry",
        name: "Developer Telemetry",
        summary: "Compact Tokyo Night top bar with CPU, memory, disk and AI",
        edge: Edge::Top,
        hide: Hide::Never,
        icon_size: 22.0,
        island_gap: 6.0,
        edge_margin: 6.0,
        split_status: true,
        order: &[Apps, Cpu, Memory, Disk, Ai, Pill, Network, Connection, Volume, Battery, Clock],
        zones: &[(Apps, Left), (Network, Right), (Connection, Right), (Volume, Right), (Battery, Right), (Clock, Right)],
        theme: Theme::Dark,
        glass: Glass::Wallpaper,
        tint: 0.65,
        accent: "#7aa2f7",
    },
    Preset {
        id: "calm-minimal",
        name: "Calm Minimal",
        summary: "Auto-hiding Rosé Pine bar with only the essentials",
        edge: Edge::Bottom,
        hide: Hide::Covered,
        icon_size: 24.0,
        island_gap: 10.0,
        edge_margin: 10.0,
        split_status: true,
        order: &[Pill, Apps, Battery, Connection, Clock],
        zones: &[(Battery, Right), (Connection, Right), (Clock, Right)],
        theme: Theme::Dark,
        glass: Glass::Live,
        tint: 0.55,
        accent: "#c4a7e7",
    },
];

impl Preset {
    pub fn apply(&self, cfg: &mut Config) {
        cfg.bar.edge = self.edge;
        cfg.bar.hide = self.hide;
        cfg.bar.icon_size = self.icon_size;
        cfg.bar.island_gap = self.island_gap;
        cfg.bar.edge_margin = self.edge_margin;
        cfg.bar.split_status = self.split_status;
        cfg.bar.order = self.order.to_vec();
        cfg.bar.zones = self.zones.iter().copied().filter(|(_, z)| *z != Zone::Center).collect();
        cfg.look.theme = self.theme;
        cfg.look.glass = self.glass;
        cfg.look.tint = self.tint;
        cfg.look.accent = self.accent.into();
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
            && b.split_status == self.split_status
            && b.order.as_slice() == self.order
            && b.zones.len() == self.zones.len()
            && self.zones.iter().all(|(i, z)| b.zone(*i) == *z)
            && l.theme == self.theme
            && l.glass == self.glass
            && (l.tint - self.tint).abs() < 1e-4
            && l.accent == self.accent
    }
}

#[cfg(test)]
mod tests {
    use super::*;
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

        assert_eq!(ALL.len(), 7);
        assert!(ALL[0].matches(&Config::default()));

        for p in ALL {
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
