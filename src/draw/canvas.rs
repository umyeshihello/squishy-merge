//! Maps world units to screen pixels and offers anti-aliased basic shapes.

use std::f32::consts::{FRAC_PI_2, TAU};

use macroquad::color::Color;
use macroquad::math::{self, Rect};
use macroquad::shapes::draw_rectangle;
use macroquad::text::Font;
use macroquad::window::{screen_height, screen_width};

use super::mesh;
use super::text::TextStyle;
use crate::sim::{vec2, Vec2};

#[derive(Clone, Copy)]
pub enum Align {
    Left,
    Center,
    Right,
}

#[derive(Clone)]
pub struct Canvas<'a> {
    font: &'a Font,
    /// Pixels per world unit.
    scale: f32,
    /// Screen position of the world origin.
    origin: Vec2,
}

impl<'a> Canvas<'a> {
    /// Show `area` as large as possible in the middle of the screen.
    pub fn fit(font: &'a Font, area: Rect) -> Canvas<'a> {
        let scale = (screen_width() / area.w).min(screen_height() / area.h);
        let center = vec2(area.x + area.w * 0.5, area.y + area.h * 0.5);
        let origin = vec2(screen_width(), screen_height()) * 0.5 - center * scale;
        Canvas { font, scale, origin }
    }

    /// The same view moved by some world units.
    pub fn shifted(&self, by: Vec2) -> Canvas<'a> {
        Canvas { origin: self.origin + by * self.scale, ..self.clone() }
    }

    pub fn to_screen(&self, p: Vec2) -> Vec2 {
        self.origin + p * self.scale
    }

    pub fn to_world(&self, pixel: math::Vec2) -> Vec2 {
        (vec2(pixel.x, pixel.y) - self.origin) * (1.0 / self.scale)
    }

    /// Size of one pixel in world units.
    pub fn pixel(&self) -> f32 {
        1.0 / self.scale
    }

    /// The whole screen in world units.
    pub fn visible(&self) -> Rect {
        let corner = self.to_world(math::Vec2::ZERO);
        Rect::new(corner.x, corner.y, screen_width() / self.scale, screen_height() / self.scale)
    }

    pub fn rect(&self, rect: Rect, color: Color) {
        let corner = self.to_screen(vec2(rect.x, rect.y));
        draw_rectangle(corner.x, corner.y, rect.w * self.scale, rect.h * self.scale, color);
    }

    pub fn rounded_rect(&self, rect: Rect, radius: f32, color: Color) {
        const STEPS: usize = 8;
        let corners = [
            vec2(rect.right() - radius, rect.bottom() - radius),
            vec2(rect.x + radius, rect.bottom() - radius),
            vec2(rect.x + radius, rect.y + radius),
            vec2(rect.right() - radius, rect.y + radius),
        ];
        let mut outline = Vec::with_capacity(4 * (STEPS + 1));
        for (quarter, corner) in corners.into_iter().enumerate() {
            for step in 0..=STEPS {
                let angle = FRAC_PI_2 * (quarter as f32 + step as f32 / STEPS as f32);
                outline.push(corner + Vec2::from_angle(angle) * radius);
            }
        }
        self.polygon(&outline, color);
    }

    pub fn circle(&self, center: Vec2, radius: f32, color: Color) {
        let count = ((radius * self.scale) as usize).clamp(12, 64);
        let outline: Vec<Vec2> =
            (0..count).map(|i| center + Vec2::from_angle(TAU * i as f32 / count as f32) * radius).collect();
        self.polygon(&outline, color);
    }

    pub fn ring(&self, center: Vec2, radius: f32, thickness: f32, color: Color) {
        const STEPS: usize = 48;
        let at = |step: usize| center + Vec2::from_angle(TAU * step as f32 / STEPS as f32) * radius;
        for step in 0..STEPS {
            self.line(at(step), at(step + 1), thickness, color);
        }
    }

    /// Fill any simple outline with positive area.
    pub fn polygon(&self, outline: &[Vec2], color: Color) {
        let triangles = mesh::triangulate(outline);
        mesh::fill(self, outline, &mesh::normals(outline), &triangles, 0.0, |_| color);
    }

    pub fn line(&self, from: Vec2, to: Vec2, width: f32, color: Color) {
        let side = (to - from).outward().normalized() * (width * 0.5);
        self.polygon(&[from + side, to + side, to - side, from - side], color);
    }

    /// Width of a text in world units.
    pub fn text_width(&self, text: &str, size: f32) -> f32 {
        TextStyle::new(self.font, size * self.scale).width(text) / self.scale
    }

    /// Draw text whose vertical middle sits at `at.y`.
    pub fn text(&self, text: &str, at: Vec2, size: f32, align: Align, color: Color) {
        let style = TextStyle::new(self.font, size * self.scale);
        let at = self.to_screen(at);
        let x = match align {
            Align::Left => at.x,
            Align::Center => at.x - style.width(text) * 0.5,
            Align::Right => at.x - style.width(text),
        };
        // Centre on the height of digits and capitals instead of the actual glyphs, so
        // the baseline does not jump around while a number changes.
        style.draw(text, vec2(x, at.y + style.cap_height() * 0.5), color);
    }
}
