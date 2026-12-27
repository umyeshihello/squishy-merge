//! Helpers for closed outlines. Outlines have positive area: with y pointing down
//! they run clockwise on screen.

use super::vec2::{vec2, Vec2};

/// Axis-aligned bounding box.
#[derive(Clone, Copy, Debug, Default)]
pub struct Bounds {
    pub min: Vec2,
    pub max: Vec2,
}

impl Bounds {
    pub fn of(points: &[Vec2]) -> Bounds {
        let mut min = vec2(f32::MAX, f32::MAX);
        let mut max = vec2(f32::MIN, f32::MIN);
        for p in points {
            min = vec2(min.x.min(p.x), min.y.min(p.y));
            max = vec2(max.x.max(p.x), max.y.max(p.y));
        }
        Bounds { min, max }
    }

    pub fn contains(&self, p: Vec2, margin: f32) -> bool {
        p.x >= self.min.x - margin
            && p.x <= self.max.x + margin
            && p.y >= self.min.y - margin
            && p.y <= self.max.y + margin
    }

    pub fn overlaps(&self, other: &Bounds, margin: f32) -> bool {
        self.min.x - margin <= other.max.x
            && other.min.x - margin <= self.max.x
            && self.min.y - margin <= other.max.y
            && other.min.y - margin <= self.max.y
    }

    pub fn encloses(&self, other: &Bounds) -> bool {
        self.contains(other.min, 0.0) && self.contains(other.max, 0.0)
    }
}

pub fn area(outline: &[Vec2]) -> f32 {
    let mut doubled = 0.0;
    let mut a = outline[outline.len() - 1];
    for &b in outline {
        doubled += a.x * b.y - b.x * a.y;
        a = b;
    }
    doubled * 0.5
}

pub fn mean(points: &[Vec2]) -> Vec2 {
    let sum = points.iter().fold(Vec2::ZERO, |sum, &p| sum + p);
    sum * (1.0 / points.len() as f32)
}

/// Even-odd test for a point in a closed outline.
pub fn contains(outline: &[Vec2], p: Vec2) -> bool {
    let mut inside = false;
    let mut a = outline[outline.len() - 1];
    for &b in outline {
        if (a.y > p.y) != (b.y > p.y) && p.x - a.x < (b.x - a.x) * (p.y - a.y) / (b.y - a.y) {
            inside = !inside;
        }
        a = b;
    }
    inside
}

/// Indices of the closest pair of points between two outlines.
pub fn closest_points(a: &[Vec2], b: &[Vec2]) -> (usize, usize) {
    let mut best = (0, 0);
    let mut best_distance = f32::MAX;
    for (i, &p) in a.iter().enumerate() {
        for (j, &q) in b.iter().enumerate() {
            let distance = (p - q).length_squared();
            if distance < best_distance {
                best_distance = distance;
                best = (i, j);
            }
        }
    }
    best
}

/// Spread `count` points evenly along a closed outline, interpolating the velocities too.
pub fn resample(points: &[Vec2], velocities: &[Vec2], count: usize) -> (Vec<Vec2>, Vec<Vec2>) {
    let n = points.len();
    let edge_length = |i: usize| (points[(i + 1) % n] - points[i]).length();
    let step = (0..n).map(edge_length).sum::<f32>() / count as f32;

    let mut new_points = Vec::with_capacity(count);
    let mut new_velocities = Vec::with_capacity(count);
    let mut edge = 0;
    let mut walked = 0.0;
    for k in 0..count {
        let target = k as f32 * step;
        while edge < n - 1 && walked + edge_length(edge) < target {
            walked += edge_length(edge);
            edge += 1;
        }
        let t = ((target - walked) / edge_length(edge).max(1e-6)).clamp(0.0, 1.0);
        let next = (edge + 1) % n;
        new_points.push(points[edge].lerp(points[next], t));
        new_velocities.push(velocities[edge].lerp(velocities[next], t));
    }
    (new_points, new_velocities)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn square() -> Vec<Vec2> {
        vec![vec2(0.0, 0.0), vec2(10.0, 0.0), vec2(10.0, 10.0), vec2(0.0, 10.0)]
    }

    #[test]
    fn square_has_positive_area() {
        assert_eq!(area(&square()), 100.0);
    }

    #[test]
    fn point_containment() {
        assert!(contains(&square(), vec2(5.0, 5.0)));
        assert!(!contains(&square(), vec2(15.0, 5.0)));
        assert!(!contains(&square(), vec2(-1.0, 5.0)));
    }

    #[test]
    fn resampling_keeps_the_shape() {
        let outline = square();
        let (points, velocities) = resample(&outline, &[Vec2::ZERO; 4], 40);
        assert_eq!((points.len(), velocities.len()), (40, 40));
        assert!((area(&points) - 100.0).abs() < 0.1);
    }
}
