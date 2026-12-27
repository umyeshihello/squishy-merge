//! Spring-loaded bumpers in the side walls. Pushing both in ends the run.

use super::blob::{Blob, Side};
use super::config::*;
use super::vec2::{vec2, Vec2};

#[derive(Clone, Debug)]
pub struct Bumper {
    side: Side,
    wall_x: f32,
    /// How far the bumper is pushed in, from 0 to `BUMPER_TRAVEL`.
    offset: f32,
    /// Offset at the start of the current tick, for smooth rendering between ticks.
    last_offset: f32,
    velocity: f32,
}

impl Bumper {
    pub(super) fn new(side: Side, box_width: f32) -> Bumper {
        let wall_x = match side {
            Side::Left => 0.0,
            Side::Right => box_width,
        };
        Bumper { side, wall_x, offset: 0.0, last_offset: 0.0, velocity: 0.0 }
    }

    /// Center between the last two ticks, `alpha` running from 0 to 1.
    pub fn center_at(&self, alpha: f32) -> Vec2 {
        self.center(self.last_offset + (self.offset - self.last_offset) * alpha)
    }

    fn center(&self, offset: f32) -> Vec2 {
        let sticking_out = BUMPER_TRAVEL - offset;
        vec2(self.wall_x + self.side.inward() * (sticking_out - BUMPER_RADIUS), BUMPER_Y)
    }

    /// 0 at rest, 1 when fully pushed in.
    pub fn press(&self) -> f32 {
        self.offset / BUMPER_TRAVEL
    }

    pub fn is_pressed(&self) -> bool {
        self.press() >= BUMPER_PRESSED
    }

    pub(super) fn begin_tick(&mut self) {
        self.last_offset = self.offset;
    }

    pub(super) fn substep(&mut self, blobs: &mut [Blob], dt: f32) {
        let before = self.offset;
        self.velocity += (-BUMPER_SPRING * self.offset - BUMPER_DAMPING * self.velocity) * dt;
        self.offset += self.velocity * dt;
        for blob in blobs.iter_mut() {
            self.collide(blob);
        }
        self.offset = self.offset.clamp(0.0, BUMPER_TRAVEL);
        self.velocity = ((self.offset - before) / dt).clamp(-BUMPER_MAX_SPEED, BUMPER_MAX_SPEED);
    }

    fn collide(&mut self, blob: &mut Blob) {
        if blob.bounds.min.y > BUMPER_Y + BUMPER_RADIUS || blob.bounds.max.y < BUMPER_Y - BUMPER_RADIUS {
            return;
        }
        let blob_mass = blob.point_inverse_mass();
        for point in &mut blob.points {
            let away = *point - self.center(self.offset);
            let distance = away.length();
            let overlap = BUMPER_RADIUS + WALL_MARGIN - distance;
            if overlap <= 0.0 || distance < 1e-3 {
                continue;
            }
            let normal = away * (1.0 / distance);
            // The bumper only slides sideways, so it only takes the horizontal share.
            let sideways = (normal.x * self.side.inward()).max(0.0);
            let push = overlap / (blob_mass + sideways * sideways / BUMPER_MASS);
            *point += normal * (push * blob_mass);
            self.offset += push * sideways / BUMPER_MASS;
        }
    }

    #[cfg(test)]
    pub(super) fn push_in(&mut self) {
        self.offset = BUMPER_TRAVEL;
    }
}
