//! Twins attract each other: nearby skins with the same number reach out and pull.

use super::blob::Blob;
use super::config::{MAGNET_PULL, MAGNET_RANGE, SKIN_GAP};
use super::merging::can_merge;
use super::vec2::Vec2;
use super::Sim;

impl Sim {
    pub(super) fn attract_twins(&mut self, dt: f32) {
        for i in 1..self.blobs.len() {
            let (earlier, later) = self.blobs.split_at_mut(i);
            let b = &mut later[0];
            for a in earlier {
                if a.level == b.level && can_merge(a) && can_merge(b) {
                    attract(a, b, dt);
                }
            }
        }
    }
}

/// Twins weigh the same, so equal and opposite speed changes keep the momentum.
fn attract(a: &mut Blob, b: &mut Blob, dt: f32) {
    if !a.bounds.overlaps(&b.bounds, MAGNET_RANGE) {
        return;
    }
    for i in 0..a.points.len() {
        let point = a.points[i];
        if !b.bounds.contains(point, MAGNET_RANGE) {
            continue;
        }
        let (nearest, towards) = nearest_point(&b.points, point);
        let distance = towards.length();
        if distance <= SKIN_GAP || distance >= MAGNET_RANGE {
            continue;
        }
        let strength = 1.0 - distance / MAGNET_RANGE;
        let pull = towards * (MAGNET_PULL * strength * dt / distance);
        a.velocities[i] += pull;
        b.velocities[nearest] -= pull;
    }
}

/// Index of the outline point closest to `from`, and the way there.
fn nearest_point(outline: &[Vec2], from: Vec2) -> (usize, Vec2) {
    let mut best = (0, outline[0] - from);
    for (i, &p) in outline.iter().enumerate().skip(1) {
        let towards = p - from;
        if towards.length_squared() < best.1.length_squared() {
            best = (i, towards);
        }
    }
    best
}
