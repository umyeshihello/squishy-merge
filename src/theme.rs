//! Colour styles.

use macroquad::color::Color;

pub struct Theme {
    pub name: &'static str,
    pub background: Color,
    /// Inside of the box.
    pub well: Color,
    pub frame: Color,
    pub text: Color,
    /// Blob colours by level, repeating when they run out.
    blobs: &'static [u32],
}

impl Theme {
    pub fn blob(&self, level: u32) -> Color {
        Color::from_hex(self.blobs[level as usize % self.blobs.len()])
    }
}

/// Mix two colours, `t` running from 0 to 1.
pub fn mix(a: Color, b: Color, t: f32) -> Color {
    let mix = |a: f32, b: f32| a + (b - a) * t;
    Color::new(mix(a.r, b.r), mix(a.g, b.g), mix(a.b, b.b), mix(a.a, b.a))
}

pub fn fade(color: Color, alpha: f32) -> Color {
    Color { a: color.a * alpha, ..color }
}

const fn hex(rgb: u32) -> Color {
    const fn channel(rgb: u32, shift: u32) -> f32 {
        ((rgb >> shift) & 0xff) as f32 / 255.0
    }
    Color::new(channel(rgb, 16), channel(rgb, 8), channel(rgb, 0), 1.0)
}

const fn theme(name: &'static str, [background, well, frame, text]: [u32; 4], blobs: &'static [u32]) -> Theme {
    Theme { name, background: hex(background), well: hex(well), frame: hex(frame), text: hex(text), blobs }
}

/// The first theme is always available, every award unlocks one more.
pub static THEMES: [Theme; 11] = [
    theme(
        "Fruit Bowl",
        [0x22303c, 0x141d26, 0x415a6b, 0xfff3dc],
        &[
            0xff6b6b, 0xffc048, 0x7ed957, 0x36cfc9, 0x4d9dff, 0xa77bff, 0xff7ac6, 0xff9250, 0xd4e157, 0x2fd68b,
            0x5cc8ff, 0x7c83ff, 0xe667e0, 0xf5e6c8,
        ],
    ),
    theme(
        "Milk Bar",
        [0xf3e4d3, 0xfffaf3, 0xc9a78b, 0x5a4034],
        &[0xf7a8a0, 0xf9cf8f, 0xc7dd9c, 0x9bd8c5, 0xa3c9ee, 0xc4b2ea, 0xf0b0d3, 0xd8b99a],
    ),
    theme(
        "Tide Pool",
        [0x0d3b4c, 0x082732, 0x1f6f82, 0xd9fbff],
        &[0xffd6a5, 0xff9f80, 0xf76c5e, 0x8be0d4, 0x3fb8af, 0x4f9de0, 0x9ad1f5, 0xe4f3b1],
    ),
    theme(
        "Moss",
        [0x26301f, 0x171e13, 0x55683f, 0xeef3d6],
        &[0xe3d26f, 0xb5c24c, 0x7fa650, 0x4f8f5b, 0xcf8a4a, 0xa95c42, 0xd9b48f, 0x8fc1a9],
    ),
    theme(
        "Lava Lamp",
        [0x3a0f1d, 0x210811, 0x8a2a35, 0xffe2c4],
        &[0xffe066, 0xffb238, 0xff7f2a, 0xff4d3d, 0xe0315f, 0xb8267f, 0xff8fa3, 0xffd0a8],
    ),
    theme(
        "Blueprint",
        [0x17408b, 0x0f2f6b, 0x7ea6e8, 0xf2f7ff],
        &[0xffffff, 0xd6e6ff, 0xaccbff, 0x86b2ff, 0x62d2ff, 0x9af0e4, 0xf6f3a3, 0xffc9a3],
    ),
    theme(
        "Newsprint",
        [0xe9e6df, 0xf8f6f1, 0x3b3a37, 0x22211f],
        &[0xf0ece2, 0xd9d4c8, 0xc0bab0, 0xa7a197, 0xe2563b, 0x8f8a82, 0xcfc4a5, 0xb3c0bd],
    ),
    theme(
        "Arcade",
        [0x101014, 0x000000, 0x3a3a46, 0xf5f5f5],
        &[0xff3864, 0xffd23f, 0x3bf4a0, 0x2de2e6, 0x4f7cff, 0xb967ff, 0xff6ec7, 0xff8c1a],
    ),
    theme(
        "Sherbet",
        [0x7b3f61, 0x5a2a46, 0xf2a7c3, 0xfff0f6],
        &[0xffe1a8, 0xffc4a3, 0xff9eae, 0xf5b5e8, 0xcdb7ff, 0xb0dcff, 0xb6f2d3, 0xf4f7a6],
    ),
    theme(
        "Desert",
        [0xc96f3b, 0x7d3b23, 0xf0b070, 0xfff0d8],
        &[0xf8d9a0, 0xf2b35e, 0xe98a4c, 0x9fc6a0, 0x5e9d99, 0xd96c6c, 0xf6eac2, 0xc79ad1],
    ),
    theme(
        "Champion",
        [0x1d1a12, 0x0e0c07, 0xc79a3a, 0xfff2c9],
        &[0xfff0b3, 0xffd966, 0xf5b83d, 0xd99427, 0xe8e4da, 0xc4c0b8, 0xe9a27c, 0xb9713f],
    ),
];
