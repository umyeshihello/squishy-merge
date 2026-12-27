//! Short-lived decoration: droplets, score popups and screen shake.

use macroquad::color::Color;
use macroquad::rand::gen_range;

use crate::sim::config::{BOX_HEIGHT, TICK};
use crate::sim::{vec2, Event, Merge, Vec2};
use crate::theme::Theme;

const POPUP_LIFE: f32 = 1.4;
const MAX_POPUPS: usize = 4;

pub struct Droplet {
    position: Vec2,
    velocity: Vec2,
    pub radius: f32,
    pub color: Color,
}

impl Droplet {
    /// Position between the last two ticks, `alpha` running from 0 to 1.
    pub fn position_at(&self, alpha: f32) -> Vec2 {
        self.position - self.velocity * (TICK * (1.0 - alpha))
    }
}

pub struct Popup {
    pub points: u64,
    age: f32,
}

impl Popup {
    /// 1 when new, 0 when gone.
    pub fn strength(&self) -> f32 {
        1.0 - self.age / POPUP_LIFE
    }
}

#[derive(Default)]
pub struct Effects {
    pub droplets: Vec<Droplet>,
    /// Newest first.
    pub popups: Vec<Popup>,
    shake: f32,
}

impl Effects {
    pub fn on_event(&mut self, event: &Event, theme: &Theme) {
        match event {
            Event::Merge(merge) => self.splash(merge, theme),
            Event::GameOver { .. } => self.shake = 9.0,
            Event::Launch { .. } | Event::Impact { .. } => {}
        }
    }

    pub fn score_gained(&mut self, points: u64) {
        self.popups.insert(0, Popup { points, age: 0.0 });
        self.popups.truncate(MAX_POPUPS);
    }

    pub fn update(&mut self, gravity: Vec2, dt: f32) {
        for droplet in &mut self.droplets {
            droplet.velocity += gravity * dt;
            droplet.position += droplet.velocity * dt;
            droplet.radius -= 7.0 * dt;
        }
        self.droplets.retain(|droplet| droplet.radius > 1.0 && droplet.position.y < BOX_HEIGHT);
        for popup in &mut self.popups {
            popup.age += dt;
        }
        self.popups.retain(|popup| popup.age < POPUP_LIFE);
        self.shake *= (-9.0 * dt).exp();
    }

    pub fn shake_offset(&self) -> Vec2 {
        if self.shake < 0.2 {
            return Vec2::ZERO;
        }
        vec2(gen_range(-self.shake, self.shake), gen_range(-self.shake, self.shake))
    }

    fn splash(&mut self, merge: &Merge, theme: &Theme) {
        let color = theme.blob(merge.level);
        for _ in 0..6 + merge.level {
            let direction = Vec2::from_angle(gen_range(0.0, std::f32::consts::TAU));
            self.droplets.push(Droplet {
                position: merge.position + direction * (12.0 + 5.0 * merge.level as f32),
                velocity: direction * gen_range(60.0, 220.0) - vec2(0.0, 80.0),
                radius: gen_range(2.0, 5.0),
                color,
            });
        }
        if merge.level >= 8 {
            self.shake = self.shake.max(merge.level as f32 * 0.35);
        }
    }
}
