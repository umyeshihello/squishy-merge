//! Triangle meshes for filled outlines.

use macroquad::color::Color;
use macroquad::models::{draw_mesh, Mesh, Vertex};

use super::canvas::Canvas;
use crate::sim::geometry::mean;
use crate::sim::Vec2;
use crate::theme::fade;

/// Width of the soft edge in pixels.
const FEATHER: f32 = 1.3;

/// Outward unit normals of a closed outline.
pub fn normals(outline: &[Vec2]) -> Vec<Vec2> {
    let n = outline.len();
    (0..n).map(|i| (outline[(i + 1) % n] - outline[(i + n - 1) % n]).outward().normalized()).collect()
}

/// Round off a closed outline with a Catmull-Rom spline.
pub fn smooth(points: &[Vec2], steps: usize) -> Vec<Vec2> {
    let n = points.len();
    let mut out = Vec::with_capacity(n * steps);
    for i in 0..n {
        let [a, b, c, d] = [points[(i + n - 1) % n], points[i], points[(i + 1) % n], points[(i + 2) % n]];
        for step in 0..steps {
            let t = step as f32 / steps as f32;
            let linear = (c - a) * t;
            let square = (a * 2.0 - b * 5.0 + c * 4.0 - d) * (t * t);
            let cube = (b * 3.0 - a - c * 3.0 + d) * (t * t * t);
            out.push(b + (linear + square + cube) * 0.5);
        }
    }
    out
}

/// Split a simple outline into triangles.
pub fn triangulate(outline: &[Vec2]) -> Vec<u16> {
    if is_convex(outline) {
        return (1..outline.len() as u16 - 1).flat_map(|i| [0, i, i + 1]).collect();
    }
    clip_ears(outline)
}

/// Fill an outline moved inwards by `inset`, with a soft edge around it.
pub fn fill(
    canvas: &Canvas,
    outline: &[Vec2],
    normals: &[Vec2],
    triangles: &[u16],
    inset: f32,
    color: impl Fn(Vec2) -> Color,
) {
    let n = outline.len() as u16;
    let feather = FEATHER * canvas.pixel();
    let mut vertices = Vec::with_capacity(outline.len() * 2);
    for (&p, &normal) in outline.iter().zip(normals) {
        let edge = p - normal * (inset + feather * 0.5);
        vertices.push(vertex(canvas, edge, color(p)));
    }
    for (&p, &normal) in outline.iter().zip(normals) {
        let edge = p - normal * (inset - feather * 0.5);
        vertices.push(vertex(canvas, edge, fade(color(p), 0.0)));
    }
    let mut indices = triangles.to_vec();
    for i in 0..n {
        let j = (i + 1) % n;
        indices.extend([i, j, n + i, n + i, j, n + j]);
    }
    draw_mesh(&Mesh { vertices, indices, texture: None });
}

pub fn vertex(canvas: &Canvas, p: Vec2, color: Color) -> Vertex {
    let p = canvas.to_screen(p);
    Vertex::new(p.x, p.y, 0.0, 0.0, 0.0, color)
}

fn cross(a: Vec2, b: Vec2, c: Vec2) -> f32 {
    (b.x - a.x) * (c.y - a.y) - (b.y - a.y) * (c.x - a.x)
}

fn is_convex(outline: &[Vec2]) -> bool {
    let n = outline.len();
    (0..n).all(|i| cross(outline[i], outline[(i + 1) % n], outline[(i + 2) % n]) >= 0.0)
}

fn clip_ears(outline: &[Vec2]) -> Vec<u16> {
    let mut left: Vec<u16> = (0..outline.len() as u16).collect();
    let mut triangles = Vec::with_capacity(outline.len() * 3);
    let at = |i: u16| outline[i as usize];
    // Starting far from the middle finds ears sooner and avoids slivers.
    let middle = mean(outline);
    if let Some(far) = (0..outline.len()).max_by(|&a, &b| {
        let distance = |i: usize| (outline[i] - middle).length_squared();
        distance(a).total_cmp(&distance(b))
    }) {
        left.rotate_left(far);
    }

    let mut i = 0;
    let mut misses = 0;
    while left.len() > 3 {
        let n = left.len();
        let [a, b, c] = [left[i % n], left[(i + 1) % n], left[(i + 2) % n]];
        let is_ear = cross(at(a), at(b), at(c)) >= 0.0
            && !left.iter().any(|&p| p != a && p != b && p != c && in_triangle(at(p), at(a), at(b), at(c)));
        // An outline that crosses itself can run out of ears. Cut anyway to finish.
        if is_ear || misses > n {
            triangles.extend([a, b, c]);
            left.remove((i + 1) % n);
            misses = 0;
        } else {
            misses += 1;
        }
        i = (i + 1) % left.len();
    }
    triangles.extend(&left);
    triangles
}

fn in_triangle(p: Vec2, a: Vec2, b: Vec2, c: Vec2) -> bool {
    cross(a, b, p) >= 0.0 && cross(b, c, p) >= 0.0 && cross(c, a, p) >= 0.0
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::geometry::area;
    use crate::sim::vec2;

    fn covered(outline: &[Vec2]) -> f32 {
        let triangles = triangulate(outline);
        triangles
            .chunks(3)
            .map(|t| area(&[outline[t[0] as usize], outline[t[1] as usize], outline[t[2] as usize]]))
            .sum()
    }

    #[test]
    fn triangles_cover_concave_outlines() {
        // A peanut, the shape of two blobs that just merged.
        let peanut: Vec<Vec2> = (0..60)
            .map(|i| {
                let angle = std::f32::consts::TAU * i as f32 / 60.0;
                Vec2::from_angle(angle) * (30.0 + 22.0 * (2.0 * angle).cos())
            })
            .collect();
        assert!((covered(&peanut) / area(&peanut) - 1.0).abs() < 0.01);
    }

    #[test]
    fn triangles_cover_convex_outlines() {
        let square = [vec2(0.0, 0.0), vec2(8.0, 0.0), vec2(8.0, 8.0), vec2(0.0, 8.0)];
        assert_eq!(covered(&square), 64.0);
    }

    #[test]
    fn crossing_outlines_do_not_hang() {
        let bow_tie = [vec2(0.0, 0.0), vec2(9.0, 9.0), vec2(9.0, 0.0), vec2(0.0, 9.0)];
        assert_eq!(triangulate(&bow_tie).len(), 6);
    }
}
