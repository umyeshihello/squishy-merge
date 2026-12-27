//! Immediate-mode widgets.

use macroquad::color::Color;
use macroquad::math::Rect;
use macroquad::text::Font;

use crate::draw::{Align, Canvas};
use crate::pointer::Pointer;
use crate::profile::Profile;
use crate::sim::{vec2, Vec2};
use crate::theme::{fade, mix, Theme};

use super::Action;

/// Menus are laid out on a page of this size.
pub const PAGE: Rect = Rect { x: 0.0, y: 0.0, w: 448.0, h: 900.0 };

pub struct Ui<'a> {
    pub canvas: Canvas<'a>,
    pub theme: &'static Theme,
    pointer: &'a Pointer,
}

impl<'a> Ui<'a> {
    pub fn new(font: &'a Font, area: Rect, theme: &'static Theme, pointer: &'a Pointer) -> Ui<'a> {
        Ui { canvas: Canvas::fit(font, area), theme, pointer }
    }

    pub fn finger(&self) -> Vec2 {
        self.canvas.to_world(self.pointer.position)
    }

    fn started_in(&self, rect: Rect) -> bool {
        let origin = self.canvas.to_world(self.pointer.origin);
        rect.contains(macroquad::math::vec2(origin.x, origin.y))
    }

    fn is_over(&self, rect: Rect) -> bool {
        rect.contains(macroquad::math::vec2(self.finger().x, self.finger().y)) && self.started_in(rect)
    }

    /// A tap counts when it starts and ends on the same widget.
    pub fn tapped(&self, rect: Rect) -> bool {
        self.pointer.released && self.is_over(rect)
    }

    pub fn dim(&self, amount: f32) {
        self.canvas.rect(self.canvas.visible(), fade(self.theme.background, amount));
    }

    pub fn button(&self, rect: Rect, label: &str, color: Color) -> bool {
        let sunk = if self.pointer.down && self.is_over(rect) { 4.0 } else { 0.0 };
        let shadow = Rect { y: rect.y + 5.0, ..rect };
        self.canvas.rounded_rect(shadow, 18.0, mix(color, Color::new(0.0, 0.0, 0.0, 1.0), 0.35));
        self.canvas.rounded_rect(Rect { y: rect.y + sunk, ..rect }, 18.0, color);
        let center = vec2(rect.x + rect.w * 0.5, rect.y + rect.h * 0.5 + sunk);
        self.canvas.text(label, center, 25.0, Align::Center, ink_on(color));
        self.tapped(rect)
    }

    pub fn title(&self, text: &str, y: f32) {
        self.canvas.text(text, vec2(PAGE.w * 0.5, y), 44.0, Align::Center, self.theme.text);
    }

    /// Sound and vibration switches, shared by several screens.
    pub fn settings(&self, y: f32, profile: &Profile) -> Option<Action> {
        let switch = |x: f32, name: &str, on: bool| {
            let color = if on { self.theme.blob(3) } else { mix(self.theme.frame, self.theme.background, 0.4) };
            let label = format!("{name} {}", if on { "on" } else { "off" });
            self.button(Rect::new(x, y, 158.0, 50.0), &label, color)
        };
        let sound = switch(60.0, "Sound", profile.sound);
        let vibration = switch(230.0, "Buzz", profile.vibration);
        if sound {
            Some(Action::ToggleSound)
        } else if vibration {
            Some(Action::ToggleVibration)
        } else {
            None
        }
    }
}

/// A readable text colour for the given background.
fn ink_on(color: Color) -> Color {
    let brightness = 0.3 * color.r + 0.59 * color.g + 0.11 * color.b;
    if brightness > 0.45 {
        mix(color, Color::new(0.0, 0.0, 0.0, 1.0), 0.78)
    } else {
        mix(color, Color::new(1.0, 1.0, 1.0, 1.0), 0.88)
    }
}
