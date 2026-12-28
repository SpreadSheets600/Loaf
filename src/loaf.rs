use std::time::Instant;

use crate::{
    session::{Phase, Session},
    store::{Settings, Store},
};

#[derive(Clone, Debug, PartialEq)]
pub enum Moment {
    Focus,
    Break,
    Done,
    Stray { name: String },
}

/// What the watcher and the windows share.
pub struct Loaf {
    pub store: Store,
    pub covering: Option<String>,
    pub upset_until: Option<Instant>,
    pub moments: Vec<Moment>,
}

impl Loaf {
    pub fn new(store: Store) -> Self {
        Self { store, covering: None, upset_until: None, moments: Vec::new() }
    }

    pub fn is_upset(&self) -> bool {
        self.covering.is_some() || self.upset_until.is_some_and(|until| Instant::now() < until)
    }

    pub fn save(&self) {
        if let Err(error) = self.store.save() {
            eprintln!("could not save: {error}");
        }
    }

    /// Takes the settings from the room. What is blocked stays as it was while a session runs.
    pub fn change(&mut self, settings: Settings) {
        let mut settings = settings.tidy();
        let data = &mut self.store.data;
        if data.session.is_some() {
            settings.blocked_apps = data.settings.blocked_apps.clone();
            settings.blocked_sites = data.settings.blocked_sites.clone();
        }
        data.settings = settings;
        self.save();
    }

    pub fn start(&mut self) {
        if self.store.data.session.is_some() {
            return;
        }
        let settings = &self.store.data.settings;
        let minutes = |count: u32| u64::from(count) * 60_000;
        let session = Session::new(
            settings.subject.clone(),
            minutes(settings.focus_minutes),
            minutes(settings.break_minutes),
            settings.rounds,
        );
        self.store.data.session = Some(session);
        self.moments.push(Moment::Focus);
        self.save();
    }

    pub fn skip_break(&mut self) {
        if let Some(session) = &mut self.store.data.session
            && session.phase == Phase::Break
        {
            session.left_ms = 0;
        }
    }

    pub fn give_up(&mut self) {
        self.store.data.session = None;
        self.upset_until = None;
        self.save();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_is_blocked_cannot_change_during_a_session() {
        let path = std::env::temp_dir().join(format!("loaf-locked-{}/loaf.json", std::process::id()));
        let mut loaf = Loaf::new(Store::open(path).unwrap());
        loaf.start();
        let mut settings = loaf.store.data.settings.clone();
        settings.blocked_apps.clear();
        settings.blocked_sites.clear();
        settings.subject = "Maths".into();
        loaf.change(settings);
        assert!(!loaf.store.data.settings.blocked_apps.is_empty());
        assert!(!loaf.store.data.settings.blocked_sites.is_empty());
        assert_eq!(loaf.store.data.settings.subject, "Maths");
    }
}
