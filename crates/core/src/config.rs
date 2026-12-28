//! Settings. One TOML file; anything missing or wrong falls back to its default.
use crate::color::Color;
use crate::feeds::Town;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::Path;

macro_rules! choice {
    ($(#[$m:meta])* $n:ident { $($v:ident),+ }) => {
        $(#[$m])*
        #[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
        #[serde(rename_all = "kebab-case")]
        pub enum $n { #[default] $($v),+ }
        impl $n { pub const ALL: &'static [$n] = &[$($n::$v),+]; }
    };
}

choice!(Edge { Bottom, Top });
choice!(
    /// Which horizontal side of the bar an island belongs to.
    Zone { Center, Left, Right }
);
choice!(
    /// When the bar leaves by itself.
    Hide { Never, Covered, Always }
);
choice!(
    /// Which limit of an account stands for all of them.
    Number { Fullest, Session, Week }
);
choice!(
    /// What the numbers and rings of the AI limits stand for.
    Count { Left, Used }
);
choice!(
    /// How much of the AI limits the bar shows: only rings, one inside the other, or also words.
    Detail { Rings, Numbers, Names }
);
choice!(
    /// Which news of the agents in T3 Code the pill tells: none, only when one cannot go on alone, or also when one is done.
    Agents { Off, Needed, All }
);
choice!(
    /// Where an AI account is shown.
    Seat { Bar, Panel, Hidden }
);
choice!(Glass { Live, Wallpaper, Solid });
choice!(Theme { Dark, Light, Auto });
choice!(MotionStyle { Springy, Calm });
choice!(MotionSpeed { Normal, Relaxed, Snappy });
choice!(MotionPreset { Fluid, Snappy, Elastic, Cinematic, Minimal });
choice!(Clock { Auto, H24, H12 });
choice!(Units { Celsius, Fahrenheit });
choice!(Lang { Auto, En, Pl });
choice!(Size { Normal, Small, Large, Larger });
choice!(Engine { Google, DuckDuckGo, Bing, Brave });

impl Size {
    pub fn factor(self) -> f32 {
        match self {
            Size::Small => 0.88,
            Size::Normal => 1.0,
            Size::Large => 1.14,
            Size::Larger => 1.3,
        }
    }
}

impl Engine {
    pub fn url(self, q: &str) -> String {
        let base = match self {
            Engine::Google => "https://www.google.com/search?q=",
            Engine::DuckDuckGo => "https://duckduckgo.com/?q=",
            Engine::Bing => "https://www.bing.com/search?q=",
            Engine::Brave => "https://search.brave.com/search?q=",
        };
        format!("{base}{}", crate::search::encode(q))
    }
    pub fn name(self) -> &'static str {
        match self {
            Engine::Google => "Google",
            Engine::DuckDuckGo => "DuckDuckGo",
            Engine::Bing => "Bing",
            Engine::Brave => "Brave",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Island {
    Status,
    Pill,
    Apps,
    Memory,
    Cpu,
    Disk,
    Network,
    Ai,
    Github,
    ScreenTime,
    Wallpaper,
    Clock,
    Battery,
    Connection,
    Volume,
    Weather,
}

impl Island {
    pub const ALL: &'static [Island] = &[
        Island::Status,
        Island::Pill,
        Island::Apps,
        Island::Memory,
        Island::Cpu,
        Island::Disk,
        Island::Network,
        Island::Ai,
        Island::Github,
        Island::ScreenTime,
        Island::Wallpaper,
        Island::Clock,
        Island::Battery,
        Island::Connection,
        Island::Volume,
        Island::Weather,
    ];
    pub const SPLIT_STATUS: &'static [Island] = &[Island::Weather, Island::Connection, Island::Volume, Island::Battery, Island::Clock];
    /// Status items shown only when `bar.split_status` is enabled.
    pub fn is_split_status(self) -> bool {
        matches!(self, Island::Clock | Island::Battery | Island::Connection | Island::Volume | Island::Weather)
    }
    /// The pill, apps, and clock (or grouped status) stay on the bar during overflow.
    pub fn fixed(self) -> bool {
        matches!(self, Island::Pill | Island::Apps | Island::Status | Island::Clock)
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    pub general: General,
    pub look: Look,
    pub bar: Bar,
    pub home: Home,
    pub weather: WeatherCfg,
    pub search: SearchCfg,
    pub alerts: Alerts,
    pub games: Games,
    pub feeds: Feeds,
    pub ai: Ai,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct General {
    pub language: Lang,
    pub name: String,
    pub size: Size,
    pub replace_taskbar: bool,
    pub win_key: bool,
    pub alt_tab: bool,
    pub media_keys: bool,
    /// Win+V opens our list of copied things.
    pub clips_key: bool,
    pub clock: Clock,
    pub week_starts_monday: bool,
    pub welcomed: bool,
    /// Ask GitHub for new versions.
    pub updates: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Look {
    pub theme: Theme,
    pub glass: Glass,
    /// 0.3 (clear) – 0.95 (nearly solid).
    pub tint: f32,
    pub blur: f32,
    pub saturation: f32,
    pub opacity: f32,
    pub rim: f32,
    pub corner_rounding: f32,
    pub shadow_softness: f32,
    pub shadow_intensity: f32,
    pub shadow_elevation: f32,
    /// `#rrggbb`; empty follows the wallpaper.
    pub accent: String,
    pub foreground: String,
    pub border: String,
    pub font: String,
    pub style: MotionStyle,
    pub speed: MotionSpeed,
    pub motion_preset: MotionPreset,
    /// Multiplier for spring frequency (`STIFFNESS_RANGE`).
    pub motion_stiffness: f32,
    /// Multiplier for damping ratio (`DAMPING_RANGE`).
    pub motion_damping: f32,
    /// Multiplier for motion speed (`SPEED_RANGE`).
    pub motion_speed: f32,
    pub marquee: bool,
    pub album_colour: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct TuskyIsland {
    pub enabled: bool,
    pub clock: bool,
    pub media: bool,
    pub volume: bool,
    pub charging: bool,
    pub timer: bool,
    pub notifications: bool,
}

impl Default for TuskyIsland {
    fn default() -> Self {
        Self { enabled: true, clock: true, media: true, volume: true, charging: true, timer: true, notifications: true }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Bar {
    pub edge: Edge,
    pub order: Vec<Island>,
    pub all_screens: bool,
    pub hide: Hide,
    /// Only while the bar never hides.
    pub reserve_space: bool,
    pub magnify: bool,
    pub magnification: f32,
    pub running_indicators: bool,
    pub labels: bool,
    /// App icon size in interface units (before display/UI scaling).
    pub icon_size: f32,
    pub icon_spacing: f32,
    pub padding: f32,
    /// Spacing between neighbouring islands in interface units.
    pub island_gap: f32,
    /// Distance between the bar and its screen edge in interface units.
    pub edge_margin: f32,
    /// Show Weather, Internet, Volume, Battery, and Clock as separate bar modules.
    pub split_status: bool,
    /// Dynamic Island-style pill mode and per-activity visibility.
    pub island: TuskyIsland,
    /// Zone overrides (`left` / `right`) per island; missing defaults to `center`.
    pub zones: BTreeMap<Island, Zone>,
    /// App ids. `None` until the first change: then the taskbar's own pins are used.
    pub pins: Option<Vec<String>>,
    pub hidden_apps: Vec<String>,
    pub icons: BTreeMap<String, String>,
    pub start_pins: Option<Vec<String>>,
}

macro_rules! studio_values {
    ($($name:ident => $section:ident.$field:ident, $range:expr, $default:expr;)+) => {
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub enum StudioValue { $($name,)+ }

        impl StudioValue {
            pub const ALL: &[Self] = &[$(Self::$name,)+];

            pub const fn range(self) -> (f32, f32) {
                match self { $(Self::$name => $range,)+ }
            }

            pub const fn default_value(self) -> f32 {
                match self { $(Self::$name => $default,)+ }
            }

            pub fn get(self, c: &Config) -> f32 {
                match self { $(Self::$name => c.$section.$field,)+ }
            }

            pub fn set(self, c: &mut Config, value: f32) {
                let value = crate::layout::clamp_step(value, self.range(), self.default_value());
                match self { $(Self::$name => c.$section.$field = value,)+ }
            }
        }
    };
}

studio_values! {
    Blur => look.blur, (0.0, 24.0), 0.0;
    Saturation => look.saturation, (0.0, 125.0), 100.0;
    Opacity => look.opacity, (40.0, 100.0), 100.0;
    Rim => look.rim, (0.0, 150.0), 100.0;
    CornerRounding => look.corner_rounding, (0.0, 130.0), 100.0;
    ShadowSoftness => look.shadow_softness, (50.0, 150.0), 100.0;
    ShadowIntensity => look.shadow_intensity, (0.0, 100.0), 100.0;
    ShadowElevation => look.shadow_elevation, (0.0, 200.0), 100.0;
    Padding => bar.padding, (10.0, 28.0), crate::layout::ICON_BAR_PAD;
    IconSpacing => bar.icon_spacing, (12.0, 30.0), crate::layout::ICON_SLOT_PAD;
    Magnification => bar.magnification, (0.0, 30.0), 18.0;
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Home {
    pub media: bool,
    pub timer: bool,
    pub stash: bool,
    pub todo: bool,
    pub notifications: bool,
    pub calendar: bool,
    pub focus_minutes: i64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct WeatherCfg {
    pub town: Option<Town>,
    pub units: Units,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SearchCfg {
    pub engine: Engine,
    pub files: bool,
    pub recent: bool,
    /// Every app below the pins in Start; without it the search still finds them.
    pub all_apps: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Alerts {
    pub do_not_disturb: bool,
    pub in_pill: bool,
    pub codes: bool,
    pub seconds: u32,
    pub agents: Agents,
    /// Screenshots wait in the pill for a moment, to be dragged somewhere.
    pub shots: bool,
    pub muted: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Games {
    pub step_aside: bool,
    pub exes: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Feeds {
    pub github: String,
    pub calendars: Vec<String>,
    pub clipboard: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Ai {
    /// Read what T3 Code knows.
    pub t3: bool,
    pub codex: bool,
    /// Files and https addresses with numbers of one's own.
    pub sources: Vec<String>,
    pub number: Number,
    pub count: Count,
    pub detail: Detail,
    pub warn: bool,
    /// By account. For the others see `usage::seats`.
    pub accounts: BTreeMap<String, Seat>,
}

impl Default for General {
    fn default() -> Self {
        Self {
            language: Lang::Auto,
            name: String::new(),
            size: Size::Normal,
            replace_taskbar: false,
            win_key: false,
            alt_tab: false,
            media_keys: false,
            clips_key: false,
            clock: Clock::Auto,
            week_starts_monday: true,
            welcomed: false,
            updates: false,
        }
    }
}
impl Default for Look {
    fn default() -> Self {
        Self {
            theme: Theme::Auto,
            glass: Glass::Live,
            tint: 0.62,
            blur: 0.0,
            saturation: 100.0,
            opacity: 100.0,
            rim: 100.0,
            corner_rounding: 100.0,
            shadow_softness: 100.0,
            shadow_intensity: 100.0,
            shadow_elevation: 100.0,
            accent: String::new(),
            foreground: String::new(),
            border: String::new(),
            font: String::new(),
            style: MotionStyle::Springy,
            speed: MotionSpeed::Normal,
            motion_preset: MotionPreset::Fluid,
            motion_stiffness: 1.0,
            motion_damping: 1.0,
            motion_speed: 1.0,
            marquee: true,
            album_colour: true,
        }
    }
}
impl Look {
    pub fn palette(&self, dark: bool, wallpaper_accent: crate::color::Color) -> crate::color::Palette {
        use crate::color::{Color, Palette};
        let mut p = Palette::new(dark, Color::parse(&self.accent).unwrap_or(wallpaper_accent), self.tint);
        if let Some(color) = Color::parse(&self.foreground) {
            let (mut lo, mut hi) = (0.0, 1.0);
            if color.contrast(p.solid) < 4.5 {
                for _ in 0..8 {
                    let mid = (lo + hi) / 2.0;
                    if color.mix(p.text, mid).contrast(p.solid) >= 4.5 {
                        hi = mid;
                    } else {
                        lo = mid;
                    }
                }
                p.text = color.mix(p.text, hi);
            } else {
                p.text = color;
            }
        }
        if let Some(color) = Color::parse(&self.border) {
            p.line = color.alpha(p.line.a.max(0.22));
            p.rim = color.alpha(p.rim.a.max(0.4));
        }
        p.rim.a = (p.rim.a * self.rim / 100.0).min(1.0);
        p
    }
}
impl Default for Bar {
    fn default() -> Self {
        use Island::*;
        Self {
            edge: Edge::Bottom,
            order: vec![Disk, Memory, Cpu, Status, Pill, Apps, Ai],
            all_screens: true,
            hide: Hide::Never,
            reserve_space: true,
            magnify: true,
            magnification: 18.0,
            running_indicators: true,
            labels: true,
            icon_size: crate::layout::DEFAULT_ICON_SIZE,
            icon_spacing: crate::layout::ICON_SLOT_PAD,
            padding: crate::layout::ICON_BAR_PAD,
            island_gap: crate::layout::DEFAULT_ISLAND_GAP,
            edge_margin: crate::layout::DEFAULT_EDGE_MARGIN,
            split_status: false,
            island: TuskyIsland::default(),
            zones: BTreeMap::new(),
            pins: None,
            hidden_apps: vec![],
            icons: BTreeMap::new(),
            start_pins: None,
        }
    }
}
impl Bar {
    pub fn zone(&self, i: Island) -> Zone {
        self.zones.get(&i).copied().unwrap_or(Zone::Center)
    }
    pub fn set_zone(&mut self, i: Island, z: Zone) {
        if z == Zone::Center {
            self.zones.remove(&i);
        } else {
            self.zones.insert(i, z);
        }
    }
    /// Switch between the grouped `Status` island and independent status modules.
    /// Enabling inserts any missing split modules near `Status` while preserving saved zones.
    pub fn set_split_status(&mut self, on: bool) {
        self.split_status = on;
        if on {
            let mut at = self.order.iter().position(|i| *i == Island::Status).unwrap_or(self.order.len());
            for &m in Island::SPLIT_STATUS {
                if !self.order.contains(&m) {
                    self.order.insert(at.min(self.order.len()), m);
                    at += 1;
                }
            }
        } else if !self.order.contains(&Island::Status) {
            self.order.insert(0, Island::Status);
        }
    }
}
impl Default for Home {
    fn default() -> Self {
        Self { media: true, timer: true, stash: true, todo: true, notifications: true, calendar: true, focus_minutes: 25 }
    }
}
impl Default for WeatherCfg {
    fn default() -> Self {
        Self { town: None, units: Units::Celsius }
    }
}
impl Default for SearchCfg {
    fn default() -> Self {
        Self { engine: Engine::Google, files: true, recent: true, all_apps: true }
    }
}
impl Default for Alerts {
    fn default() -> Self {
        Self { do_not_disturb: false, in_pill: true, codes: true, seconds: 6, agents: Agents::Off, shots: true, muted: vec![] }
    }
}
impl Default for Games {
    fn default() -> Self {
        Self { step_aside: true, exes: vec![] }
    }
}
impl Default for Feeds {
    fn default() -> Self {
        Self { github: String::new(), calendars: vec![], clipboard: true }
    }
}

impl Default for Ai {
    fn default() -> Self {
        Self { t3: true, codex: true, sources: vec![], number: Number::Fullest, count: Count::Left, detail: Detail::Rings, warn: true, accounts: BTreeMap::new() }
    }
}
impl Ai {
    /// What to show for a limit of which this share, 0–1, is used.
    pub fn shown(&self, used: f32) -> f32 {
        match self.count {
            Count::Left => 1.0 - used,
            Count::Used => used,
        }
    }
}
impl Config {
    /// One bad value must not throw away the whole file, so each section is read on its own.
    pub fn parse(text: &str) -> Config {
        let Ok(t) = text.parse::<toml::Table>() else { return Config::default() };
        fn section<T: for<'a> Deserialize<'a> + Default + Serialize>(t: &toml::Table, k: &str) -> T {
            let Some(v) = t.get(k) else { return T::default() };
            if let Ok(x) = v.clone().try_into() {
                return x;
            }
            // Drop the keys that do not parse, keep the rest.
            let mut good = toml::Table::new();
            for (key, val) in v.as_table().into_iter().flatten() {
                let mut one = toml::Table::new();
                one.insert(key.clone(), val.clone());
                if toml::Value::Table(one).try_into::<T>().is_ok() {
                    good.insert(key.clone(), val.clone());
                }
            }
            toml::Value::Table(good).try_into().unwrap_or_default()
        }
        let mut c = Config {
            general: section(&t, "general"),
            look: section(&t, "look"),
            bar: section(&t, "bar"),
            home: section(&t, "home"),
            weather: section(&t, "weather"),
            search: section(&t, "search"),
            alerts: section(&t, "alerts"),
            games: section(&t, "games"),
            feeds: section(&t, "feeds"),
            ai: section(&t, "ai"),
        };
        // Salvage valid entries in `[bar.zones]` when a single hand-edited value is invalid.
        if let Some(zones) = t.get("bar").and_then(|b| b.get("zones")).and_then(toml::Value::as_table) {
            if toml::Value::Table(zones.clone()).try_into::<BTreeMap<Island, Zone>>().is_err() {
                c.bar.zones = zones
                    .iter()
                    .filter_map(|(k, v)| {
                        let island: Island = toml::Value::String(k.clone()).try_into().ok()?;
                        let zone: Zone = v.clone().try_into().ok()?;
                        Some((island, zone))
                    })
                    .collect();
            }
        }
        c.repair();
        c
    }
    pub fn repair(&mut self) {
        let mut seen = std::collections::HashSet::new();
        self.bar.order.retain(|i| seen.insert(*i));
        let status_must = if self.bar.split_status { (Island::Clock, usize::MAX) } else { (Island::Status, 0) };
        for (must, at) in [(Island::Pill, self.bar.order.len() / 2), status_must, (Island::Apps, usize::MAX)] {
            if !self.bar.order.contains(&must) {
                self.bar.order.insert(at.min(self.bar.order.len()), must);
            }
        }
        self.bar.zones.retain(|_, z| *z != Zone::Center);
        self.look.tint = if self.look.tint.is_finite() { self.look.tint.clamp(0.3, 0.95) } else { 0.62 };
        for &value in StudioValue::ALL {
            value.set(self, value.get(self));
        }
        for color in [&mut self.look.foreground, &mut self.look.border] {
            if !color.is_empty() && crate::color::Color::parse(color).is_none() {
                color.clear();
            }
        }
        self.look.motion_stiffness = smooth_motion::clamp_factor(self.look.motion_stiffness, smooth_motion::STIFFNESS_RANGE, 1.0);
        self.look.motion_damping = smooth_motion::clamp_factor(self.look.motion_damping, smooth_motion::DAMPING_RANGE, 1.0);
        self.look.motion_speed = smooth_motion::clamp_factor(self.look.motion_speed, smooth_motion::SPEED_RANGE, 1.0);
        if !self.look.accent.is_empty() && Color::parse(&self.look.accent).is_none() {
            self.look.accent.clear();
        }
        self.alerts.seconds = self.alerts.seconds.clamp(2, 60);
        self.home.focus_minutes = self.home.focus_minutes.clamp(1, 240);
        self.bar.icon_size = crate::layout::clamp_step(self.bar.icon_size, crate::layout::ICON_SIZE_RANGE, crate::layout::DEFAULT_ICON_SIZE);
        self.bar.island_gap = crate::layout::clamp_step(self.bar.island_gap, crate::layout::ISLAND_GAP_RANGE, crate::layout::DEFAULT_ISLAND_GAP);
        self.bar.edge_margin = crate::layout::clamp_step(self.bar.edge_margin, crate::layout::EDGE_MARGIN_RANGE, crate::layout::DEFAULT_EDGE_MARGIN);
    }
    pub fn load(path: &Path) -> Config {
        let Some(t) = crate::store::read(path) else { return Config::default() };
        if t.parse::<toml::Table>().is_err() {
            // A slip made by hand would otherwise be lost for good with the next change.
            let _ = std::fs::copy(path, path.with_extension("broken.toml"));
        }
        Config::parse(&t)
    }
    pub fn save(&self, path: &Path) -> std::io::Result<()> {
        let text = toml::to_string_pretty(self).map_err(std::io::Error::other)?;
        crate::store::write_atomic(path, text.as_bytes())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn round_trip() {
        let mut c = Config::default();
        c.bar.icons.insert("app".into(), "C:\\x.png".into());
        c.weather.town = Some(Town { name: "Łódź".into(), region: "PL".into(), lat: 51.7, lon: 19.4 });
        c.bar.pins = Some(vec!["a".into()]);
        assert_eq!(Config::parse(&toml::to_string_pretty(&c).unwrap()), c);
    }
    #[test]
    fn one_bad_value_costs_one_value() {
        let c = Config::parse("[look]\ntint = \"lots\"\nglass = \"solid\"\n[general]\nname = \"Ola\"\nsize = \"gigantic\"\n[bar]\norder = [\"cpu\", \"cpu\"]\n");
        assert_eq!((c.look.glass, c.look.tint, c.general.name.as_str(), c.general.size), (Glass::Solid, 0.62, "Ola", Size::Normal));
        for must in [Island::Pill, Island::Apps, Island::Status] {
            assert_eq!(c.bar.order.iter().filter(|i| **i == must).count(), 1);
        }
        assert_eq!(Config::parse("not toml ["), Config::default());
    }
    #[test]
    fn limits_count_down_unless_told_otherwise() {
        let ai = |s: &str| Config::parse(s).ai;
        assert_eq!((ai("").shown(0.25), ai("[ai]\ncount = \"used\"\n").shown(0.25)), (0.75, 0.25));
    }
    #[test]
    fn a_broken_file_is_kept() {
        let p = std::env::temp_dir().join(format!("tusky-{}.toml", std::process::id()));
        std::fs::write(&p, "[look\ntint = 0.5").unwrap();
        assert_eq!(Config::load(&p), Config::default());
        let copy = p.with_extension("broken.toml");
        assert_eq!(std::fs::read_to_string(&copy).unwrap(), "[look\ntint = 0.5");
        let _ = (std::fs::remove_file(p), std::fs::remove_file(copy));
    }
    #[test]
    fn values_are_clamped() {
        let c = Config::parse("[look]\ntint = 9.0\naccent = \"red\"\n[alerts]\nseconds = 0\n");
        assert_eq!((c.look.tint, c.look.accent.as_str(), c.alerts.seconds), (0.95, "", 2));
    }
    #[test]
    fn studio_controls_default_clamp_and_round_trip() {
        let mut c = Config::parse("[look]\ntint = 0.47\naccent = '#7aa2f7'\n[bar]\npins = ['one', 'two']\nmagnify = false\n");
        for &v in StudioValue::ALL {
            assert_eq!(v.get(&c), v.default_value(), "{v:?}");
            v.set(&mut c, f32::NAN);
            assert_eq!(v.get(&c), v.default_value(), "{v:?}");
            v.set(&mut c, 10_000.0);
            assert_eq!(v.get(&c), v.range().1, "{v:?}");
        }
        c.look.foreground = "#222222".into();
        c.look.border = "invalid".into();
        let mut decoded = Config::parse(&toml::to_string(&c).unwrap());
        assert_eq!(decoded.bar.pins, c.bar.pins);
        assert!(!decoded.bar.magnify);
        assert_eq!(decoded.look.tint, 0.47);
        assert_eq!(decoded.look.accent, "#7aa2f7");
        assert!(decoded.look.border.is_empty());
        for &v in StudioValue::ALL {
            assert_eq!(v.get(&decoded), v.range().1, "{v:?}");
        }
        let p = decoded.look.palette(true, crate::color::Color::WHITE);
        assert!(p.text.contrast(p.solid) >= 4.5);
        decoded.look.rim = 0.0;
        assert_eq!(decoded.look.palette(false, crate::color::Color::WHITE).rim.a, 0.0);
    }

    #[test]
    fn bar_spacing_defaults_clamp_and_survive_existing_configs() {
        // Older configs without the new keys preserve the existing defaults and other keys.
        let old = Config::parse("[bar]\nedge = \"top\"\nmagnify = false\n");
        assert_eq!((old.bar.edge, old.bar.magnify), (Edge::Top, false));
        assert_eq!((old.bar.icon_size, old.bar.island_gap, old.bar.edge_margin), (26.0, 8.0, 8.0));

        // Integer and fractional values parse, round to whole units, and clamp to range.
        let custom = Config::parse("[bar]\nicon_size = 30\nisland_gap = 12.6\nedge_margin = -4\n");
        assert_eq!((custom.bar.icon_size, custom.bar.island_gap, custom.bar.edge_margin), (30.0, 13.0, 0.0));
        assert_eq!(Config::parse(&toml::to_string_pretty(&custom).unwrap()), custom);

        // One bad or non-finite value falls back alone without discarding valid siblings.
        let bad = Config::parse("[bar]\nicon_size = \"huge\"\nisland_gap = nan\nedge_margin = 20\n");
        assert_eq!((bad.bar.icon_size, bad.bar.island_gap, bad.bar.edge_margin), (26.0, 8.0, 20.0));

        let high = Config::parse("[bar]\nicon_size = 99\nisland_gap = 99\nedge_margin = 99\n");
        assert_eq!((high.bar.icon_size, high.bar.island_gap, high.bar.edge_margin), (38.0, 24.0, 24.0));
    }
    #[test]
    fn split_status_and_zones_preserve_choices_and_repair_bad_entries() {
        let legacy = Config::parse("[bar]\nedge = \"bottom\"\n");
        assert!(!legacy.bar.split_status);
        assert!(legacy.bar.zones.is_empty());
        assert_eq!(legacy.bar.zone(Island::Apps), Zone::Center);

        let mut c = Config::default();
        c.bar.set_zone(Island::Apps, Zone::Left);
        c.bar.set_zone(Island::Clock, Zone::Right);
        c.bar.set_zone(Island::Pill, Zone::Center);
        assert!(!c.bar.zones.contains_key(&Island::Pill));
        c.bar.set_split_status(true);
        c.bar.set_split_status(true);
        for m in Island::SPLIT_STATUS {
            assert_eq!(c.bar.order.iter().filter(|i| **i == *m).count(), 1, "{m:?}");
        }
        // Toggling back to grouped keeps saved zone overrides intact.
        c.bar.set_split_status(false);
        assert_eq!((c.bar.zone(Island::Apps), c.bar.zone(Island::Clock)), (Zone::Left, Zone::Right));
        assert!(c.bar.order.contains(&Island::Status));

        // Repair ensures Clock (not Status) is forced when split_status is true.
        let split = Config::parse("[bar]\nsplit_status = true\norder = [\"cpu\"]\n[bar.zones]\napps = \"left\"\nclock = \"diagonal\"\n");
        assert!(split.bar.split_status);
        assert!(split.bar.order.contains(&Island::Pill) && split.bar.order.contains(&Island::Apps) && split.bar.order.contains(&Island::Clock));
        assert_eq!(split.bar.zone(Island::Apps), Zone::Left);
        assert_eq!(split.bar.zone(Island::Clock), Zone::Center);
        // Round-trip keeps split status and zones.
        assert_eq!(Config::parse(&toml::to_string_pretty(&split).unwrap()), split);
    }
    #[test]
    fn motion_defaults_compat_and_clamping() {
        let old = Config::parse("[look]\nstyle = \"calm\"\nspeed = \"relaxed\"\n");
        assert_eq!((old.look.style, old.look.speed), (MotionStyle::Calm, MotionSpeed::Relaxed));
        assert_eq!(old.look.motion_preset, MotionPreset::Fluid);
        assert_eq!((old.look.motion_stiffness, old.look.motion_damping, old.look.motion_speed), (1.0, 1.0, 1.0));

        let custom = Config::parse("[look]\nmotion_preset = \"elastic\"\nmotion_stiffness = 9.0\nmotion_damping = -1.0\nmotion_speed = nan\n");
        assert_eq!(custom.look.motion_preset, MotionPreset::Elastic);
        assert_eq!((custom.look.motion_stiffness, custom.look.motion_damping, custom.look.motion_speed), (2.0, 0.4, 1.0));
        assert_eq!(Config::parse(&toml::to_string_pretty(&custom).unwrap()), custom);
    }
    #[test]
    fn tusky_island_defaults_on_and_preserves_partial_toml() {
        let def = Config::default();
        assert!(def.bar.island.enabled && def.bar.island.clock && def.bar.island.media && def.bar.island.volume && def.bar.island.charging && def.bar.island.timer && def.bar.island.notifications);
        let partial = Config::parse("[bar.island]\nenabled = false\ncharging = false\n");
        assert!(!partial.bar.island.enabled && !partial.bar.island.charging);
        assert!(partial.bar.island.clock && partial.bar.island.media && partial.bar.island.volume && partial.bar.island.timer && partial.bar.island.notifications);
        assert_eq!(Config::parse(&toml::to_string_pretty(&partial).unwrap()), partial);
    }
}
