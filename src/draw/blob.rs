//! Jelly look: dark rim, soft vertical gradient and a highlight along the top left.

use macroquad::color::{Color, BLACK, WHITE};
use macroquad::models::{draw_mesh, Mesh};

use super::canvas::{Align, Canvas};
use super::mesh;
use crate::sim::blob::level_area;
use crate::sim::geometry::{mean, Bounds};
use crate::sim::{vec2, Blob, Vec2};
use crate::theme::{fade, mix, Theme};

const SMOOTHING_STEPS: usize = 3;
const RIM: f32 = 2.4;
const FLASH_TIME: f32 = 0.35;
/// Direction the light comes from.
const LIGHT: Vec2 = vec2(-0.5, -0.866);

/// Draw blobs between their last two ticks, `alpha` running from 0 to 1.
pub fn draw_blobs(canvas: &Canvas, blobs: &[Blob], alpha: f32, theme: &Theme, selected: Option<u32>) {
    for blob in blobs {
        draw_body(canvas, blob, alpha, theme, selected == Some(blob.id));
    }
    // Text needs another texture. Drawing all of it last keeps this at two draw calls.
    for blob in blobs {
        draw_label(canvas, blob, alpha, theme);
    }
}

fn draw_body(canvas: &Canvas, blob: &Blob, alpha: f32, theme: &Theme, selected: bool) {
    let points: Vec<Vec2> = blob.last_points.iter().zip(&blob.points).map(|(&a, &b)| a.lerp(b, alpha)).collect();
    let outline = mesh::smooth(&points, SMOOTHING_STEPS);
    let normals = mesh::normals(&outline);
    let triangles = mesh::triangulate(&outline);

    let base = body_color(blob, theme);
    let rim = if selected { WHITE } else { mix(base, BLACK, 0.35) };
    mesh::fill(canvas, &outline, &normals, &triangles, 0.0, |_| rim);

    let bounds = Bounds::of(&outline);
    let height = (bounds.max.y - bounds.min.y).max(1.0);
    let (top, bottom) = (mix(base, WHITE, 0.12), mix(base, BLACK, 0.1));
    let inset = if selected { RIM + 1.2 } else { RIM };
    mesh::fill(canvas, &outline, &normals, &triangles, inset, |p| mix(top, bottom, (p.y - bounds.min.y) / height));

    draw_highlight(canvas, &outline, &normals);
}

/// Blobs flash white when they are made.
fn body_color(blob: &Blob, theme: &Theme) -> Color {
    let flash = (1.0 - blob.since_merge / FLASH_TIME).clamp(0.0, 1.0);
    mix(theme.blob(blob.level), WHITE, flash)
}

/// A translucent band that follows the outline wherever it faces the light.
fn draw_highlight(canvas: &Canvas, outline: &[Vec2], normals: &[Vec2]) {
    const DEPTH: f32 = 6.0;
    const WIDTH: f32 = 3.6;
    let n = outline.len() as u16;
    let mut vertices = Vec::with_capacity(outline.len() * 3);
    for (&p, &normal) in outline.iter().zip(normals) {
        let strength = ((normal.dot(LIGHT) - 0.6) / 0.4).clamp(0.0, 1.0);
        let shine = fade(WHITE, 0.6 * strength.sqrt());
        vertices.push(mesh::vertex(canvas, p - normal * DEPTH, fade(shine, 0.0)));
        vertices.push(mesh::vertex(canvas, p - normal * (DEPTH + WIDTH * 0.5), shine));
        vertices.push(mesh::vertex(canvas, p - normal * (DEPTH + WIDTH), fade(shine, 0.0)));
    }
    let mut indices = Vec::new();
    for i in 0..n {
        if normals[i as usize].dot(LIGHT) < 0.55 {
            continue;
        }
        let (a, b) = (i * 3, (i + 1) % n * 3);
        for band in 0..2 {
            let (a, b) = (a + band, b + band);
            indices.extend([a, b, a + 1, a + 1, b, b + 1]);
        }
    }
    draw_mesh(&Mesh { vertices, indices, texture: None });
}

/// Numbers that do not count towards the score yet are faint.
fn draw_label(canvas: &Canvas, blob: &Blob, alpha: f32, theme: &Theme) {
    let center = mean(&blob.last_points).lerp(blob.center(), alpha);
    let label = blob.value().to_string();
    let radius = (level_area(blob.level) / std::f32::consts::PI).sqrt();
    let size = (radius * 0.7).min(radius * 2.4 / label.len() as f32).max(15.0);
    let ink = mix(body_color(blob, theme), BLACK, 0.78);
    let ink = if blob.counted { ink } else { fade(ink, 0.4) };
    canvas.text(&label, center, size, Align::Center, ink);
}
