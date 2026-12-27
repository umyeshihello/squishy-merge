//! Feeds new blobs onto the launcher bar through both side walls.

use super::blob::{bar_width, Blob, BlobState, Side};
use super::config::*;
use super::vec2::vec2;
use super::Sim;

#[derive(Clone, Debug)]
pub(super) struct Spawner {
    /// Level of the next blob from each side.
    pub next: [u32; 2],
    pub cooldown: [f32; 2],
    /// How long the bar has been empty.
    pub empty_for: f32,
}

impl Spawner {
    pub fn new() -> Spawner {
        Spawner { next: [0; 2], cooldown: [0.1, SPAWN_COOLDOWN], empty_for: 0.0 }
    }
}

impl Sim {
    /// Highest level the walls may spawn. The first merge into a 2 unlocks 2s, then it
    /// takes 3 merges into 4, 5 merges into 8, and so on.
    pub fn spawn_level_limit(&self) -> u32 {
        (1..=MAX_SPAWN_LEVEL).take_while(|&level| self.merges_into[level as usize] >= 2 * level - 1).last().unwrap_or(0)
    }

    /// Free space at launcher height, measured from the given wall.
    pub fn clearance(&self, side: Side) -> f32 {
        self.blobs
            .iter()
            .flat_map(|blob| &blob.points)
            .filter(|p| (p.y - BAR_Y).abs() < BAR_RADIUS + SKIN_GAP)
            .map(|p| match side {
                Side::Left => p.x,
                Side::Right => self.width - p.x,
            })
            .fold(self.width, f32::min)
    }

    pub(super) fn update_spawner(&mut self) {
        for cooldown in &mut self.spawner.cooldown {
            *cooldown -= TICK;
        }
        if self.blobs.iter().any(Blob::is_on_bar) {
            self.spawner.empty_for = 0.0;
        } else {
            self.spawner.empty_for += TICK;
        }

        if self.spawner.empty_for > FORCED_SPAWN_DELAY {
            self.spawner.empty_for = 0.0;
            for side in Side::BOTH {
                self.spawn(side);
            }
            return;
        }
        let mut order = Side::BOTH;
        if self.rng.below(2) == 1 {
            order.reverse();
        }
        for side in order {
            if self.can_spawn(side) {
                self.spawn(side);
            }
        }
    }

    fn can_spawn(&self, side: Side) -> bool {
        let index = side.index();
        let waiting = self.blobs.iter().filter(|blob| blob.is_on_bar()).count();
        let busy = self.blobs.iter().any(|blob| blob.state == BlobState::Entering(side));
        self.spawner.cooldown[index] <= 0.0
            && !busy
            && waiting < BAR_CAPACITY
            && self.clearance(side) > bar_width(self.spawner.next[index]) + SPAWN_CLEARANCE
    }

    fn spawn(&mut self, side: Side) {
        let level = self.spawner.next[side.index()];
        let outside = bar_width(level) * 0.5 + SPAWN_CLEARANCE;
        let x = match side {
            Side::Left => -outside,
            Side::Right => self.width + outside,
        };
        let id = self.take_id();
        self.blobs.push(Blob::capsule(id, level, BlobState::Entering(side), vec2(x, BAR_Y)));
        let limit = self.spawn_level_limit();
        self.spawner.next[side.index()] = self.rng.below(limit + 1);
        self.spawner.cooldown[side.index()] = SPAWN_COOLDOWN;
    }
}
