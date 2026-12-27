//! A run in progress: the simulation plus aiming, effects and bookkeeping.

use crate::aim::Aim;
use crate::awards::{self, Award};
use crate::effects::Effects;
use crate::profile::Profile;
use crate::sim::config::TICK;
use crate::sim::{Event, Mode, Sim, Vec2};
use crate::storage::{self, File};

const AUTOSAVE_INTERVAL: f32 = 3.0;

pub struct Session {
    pub sim: Sim,
    pub aim: Option<Aim>,
    pub effects: Effects,
    pub new_record: bool,
    /// Seconds since the run ended.
    pub over_for: f32,
    /// Whether the player has fired a shot, which hides the hint.
    pub has_shot: bool,
    since_save: f32,
}

impl Session {
    pub fn new(mode: Mode, seed: u64) -> Session {
        Session::with_sim(Sim::new(mode, seed), false)
    }

    /// The run that was saved last, if there is one.
    pub fn resume() -> Option<Session> {
        let sim = Sim::load(&storage::read(File::SavedRun)?)?;
        Some(Session::with_sim(sim, true))
    }

    pub fn saved_run_exists() -> bool {
        Session::resume().is_some()
    }

    fn with_sim(sim: Sim, has_shot: bool) -> Session {
        Session {
            sim,
            aim: None,
            effects: Effects::default(),
            new_record: false,
            over_for: 0.0,
            has_shot,
            since_save: 0.0,
        }
    }

    pub fn save(&mut self) {
        self.since_save = 0.0;
        if !self.sim.is_over() {
            storage::write(File::SavedRun, self.sim.save());
        }
    }

    pub fn begin_aim(&mut self, finger: Vec2) {
        if !self.sim.is_over() {
            self.aim = Aim::begin(&self.sim, finger);
        }
    }

    pub fn release_aim(&mut self) {
        if let Some((aim, shot)) = self.aim.take().and_then(|aim| Some((aim, aim.shot()?))) {
            self.has_shot |= self.sim.launch(aim.blob, shot.direction, shot.power);
        }
    }

    /// Advance one tick. Returns what happened and which awards are new.
    pub fn tick(&mut self, profile: &mut Profile) -> (Vec<Event>, Vec<Award>) {
        let score = self.sim.score();
        self.sim.tick();
        if self.sim.score() > score {
            self.effects.score_gained(self.sim.score() - score);
        }
        self.effects.update(self.sim.gravity(), TICK);
        self.drop_stale_aim();

        let events = self.sim.take_events();
        let mut new_awards = Vec::new();
        for event in &events {
            self.effects.on_event(event, profile.theme());
            new_awards.extend(awards::earned_by(event, &self.sim).filter(|&award| profile.earn(award)));
            if let Event::GameOver { .. } = event {
                self.new_record = profile.enter_result(&self.sim);
                storage::delete(File::SavedRun);
                profile.save();
            }
        }
        if !new_awards.is_empty() {
            profile.save();
        }

        self.since_save += TICK;
        if self.sim.is_over() {
            self.over_for += TICK;
        } else if self.since_save > AUTOSAVE_INTERVAL {
            self.save();
        }
        (events, new_awards)
    }

    /// The blob being aimed can merge on the bar, which cancels the shot.
    fn drop_stale_aim(&mut self) {
        let sim = &self.sim;
        self.aim = self.aim.take().filter(|aim| !sim.is_over() && sim.launchable().any(|blob| blob.id == aim.blob));
    }
}
