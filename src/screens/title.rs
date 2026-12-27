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
    let mut y = 300.0;
    if can_continue {
        if ui.button(Rect::new(60.0, y, 328.0, 56.0), "Continue", ui.theme.blob(2)) {
            action = Some(Action::ContinueSaved);
        }
        y += 76.0;
    }
    for mode in Mode::ALL {
        let color = ui.theme.blob(mode.index() as u32 + 4);
        if ui.button(Rect::new(60.0, y, 328.0, 50.0), mode.name(), color) {
            action = Some(Action::Start(mode));
        }
        let caption = match profile.record(mode) {
            Some(time) if mode == Mode::Sprint => format!("Best time {}", format_time(time as f32 / 1000.0)),
            Some(score) => format!("Best {score}"),
            None => mode.description().to_string(),
        };
        ui.canvas.text(&caption, vec2(PAGE.w * 0.5, y + 66.0), 15.0, Align::Center, ui.theme.text);
        y += 86.0;
    }
    if ui.button(Rect::new(60.0, y + 2.0, 328.0, 48.0), "Styles", ui.theme.blob(1)) {
        action = Some(Action::ShowStyles);
    }
    action.or(ui.settings(y + 66.0, profile))
}

/// The name of the game, one colour per letter.
pub fn draw_logo(ui: &Ui) {
    const SIZE: f32 = 76.0;
    const GAP: f32 = 5.0;
    for (word, y, first_color) in [("SQUISHY", 150.0, 0), ("MERGE", 226.0, 7)] {
        let letters: Vec<String> = word.chars().map(String::from).collect();
        let widths: Vec<f32> = letters.iter().map(|letter| ui.canvas.text_width(letter, SIZE)).collect();
        let total = widths.iter().sum::<f32>() + GAP * (letters.len() - 1) as f32;
        let mut x = (PAGE.w - total) * 0.5;
        for (i, (letter, width)) in letters.iter().zip(widths).enumerate() {
            let wobble = (macroquad::time::get_time() as f32 * 2.2 + i as f32 * 0.7).sin() * 4.0;
            let at = vec2(x, y + wobble);
            ui.canvas.text(letter, at + vec2(0.0, 5.0), SIZE, Align::Left, ui.theme.well);
            ui.canvas.text(letter, at, SIZE, Align::Left, ui.theme.blob(first_color + i as u32));
            x += width + GAP;
        }
    }
}
