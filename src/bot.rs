//! A simple player for soak tests and promotional footage.

use crate::sim::{vec2, BlobState, Sim, Vec2};

const TWIN_POWER: f32 = 0.45;

pub struct BotShot {
    pub blob: u32,
    pub direction: Vec2,
    /// From 0 to 1.
    pub power: f32,
}

/// Decides only from the state of the game and its seed, so runs can be repeated.
pub struct Bot {
    noise: u32,
}

impl Bot {
    pub fn new(seed: u32) -> Bot {
        Bot { noise: seed }
    }

    /// Shoot at a matching blob if there is one, otherwise anywhere.
    pub fn choose(&mut self, sim: &Sim) -> Option<BotShot> {
        shot_at_twin(sim).or_else(|| self.random_shot(sim))
    }

    fn random_shot(&mut self, sim: &Sim) -> Option<BotShot> {
        let waiting: Vec<_> = sim.launchable().collect();
        let blob = waiting.get((self.random() * waiting.len() as f32) as usize)?;
        let target = vec2(self.random() * sim.width(), sim.height() * 0.85);
        Some(BotShot { blob: blob.id, direction: target - blob.center(), power: 0.15 + 0.85 * self.random() })
    }

    /// Uniform number from 0 up to 1.
    fn random(&mut self) -> f32 {
        self.noise = self.noise.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (self.noise >> 16) as f32 / 65_536.0
    }
}

/// Aim at the highest blob in the pile that matches one on the bar.
fn shot_at_twin(sim: &Sim) -> Option<BotShot> {
    let pile = || sim.blobs().iter().filter(|blob| blob.state == BlobState::Free);
    sim.launchable()
        .flat_map(|blob| pile().filter(|other| other.level == blob.level).map(move |other| (blob, other.center())))
        .min_by(|(_, a), (_, b)| a.y.total_cmp(&b.y))
        .map(|(blob, target)| BotShot { blob: blob.id, direction: target - blob.center(), power: TWIN_POWER })
}
