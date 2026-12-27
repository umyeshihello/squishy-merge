//! Contacts between two blobs.

use super::blob::Blob;
use super::config::{MAX_PUSH, SKIN_GAP, SOFT_PUSH};
use super::vec2::Vec2;

/// Nearest place on an outline to some point.
#[derive(Clone, Copy)]
struct Nearest {
    /// Index of the point where the edge ends.
    edge_end: usize,
    /// Position along the edge, 0 at its start and 1 at its end.
    t: f32,
    distance_squared: f32,
}

impl Nearest {
    const NONE: Nearest = Nearest { edge_end: usize::MAX, t: 0.0, distance_squared: f32::MAX };

    fn is_some(&self) -> bool {
        self.edge_end != usize::MAX
    }
}

/// Separate two blobs. Returns true when their skins touch.
pub(super) fn separate(a: &mut Blob, b: &mut Blob) -> bool {
    if !a.bounds.overlaps(&b.bounds, SKIN_GAP) {
        return false;
    }
    let a_touches = push_points_out(a, b);
    let b_touches = push_points_out(b, a);
    a_touches || b_touches
}

/// Push every point of `a` out of `b`.
fn push_points_out(a: &mut Blob, b: &mut Blob) -> bool {
    let n = a.points.len();
    let mut touching = false;
    for i in 0..n {
        let point = a.points[i];
        if !b.bounds.contains(point, SKIN_GAP) {
            continue;
        }
        let normal = (a.points[(i + 1) % n] - a.points[(i + n - 1) % n]).outward();
        if let Some((nearest, inside)) = find_contact(&b.points, point, normal) {
            touching = true;
            resolve(a, i, b, nearest, inside);
        }
    }
    touching
}

/// Find where `point` (with outward normal `normal`) should leave the outline,
/// and whether it is currently inside.
fn find_contact(outline: &[Vec2], point: Vec2, normal: Vec2) -> Option<(Nearest, bool)> {
    let mut inside = false;
    let mut nearest = Nearest::NONE;
    // Two skins facing each other are the ones that should separate. Without this,
    // a deep hit could push a point out through the far side.
    let mut nearest_facing = Nearest::NONE;

    let mut start = outline[outline.len() - 1];
    for (edge_end, &end) in outline.iter().enumerate() {
        let edge = end - start;
        let relative = point - start;
        if (start.y > point.y) != (end.y > point.y) && relative.x < edge.x * relative.y / edge.y {
            inside = !inside;
        }
        let t = (relative.dot(edge) / edge.length_squared().max(1e-9)).clamp(0.0, 1.0);
        let candidate = Nearest { edge_end, t, distance_squared: (relative - edge * t).length_squared() };
        if candidate.distance_squared < nearest.distance_squared {
            nearest = candidate;
        }
        if candidate.distance_squared < nearest_facing.distance_squared && normal.dot(edge.outward()) < 0.0 {
            nearest_facing = candidate;
        }
        start = end;
    }

    if inside && nearest_facing.is_some() {
        Some((nearest_facing, true))
    } else if inside || nearest.distance_squared < SKIN_GAP * SKIN_GAP {
        Some((nearest, inside))
    } else {
        None
    }
}

/// Move one point of `a` and one edge of `b` apart, lighter blobs moving further.
fn resolve(a: &mut Blob, point: usize, b: &mut Blob, nearest: Nearest, inside: bool) {
    let end = nearest.edge_end;
    let start = if end == 0 { b.points.len() - 1 } else { end - 1 };
    let on_edge = b.points[start].lerp(b.points[end], nearest.t);

    let distance = nearest.distance_squared.sqrt();
    let outwards = on_edge - a.points[point];
    let direction = if distance < 1e-4 {
        (b.points[end] - b.points[start]).outward().normalized()
    } else if inside {
        outwards * (1.0 / distance)
    } else {
        outwards * (-1.0 / distance)
    };
    let overlap = if inside { SKIN_GAP + distance } else { SKIN_GAP - distance }.min(MAX_PUSH);

    let (start_share, end_share) = (1.0 - nearest.t, nearest.t);
    let (mass_a, mass_b) = (a.point_inverse_mass(), b.point_inverse_mass());
    let total = mass_a + mass_b * (start_share * start_share + end_share * end_share);
    let push = direction * (overlap / total);

    // Moving the previous position as well removes the speed this push would add.
    let silent = ((overlap - SOFT_PUSH) / overlap).max(0.0);
    let shift = |blob: &mut Blob, index: usize, by: Vec2| {
        blob.points[index] += by;
        blob.previous[index] += by * silent;
    };
    shift(a, point, push * mass_a);
    shift(b, start, push * (-mass_b * start_share));
    shift(b, end, push * (-mass_b * end_share));
}
