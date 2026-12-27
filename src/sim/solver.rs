//! One physics substep: position-based dynamics on the blob outlines.

use super::blob::{Blob, BlobState, Side};
use super::config::*;
use super::contact;
use super::vec2::{vec2, Vec2};
use super::Sim;

impl Sim {
    pub(super) fn substep(&mut self, dt: f32) {
        self.attract_twins(dt);
        let gravity = self.gravity();
        for blob in &mut self.blobs {
            integrate(blob, gravity, self.width * 0.5, dt);
            blob.solve_shape();
            blob.update_bounds();
        }
        self.separate_blobs();
        for bumper in &mut self.bumpers {
            bumper.substep(&mut self.blobs, dt);
        }
        for blob in &mut self.blobs {
            let on_floor = keep_in_box(blob, self.width, self.height);
            update_velocities(blob, on_floor, dt);
            blob.update_bounds();
            finish_entering(blob, self.width);
        }
    }

    fn separate_blobs(&mut self) {
        for i in 1..self.blobs.len() {
            let (earlier, later) = self.blobs.split_at_mut(i);
            let b = &mut later[0];
            for a in earlier {
                if !contact::separate(a, b) {
                    continue;
                }
                if a.level == b.level {
                    self.twins.push((a.id, b.id));
                }
                if a.state == BlobState::Free && b.state == BlobState::Free {
                    let grounded = a.grounded || b.grounded;
                    a.grounded = grounded;
                    b.grounded = grounded;
                }
            }
        }
    }
}

/// Apply forces and move the points by their velocities.
fn integrate(blob: &mut Blob, gravity: Vec2, bar_center: f32, dt: f32) {
    let mean = blob.velocity();
    let acceleration = match blob.state {
        BlobState::Free => gravity - mean * AIR_DRAG,
        BlobState::Bar => {
            let pull = (bar_center - blob.center().x) * BAR_PULL;
            vec2(pull.clamp(-BAR_PULL_MAX, BAR_PULL_MAX) - mean.x * BAR_DRAG, 0.0)
        }
        BlobState::Entering(_) => Vec2::ZERO,
    };
    let wobble = (1.0 - WOBBLE_DAMPING * dt).max(0.0);
    for i in 0..blob.points.len() {
        let mut velocity = mean.lerp(blob.velocities[i], wobble) + acceleration * dt;
        if let BlobState::Entering(side) = blob.state {
            velocity.x = side.inward() * ENTER_SPEED;
        }
        let speed = velocity.length();
        if speed > MAX_SPEED {
            velocity = velocity * (MAX_SPEED / speed);
        }
        blob.previous[i] = blob.points[i];
        blob.points[i] += velocity * dt;
    }
}

/// Clamp a blob to the box. Returns true when it rests on the floor.
fn keep_in_box(blob: &mut Blob, width: f32, height: f32) -> bool {
    let state = blob.state;
    let mut on_floor = false;
    for p in &mut blob.points {
        if state == BlobState::Free {
            p.y = p.y.max(WALL_MARGIN);
        } else {
            // The bar is a soft channel, so blobs squeeze into it gradually.
            let channel = p.y.clamp(BAR_Y - BAR_RADIUS, BAR_Y + BAR_RADIUS);
            p.y += (channel - p.y) * 0.35;
        }
        if state != BlobState::Entering(Side::Left) {
            p.x = p.x.max(WALL_MARGIN);
        }
        if state != BlobState::Entering(Side::Right) {
            p.x = p.x.min(width - WALL_MARGIN);
        }
        if p.y > height - WALL_MARGIN {
            p.y = height - WALL_MARGIN;
            on_floor = true;
        }
        let below_corners = p.y - (height - CORNER);
        let into_left = below_corners - p.x;
        if into_left > 0.0 {
            *p += vec2(into_left * 0.5, -into_left * 0.5);
            on_floor = true;
        }
        let into_right = below_corners - (width - p.x);
        if into_right > 0.0 {
            *p += vec2(-into_right * 0.5, -into_right * 0.5);
            on_floor = true;
        }
    }
    on_floor
}

fn update_velocities(blob: &mut Blob, on_floor: bool, dt: f32) {
    let friction = if on_floor { FLOOR_FRICTION } else { 1.0 };
    for ((velocity, point), previous) in blob.velocities.iter_mut().zip(&blob.points).zip(&blob.previous) {
        *velocity = (*point - *previous) * (1.0 / dt);
        velocity.x *= friction;
    }
    blob.grounded |= on_floor;
}

/// A blob that is fully through the wall joins the bar.
fn finish_entering(blob: &mut Blob, width: f32) {
    let arrived = match blob.state {
        BlobState::Entering(Side::Left) => blob.bounds.min.x > 2.0 * WALL_MARGIN,
        BlobState::Entering(Side::Right) => blob.bounds.max.x < width - 2.0 * WALL_MARGIN,
        BlobState::Bar | BlobState::Free => false,
    };
    if arrived {
        blob.state = BlobState::Bar;
    }
}
