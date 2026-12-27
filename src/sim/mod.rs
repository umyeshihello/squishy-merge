//! The game simulation: soft-body physics and rules, without any graphics or platform code.
//!
//! The box spans `0..width` by `0..height` with y pointing down. Call [`Sim::tick`] sixty
//! times per second and drain [`Sim::take_events`] to react to what happened.

pub mod blob;
pub mod bumper;
pub mod config;
mod contact;
pub mod geometry;
mod magnet;
mod merging;
mod mode;
mod repair;
mod rng;
mod save;
mod solver;
mod spawner;
#[cfg(test)]
mod tests;
mod vec2;

pub use blob::{Blob, BlobState, Side};
pub use bumper::Bumper;
pub use mode::Mode;
pub use vec2::{vec2, Vec2};

use config::*;
use rng::Rng;
use spawner::Spawner;

#[derive(Clone, Copy, Debug)]
pub struct Merge {
    /// Level of the blob that was made.
    pub level: u32,
    /// 1 for a single merge, 2 when it followed directly from another one, and so on.
    pub chain: u32,
    pub on_bar: bool,
    /// Neither blob had touched the pile yet.
    pub in_air: bool,
    pub position: Vec2,
}

/// Something that happened during a tick, for sound, effects and achievements.
#[derive(Clone, Copy, Debug)]
pub enum Event {
    Launch { power: f32 },
    Impact { speed: f32 },
    Merge(Merge),
    GameOver { won: bool },
}

pub struct Sim {
    mode: Mode,
    width: f32,
    height: f32,
    blobs: Vec<Blob>,
    bumpers: [Bumper; 2],
    events: Vec<Event>,
    time: f32,
    game_over: bool,
    /// Direction of gravity as an angle from straight down, positive to the right.
    tilt: f32,
    /// Where the tilt is heading.
    tilt_target: f32,
    /// How often each level has been made by merging.
    merges_into: [u32; MAX_LEVEL as usize + 1],
    spawner: Spawner,
    /// How long both bumpers have been pushed in.
    both_pressed_for: f32,
    /// Touching pairs with equal numbers found during this tick.
    twins: Vec<(u32, u32)>,
    repairs: u32,
    next_id: u32,
    rng: Rng,
}

impl Sim {
    pub fn new(mode: Mode, seed: u64) -> Sim {
        let width = mode.box_width();
        Sim {
            mode,
            width,
            height: mode.box_height(),
            blobs: Vec::new(),
            bumpers: Side::BOTH.map(|side| Bumper::new(side, width)),
            events: Vec::new(),
            time: 0.0,
            game_over: false,
            tilt: 0.0,
            tilt_target: 0.0,
            merges_into: [0; MAX_LEVEL as usize + 1],
            spawner: Spawner::new(),
            both_pressed_for: 0.0,
            twins: Vec::new(),
            repairs: 0,
            next_id: 1,
            rng: Rng::new(seed),
        }
    }

    pub fn mode(&self) -> Mode {
        self.mode
    }

    pub fn width(&self) -> f32 {
        self.width
    }

    pub fn height(&self) -> f32 {
        self.height
    }

    pub fn blobs(&self) -> &[Blob] {
        &self.blobs
    }

    pub fn blob(&self, id: u32) -> Option<&Blob> {
        self.blobs.iter().find(|blob| blob.id == id)
    }

    /// Blobs that can be launched right now.
    pub fn launchable(&self) -> impl Iterator<Item = &Blob> {
        self.blobs.iter().filter(|blob| blob.state == BlobState::Bar)
    }

    pub fn bumpers(&self) -> &[Bumper; 2] {
        &self.bumpers
    }

    /// Tell the game how far the phone leans, in radians and positive to the right.
    /// Only tilt mode listens.
    pub fn set_lean(&mut self, lean: f32) {
        if self.mode == Mode::Tilt {
            self.tilt_target = (lean * TILT_GAIN).clamp(-TILT_MAX, TILT_MAX);
        }
    }

    /// How far gravity leans, from -1 (left) to 1 (right).
    pub fn tilt(&self) -> f32 {
        self.tilt / TILT_MAX
    }

    /// Acceleration of everything that falls.
    pub fn gravity(&self) -> Vec2 {
        vec2(self.tilt.sin(), self.tilt.cos()) * GRAVITY
    }

    /// Seconds played.
    pub fn time(&self) -> f32 {
        self.time
    }

    pub fn is_over(&self) -> bool {
        self.game_over
    }

    /// Sum of all blobs in play that were made by a merge.
    pub fn score(&self) -> u64 {
        self.blobs.iter().filter(|blob| blob.counted).map(Blob::value).sum()
    }

    pub fn highest_level(&self) -> u32 {
        self.blobs.iter().map(|blob| blob.level).max().unwrap_or(0)
    }

    /// Whether ending the run now would win it. Only sprint can be won.
    pub fn goal_reached(&self) -> bool {
        self.mode == Mode::Sprint && self.highest_level() >= SPRINT_LEVEL
    }

    /// How many blobs the safety net rebuilt during the last tick.
    pub fn repairs(&self) -> u32 {
        self.repairs
    }

    pub fn take_events(&mut self) -> Vec<Event> {
        std::mem::take(&mut self.events)
    }

    /// Shoot a waiting blob. `power` runs from 0 to 1. Returns false if it cannot be launched.
    pub fn launch(&mut self, id: u32, direction: Vec2, power: f32) -> bool {
        if self.game_over {
            return false;
        }
        let Some(blob) = self.blobs.iter_mut().find(|b| b.id == id && b.state == BlobState::Bar) else {
            return false;
        };
        let power = power.clamp(0.0, 1.0);
        let speed = LAUNCH_SPEED_MIN + LAUNCH_SPEED_RANGE * power.powf(1.35);
        blob.state = BlobState::Free;
        blob.grounded = false;
        blob.velocities.fill(direction.normalized() * speed);
        self.events.push(Event::Launch { power });
        true
    }

    /// Advance the game by [`config::TICK`] seconds.
    pub fn tick(&mut self) {
        for blob in &mut self.blobs {
            blob.last_points.clone_from(&blob.points);
            blob.since_merge += TICK;
        }
        self.bumpers.iter_mut().for_each(Bumper::begin_tick);
        if !self.game_over {
            self.time += TICK;
            self.update_spawner();
        }
        self.tilt += (self.tilt_target - self.tilt) * TILT_RESPONSE * TICK;
        self.step_physics();
        self.repairs = self.repair_blobs();
        if !self.game_over {
            self.merge_twins();
            self.check_game_over();
        }
    }

    fn step_physics(&mut self) {
        let before: Vec<Vec2> = self.blobs.iter().map(Blob::velocity).collect();
        self.twins.clear();
        for _ in 0..SUBSTEPS {
            self.substep(TICK / SUBSTEPS as f32);
        }
        for (blob, before) in self.blobs.iter().zip(before) {
            let speed = (blob.velocity() - before).length();
            if blob.state == BlobState::Free && speed > IMPACT_SPEED {
                self.events.push(Event::Impact { speed });
            }
        }
    }

    fn check_game_over(&mut self) {
        if self.bumpers.iter().all(Bumper::is_pressed) {
            self.both_pressed_for += TICK;
        } else {
            self.both_pressed_for = 0.0;
        }
        if self.both_pressed_for > GAME_OVER_HOLD {
            self.game_over = true;
            self.events.push(Event::GameOver { won: self.goal_reached() });
        }
    }

    fn take_id(&mut self) -> u32 {
        self.next_id += 1;
        self.next_id
    }
}
