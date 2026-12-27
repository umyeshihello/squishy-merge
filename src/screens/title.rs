//! Title screen with the demo playing behind it.

use macroquad::math::Rect;

use super::ui::PAGE;
use super::{format_time, Action, Ui};
use crate::draw::Align;
use crate::profile::Profile;
use crate::sim::{vec2, Mode};

pub fn show(ui: &Ui, profile: &Profile, can_continue: bool) -> Option<Action> {
    ui.dim(0.62);
    draw_logo(ui);

    let mut action = None;
    let mut y = 330.0;
    if can_continue {
        if ui.button(Rect::new(60.0, y, 328.0, 62.0), "Continue", ui.theme.blob(2)) {
            action = Some(Action::ContinueSaved);
        }
        y += 88.0;
    }
    for mode in Mode::ALL {
        let color = ui.theme.blob(mode.index() as u32 + 4);
        if ui.button(Rect::new(60.0, y, 328.0, 56.0), mode.name(), color) {
            action = Some(Action::Start(mode));
        }
        let caption = match profile.record(mode) {
            Some(time) if mode == Mode::Sprint => format!("Best time {}", format_time(time as f32 / 1000.0)),
            Some(score) => format!("Best {score}"),
            None => mode.description().to_string(),
        };
        ui.canvas.text(&caption, vec2(PAGE.w * 0.5, y + 74.0), 16.0, Align::Center, ui.theme.text);
        y += 98.0;
    }
    if ui.button(Rect::new(60.0, y + 4.0, 328.0, 50.0), "Styles", ui.theme.blob(1)) {
        action = Some(Action::ShowStyles);
    }
    action.or(ui.settings(y + 70.0, profile))
}

/// The name of the game, one colour per letter.
fn draw_logo(ui: &Ui) {
    for (word, y, first_color) in [("SQUISHY", 150.0, 0), ("MERGE", 226.0, 7)] {
        let spacing = 50.0;
        let start = PAGE.w * 0.5 - spacing * (word.len() as f32 - 1.0) * 0.5;
        for (i, letter) in word.chars().enumerate() {
            let wobble = (macroquad::time::get_time() as f32 * 2.2 + i as f32 * 0.7).sin() * 4.0;
            let at = vec2(start + spacing * i as f32, y + wobble);
            ui.canvas.text(&letter.to_string(), at + vec2(0.0, 5.0), 76.0, Align::Center, ui.theme.well);
            ui.canvas.text(&letter.to_string(), at, 76.0, Align::Center, ui.theme.blob(first_color + i as u32));
        }
    }
}
