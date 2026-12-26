use crate::{app::file, app::App, state::*};
use smooth_core::i18n::tr;
use smooth_core::profiles::{self, Appearance, Profile};
use smooth_core::store;
use std::collections::VecDeque;

#[derive(Clone, Copy)]
pub enum History {
    Undo,
    Redo,
    Reset,
}

#[derive(Clone)]
pub enum ProfileAction {
    Save,
    Load(usize),
    Export(usize),
    Import,
    Remove(usize),
}

#[derive(Default)]
pub struct Studio {
    pub profiles: Vec<Profile>,
    library_error: bool,
    picking: bool,
    undo: VecDeque<Appearance>,
    redo: VecDeque<Appearance>,
    drag: Option<bool>,
}

impl Studio {
    pub fn load() -> Self {
        match profiles::library(&file("profiles.json")) {
            Ok(profiles) => Self { profiles, ..Self::default() },
            Err(_) => Self { library_error: true, ..Self::default() },
        }
    }

    pub fn can_undo(&self) -> bool {
        !self.undo.is_empty()
    }

    pub fn can_redo(&self) -> bool {
        !self.redo.is_empty()
    }

    pub fn drag(&mut self, active: bool) {
        self.drag = active.then_some(false);
    }

    fn push(stack: &mut VecDeque<Appearance>, value: Appearance) {
        if stack.len() == 32 {
            stack.pop_front();
        }
        stack.push_back(value);
    }

    pub fn record(&mut self, before: Appearance) {
        if self.drag == Some(true) {
            return;
        }
        if let Some(recorded) = &mut self.drag {
            *recorded = true;
        }
        Self::push(&mut self.undo, before);
        self.redo.clear();
    }

    fn save(&mut self, next: Vec<Profile>) -> bool {
        if self.library_error || store::save(&file("profiles.json"), &next).is_err() {
            return false;
        }
        self.profiles = next;
        true
    }
}

pub enum ProfileResult {
    Cancelled,
    Imported(Box<Profile>),
    Exported,
    Failed,
}

impl App {
    pub fn studio_history(&mut self, action: History) {
        let current = Appearance::capture(&self.st.cfg);
        let studio = &mut self.st.studio;
        let next = match action {
            History::Undo => studio.undo.pop_back().inspect(|_| Studio::push(&mut studio.redo, current)),
            History::Redo => studio.redo.pop_back().inspect(|_| Studio::push(&mut studio.undo, current)),
            History::Reset => {
                let default = Appearance::capture(&smooth_core::config::Config::default());
                if default == current {
                    return;
                }
                studio.record(current);
                Some(default)
            }
        };
        if let Some(next) = next {
            self.set_from_history(|c| next.apply(c));
        }
    }

    pub fn profile_action(&mut self, action: ProfileAction) {
        let studio = &mut self.st.studio;
        match action {
            ProfileAction::Import | ProfileAction::Export(_) if studio.picking => {}
            ProfileAction::Import => {
                studio.picking = true;
                crate::pick::profile(&self.link, None);
            }
            ProfileAction::Export(i) => {
                if let Some(profile) = studio.profiles.get(i).cloned() {
                    studio.picking = true;
                    crate::pick::profile(&self.link, Some(profile));
                }
            }
            ProfileAction::Load(i) => {
                if let Some(value) = studio.profiles.get(i).map(|p| p.appearance.clone()) {
                    self.set(|c| value.apply(c));
                }
            }
            ProfileAction::Remove(i) => {
                if i < studio.profiles.len() {
                    let mut next = studio.profiles.clone();
                    next.remove(i);
                    self.save_profiles(next);
                }
            }
            ProfileAction::Save => {
                let Some(profile) = Profile::new(self.st.draft(Field::ProfileName), Appearance::capture(&self.st.cfg)) else {
                    self.say(tr("Profile could not be saved"), tr("Use a profile name of 1–48 characters."));
                    return;
                };
                let mut next = self.st.studio.profiles.clone();
                if let Some(row) = next.iter_mut().find(|p| p.name.eq_ignore_ascii_case(&profile.name)) {
                    *row = profile;
                } else {
                    next.push(profile);
                }
                if self.save_profiles(next) {
                    self.st.drafts.remove(&Field::ProfileName);
                }
            }
        }
    }

    fn save_profiles(&mut self, next: Vec<Profile>) -> bool {
        if next.len() > profiles::LIMIT {
            self.say(tr("Profile could not be saved"), tr("Remove a saved profile to make room."));
        } else if self.st.studio.save(next) {
            self.dirty |= crate::views::topic::VIEW;
            return true;
        } else {
            self.say(tr("Profile could not be saved"), tr("Check that the profile library is readable and writable."));
        }
        false
    }

    pub fn profile_result(&mut self, result: ProfileResult) {
        self.st.studio.picking = false;
        if self.panel().is_none() {
            self.open(What::Settings(Page::Profiles), None, None);
        }
        match result {
            ProfileResult::Cancelled => {}
            ProfileResult::Failed => self.say(tr("Profile file could not be used"), tr("Check the file format and permissions.")),
            ProfileResult::Exported => self.say(tr("Profile exported"), ""),
            ProfileResult::Imported(mut profile) => {
                let mut next = self.st.studio.profiles.clone();
                let name = profile.name.clone();
                for number in 2..=profiles::LIMIT + 1 {
                    if !next.iter().any(|p| p.name.eq_ignore_ascii_case(&profile.name)) {
                        break;
                    }
                    let suffix = format!(" ({number})");
                    let prefix: String = name.chars().take(48 - suffix.len()).collect();
                    profile.name = prefix + &suffix;
                }
                next.push(*profile);
                self.save_profiles(next);
            }
        }
    }
}
