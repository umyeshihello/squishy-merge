//! A game that plays itself behind the title screen.

use macroquad::rand::gen_range;

use crate::sim::{vec2, Mode, Sim};

const SECONDS_PER_SHOT: f32 = 1.3;

pub struct Demo {
    sim: Sim,
    next_shot: f32,
}

impl Demo {
    pub fn new(seed: u64) -> Demo {
        Demo { sim: Sim::new(Mode::Classic, seed), next_shot: 2.0 }
    }

    pub fn sim(&self) -> &Sim {
        &self.sim
    }

    pub fn tick(&mut self) {
        if self.sim.is_over() {
            *self = Demo::new(gen_range(1u32, u32::MAX).into());
        }
        if self.sim.time() > self.next_shot {
            self.next_shot = self.sim.time() + SECONDS_PER_SHOT;
            self.shoot();
        }
        self.sim.tick();
        // Nobody is listening, but the queue must not grow forever.
        self.sim.take_events();
    }

    fn shoot(&mut self) {
        let Some((id, from)) = self.sim.launchable().map(|blob| (blob.id, blob.center())).next() else {
            return;
        };
        let target = vec2(gen_range(0.0, self.sim.width()), self.sim.height());
        self.sim.launch(id, target - from, gen_range(0.1, 0.5));
    }
}
