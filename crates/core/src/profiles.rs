//! Portable Studio settings. App lists, credentials and Windows integration stay in Config.
use crate::config::{Config, Edge, Hide, Island, Look, Size, TuskyIsland, Zone};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::io::{self, Read};
use std::path::Path;

pub const LIMIT: usize = 24;
const FILE_LIMIT: u64 = 16 * 1024;

macro_rules! dock_appearance {
    ($($name:ident: $ty:ty),+ $(,)?) => {
        #[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
        #[serde(deny_unknown_fields)]
        pub struct Appearance {
            size: Size,
            look: Look,
            #[serde(default)]
            island: TuskyIsland,
            $($name: $ty,)+
        }

        impl Appearance {
            pub fn capture(c: &Config) -> Self {
                Self { size: c.general.size, look: c.look.clone(), island: c.bar.island.clone(), $($name: c.bar.$name.to_owned(),)+ }
            }

            pub fn apply(self, c: &mut Config) {
                c.general.size = self.size;
                c.look = self.look;
                c.bar.island = self.island;
                $(c.bar.$name = self.$name;)+
            }
        }
    };
}

dock_appearance! {
    edge: Edge, order: Vec<Island>, all_screens: bool, hide: Hide, reserve_space: bool,
    magnify: bool, magnification: f32, running_indicators: bool, labels: bool,
    icon_size: f32, icon_spacing: f32, padding: f32, island_gap: f32, edge_margin: f32,
    split_status: bool, zones: BTreeMap<Island, Zone>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Profile {
    version: u8,
    pub name: String,
    pub appearance: Appearance,
}

impl Profile {
    pub fn new(name: &str, appearance: Appearance) -> Option<Self> {
        let p = Self { version: 1, name: name.trim().to_string(), appearance };
        p.valid().then_some(p)
    }

    fn valid(&self) -> bool {
        if self.version != 1
            || self.name.is_empty()
            || self.name.trim() != self.name
            || self.name.chars().count() > 48
            || self.name.chars().any(char::is_control)
            || self.appearance.look.font.len() > 256
            || self.appearance.look.font.chars().any(char::is_control)
        {
            return false;
        }
        let mut c = Config::default();
        self.appearance.clone().apply(&mut c);
        c.repair();
        self.appearance == Appearance::capture(&c)
    }

    pub fn read(path: &Path) -> io::Result<Self> {
        set_limit(path, FILE_LIMIT, |b| {
            let json: serde_json::Value = serde_json::from_slice(b)?;
            let p: Self = serde_json::from_slice(b)?;
            let known = serde_json::to_value(&p.appearance.look)?;
            let look = json["appearance"]["look"].as_object();
            if p.valid() && look.is_some_and(|obj| obj.keys().all(|k| known.get(k).is_some())) {
                Ok(p)
            } else {
                Err(io::Error::new(io::ErrorKind::InvalidData, "invalid Studio profile"))
            }
        })
    }
}

fn set_limit<T>(path: &Path, max: u64, decode: impl FnOnce(&[u8]) -> io::Result<T>) -> io::Result<T> {
    let file = std::fs::File::open(path)?;
    if !file.metadata()?.is_file() {
        return Err(io::Error::new(io::ErrorKind::InvalidInput, "Studio profile path is not a regular file"));
    }
    let mut bytes = Vec::new();
    file.take(max + 1).read_to_end(&mut bytes)?;
    if bytes.len() as u64 > max {
        return Err(io::Error::new(io::ErrorKind::InvalidData, "Studio profile storage is too large"));
    }
    decode(&bytes)
}

pub fn library(path: &Path) -> io::Result<Vec<Profile>> {
    let result = set_limit(path, FILE_LIMIT * LIMIT as u64, |b| {
        let profiles: Vec<Profile> = serde_json::from_slice(b)?;
        if profiles.len() <= LIMIT && profiles.iter().enumerate().all(|(i, p)| p.valid() && !profiles[..i].iter().any(|q| p.name.eq_ignore_ascii_case(&q.name))) {
            Ok(profiles)
        } else {
            Err(io::Error::new(io::ErrorKind::InvalidData, "invalid Studio profile library"))
        }
    });
    match result {
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(Vec::new()),
        other => other,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn profile_round_trip_validates_and_preserves_app_data() {
        let mut c = Config::default();
        c.look.opacity = 70.0;
        c.bar.edge = Edge::Top;
        c.bar.pins = Some(vec!["pinned".into()]);
        c.bar.icons.insert("pinned".into(), "private.ico".into());
        c.general.replace_taskbar = true;
        let p = Profile::new(" Named ", Appearance::capture(&c)).unwrap();
        let path = std::env::temp_dir().join(format!("tusky-profile-test-{}.tusky-profile", std::process::id()));
        crate::store::save(&path, &p).unwrap();
        let read = Profile::read(&path).unwrap();
        assert_eq!(read, p);
        assert!(!std::fs::read_to_string(&path).unwrap().contains("pinned"));
        Appearance::capture(&Config::default()).apply(&mut c);
        read.appearance.apply(&mut c);
        assert_eq!(c.look.opacity, 70.0);
        assert_eq!(c.bar.edge, Edge::Top);
        assert_eq!(c.bar.pins.as_deref().unwrap(), ["pinned"]);
        assert_eq!(c.bar.icons["pinned"], "private.ico");
        assert!(c.general.replace_taskbar);

        let mut bad = serde_json::to_value(&p).unwrap();
        bad["appearance"]["look"]["blur"] = 999.into();
        crate::store::save(&path, &bad).unwrap();
        assert!(Profile::read(&path).is_err());
        bad["appearance"]["look"]["blur"] = 0.into();
        bad["appearance"]["look"]["unsafe_key"] = false.into();
        crate::store::save(&path, &bad).unwrap();
        assert!(Profile::read(&path).is_err());

        // Older profiles without `island` still deserialize cleanly with default Tusky Island settings.
        let mut legacy = serde_json::to_value(&p).unwrap();
        legacy["appearance"].as_object_mut().unwrap().remove("island");
        crate::store::save(&path, &legacy).unwrap();
        let read_legacy = Profile::read(&path).unwrap();
        assert!(read_legacy.appearance.island.enabled);
        std::fs::remove_file(path).unwrap();
    }
}
