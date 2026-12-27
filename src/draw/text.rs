//! Text at any size from a small set of prepared glyph sizes.
//!
//! Macroquad draws every glyph at every pixel size into one texture and uploads all of it
//! again whenever a glyph is missing. In the middle of a game that is a visible stutter, so
//! all glyphs are drawn once at start-up and scaled down to the size that is needed.

use macroquad::color::Color;
use macroquad::miniquad::FilterMode;
use macroquad::text::{draw_text_ex, measure_text, Font, TextParams};

use crate::sim::Vec2;

/// Prepared sizes in pixels. Neighbours are close enough that scaling stays sharp.
const SIZES: [u16; 9] = [16, 23, 32, 45, 64, 90, 128, 181, 256];
/// Only the score, blob numbers and logo get larger than this.
const LARGEST_FULL_SIZE: u16 = 128;
const LARGE_GLYPHS: &str = "0123456789:.SQUISHYMERGE";

/// Draw every glyph the game uses into the font texture.
pub fn prepare_font(font: &mut Font) {
    font.set_filter(FilterMode::Linear);
    let all: String = (' '..='~').collect();
    for size in SIZES {
        let glyphs = if size <= LARGEST_FULL_SIZE { &all } else { LARGE_GLYPHS };
        measure_text(glyphs, Some(font), size, 1.0);
    }
}

/// Text of a certain height, ready to be measured and drawn.
#[derive(Clone, Copy)]
pub struct TextStyle<'a> {
    font: &'a Font,
    prepared_size: u16,
    scale: f32,
}

impl<'a> TextStyle<'a> {
    pub fn new(font: &'a Font, pixels: f32) -> TextStyle<'a> {
        let prepared_size = prepared_size(pixels);
        TextStyle { font, prepared_size, scale: pixels / f32::from(prepared_size) }
    }

    pub fn width(&self, text: &str) -> f32 {
        measure_text(text, Some(self.font), self.prepared_size, self.scale).width
    }

    /// Height of digits and capitals.
    pub fn cap_height(&self) -> f32 {
        measure_text("0", Some(self.font), self.prepared_size, self.scale).height
    }

    /// `at` is the left end of the baseline in screen pixels.
    pub fn draw(&self, text: &str, at: Vec2, color: Color) {
        let params = TextParams {
            font: Some(self.font),
            font_size: self.prepared_size,
            font_scale: self.scale,
            color,
            ..TextParams::default()
        };
        draw_text_ex(text, at.x, at.y, params);
    }
}

/// The smallest prepared size that does not have to be enlarged, if there is one.
fn prepared_size(pixels: f32) -> u16 {
    SIZES.into_iter().find(|&size| f32::from(size) >= pixels).unwrap_or(SIZES[SIZES.len() - 1])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn text_is_scaled_down_rather_than_up() {
        assert_eq!(prepared_size(10.0), 16);
        assert_eq!(prepared_size(45.0), 45);
        assert_eq!(prepared_size(46.0), 64);
        assert_eq!(prepared_size(900.0), 256);
    }
}
