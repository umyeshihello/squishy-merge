//! A soft blob: a closed ring of points held together by its skin and its filling.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use super::config::*;
use super::geometry::{self, Bounds};
use super::vec2::{vec2, Vec2};

/// A side wall of the box.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    Left,
    Right,
}

impl Side {
    pub const BOTH: [Side; 2] = [Side::Left, Side::Right];

    pub fn index(self) -> usize {
        self as usize
    }

    /// Horizontal direction pointing from this wall into the box.
    pub fn inward(self) -> f32 {
        match self {
            Side::Left => 1.0,
            Side::Right => -1.0,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BlobState {
    /// Sliding in through a wall.
    Entering(Side),
    /// Waiting on the launcher bar.
    Bar,
    /// Launched, falling or piled up.
    Free,
}

#[derive(Clone, Debug)]
pub struct Blob {
    pub id: u32,
    /// The blob shows the number 2^level.
    pub level: u32,
    pub state: BlobState,
    /// Only blobs made by a merge count towards the score.
    pub counted: bool,
    /// Whether it has touched the floor, or a blob that has.
    pub grounded: bool,
    /// Length of the merge chain that made this blob.
    pub chain: u32,
    /// Seconds since this blob was made by a merge.
    pub since_merge: f32,
    pub points: Vec<Vec2>,
    /// Points at the start of the current tick, for smooth rendering between ticks.
    pub(super) last_points: Vec<Vec2>,
    pub(super) velocities: Vec<Vec2>,
    /// Points at the start of the current substep.
    pub(super) previous: Vec<Vec2>,
    pub(super) bounds: Bounds,
    /// Area this blob grows (or shrinks) from after a merge.
    pub(super) start_area: f32,
}

/// Resting area of a blob of the given level.
pub fn level_area(level: u32) -> f32 {
    BASE_AREA * AREA_GROWTH.powi(level as i32)
}

/// Width of a blob of the given level when squeezed into the launcher bar.
pub fn bar_width(level: u32) -> f32 {
    let caps = PI * BAR_RADIUS * BAR_RADIUS;
    (level_area(level) - caps) / (2.0 * BAR_RADIUS) + 2.0 * BAR_RADIUS
}

pub(super) fn point_count(level: u32) -> usize {
    ((circumference(level_area(level)) / POINT_SPACING) as usize).max(MIN_POINTS)
}

/// Circumference of a circle with the given area.
fn circumference(area: f32) -> f32 {
    2.0 * (PI * area).sqrt()
}

impl Blob {
    pub(super) fn new(id: u32, level: u32, state: BlobState, points: Vec<Vec2>, velocities: Vec<Vec2>) -> Blob {
        debug_assert_eq!(points.len(), velocities.len());
        Blob {
            id,
            level,
            state,
            counted: false,
            grounded: false,
            chain: 0,
            since_merge: f32::MAX,
            last_points: points.clone(),
            previous: points.clone(),
            bounds: Bounds::of(&points),
            start_area: level_area(level),
            points,
            velocities,
        }
    }

    pub(super) fn circle(id: u32, level: u32, state: BlobState, center: Vec2, area: f32) -> Blob {
        let count = point_count(level);
        let radius = (area / PI).sqrt();
        let points = (0..count).map(|i| center + Vec2::from_angle(TAU * i as f32 / count as f32) * radius).collect();
        Blob::new(id, level, state, points, vec![Vec2::ZERO; count])
    }

    /// A blob squeezed into the shape it has on the launcher bar.
    pub(super) fn capsule(id: u32, level: u32, state: BlobState, center: Vec2) -> Blob {
        const CAP_STEPS: usize = 12;
        let half = (bar_width(level) * 0.5 - BAR_RADIUS).max(0.5);
        let cap = |offset: f32, start: f32| {
            (0..=CAP_STEPS).map(move |k| {
                let angle = start + PI * k as f32 / CAP_STEPS as f32;
                center + vec2(offset, 0.0) + Vec2::from_angle(angle) * BAR_RADIUS
            })
        };
        let outline: Vec<Vec2> = cap(half, -FRAC_PI_2).chain(cap(-half, FRAC_PI_2)).collect();
        let still = vec![Vec2::ZERO; outline.len()];
        let (points, velocities) = geometry::resample(&outline, &still, point_count(level));
        Blob::new(id, level, state, points, velocities)
    }

    /// The number shown on the blob.
    pub fn value(&self) -> u64 {
        1 << self.level
    }

    pub fn center(&self) -> Vec2 {
        geometry::mean(&self.points)
    }

    /// Outline between the last two ticks, `alpha` running from 0 to 1.
    pub fn points_at(&self, alpha: f32) -> Vec<Vec2> {
        self.last_points.iter().zip(&self.points).map(|(last, &now)| last.lerp(now, alpha)).collect()
    }

    /// Center between the last two ticks.
    pub fn center_at(&self, alpha: f32) -> Vec2 {
        geometry::mean(&self.last_points).lerp(self.center(), alpha)
    }

    pub fn velocity(&self) -> Vec2 {
        geometry::mean(&self.velocities)
    }

    pub fn contains(&self, p: Vec2) -> bool {
        self.bounds.contains(p, 0.0) && geometry::contains(&self.points, p)
    }

    /// Whether the blob belongs to the launcher rather than the pile.
    pub fn is_on_bar(&self) -> bool {
        self.state != BlobState::Free
    }

    pub fn is_entering(&self) -> bool {
        matches!(self.state, BlobState::Entering(_))
    }

    /// Area the filling currently aims for.
    pub(super) fn target_area(&self) -> f32 {
        let t = (self.since_merge / GROW_TIME).clamp(0.0, 1.0);
        let eased = t * t * (3.0 - 2.0 * t);
        self.start_area + (level_area(self.level) - self.start_area) * eased
    }

    /// Inverse mass of a single outline point.
    pub(super) fn point_inverse_mass(&self) -> f32 {
        self.points.len() as f32 / level_area(self.level)
    }

    pub(super) fn update_bounds(&mut self) {
        self.bounds = Bounds::of(&self.points);
    }

    /// Solve the forces that hold the blob together.
    pub(super) fn solve_shape(&mut self) {
        let target = self.target_area();
        self.solve_skin(circumference(target) / self.points.len() as f32);
        self.smooth_skin();
        self.solve_filling(target);
    }

    /// The skin stretches easily, which makes blobs squishy, but resists bunching up.
    fn solve_skin(&mut self, rest_length: f32) {
        let n = self.points.len();
        for i in 0..n {
            let j = if i + 1 == n { 0 } else { i + 1 };
            let edge = self.points[j] - self.points[i];
            let length = edge.length().max(1e-4);
            let stiffness = if length > rest_length { SKIN_STRETCH } else { SKIN_COMPRESS };
            let correction = edge * ((length - rest_length) / length * 0.5 * stiffness);
            self.points[i] += correction;
            self.points[j] -= correction;
        }
    }

    /// Pull every point slightly towards its neighbours to iron out kinks.
    fn smooth_skin(&mut self) {
        self.map_points(|before, here, after| here.lerp((before + after) * 0.5, SKIN_SMOOTHING));
    }

    /// The filling is nearly incompressible: move points along the area gradient.
    fn solve_filling(&mut self, target: f32) {
        let n = self.points.len();
        let error = geometry::area(&self.points) - target;
        let gradient_squared: f32 =
            (0..n).map(|i| (self.points[(i + 1) % n] - self.points[(i + n - 1) % n]).length_squared() * 0.25).sum();
        let k = (error / gradient_squared.max(1.0) * AREA_STIFFNESS).clamp(-0.5, 0.5);
        self.map_points(|before, here, after| here - (after - before).outward() * (0.5 * k));
    }

    /// Replace every point with a function of its old position and its old neighbours.
    fn map_points(&mut self, f: impl Fn(Vec2, Vec2, Vec2) -> Vec2) {
        let n = self.points.len();
        let first = self.points[0];
        let mut before = self.points[n - 1];
        for i in 0..n {
            let here = self.points[i];
            let after = if i + 1 == n { first } else { self.points[i + 1] };
            self.points[i] = f(before, here, after);
            before = here;
        }
    }
}
