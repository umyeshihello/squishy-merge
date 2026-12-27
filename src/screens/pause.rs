//! Pause menu on top of the running game.

use macroquad::math::Rect;

use super::{Action, Ui};
use crate::profile::Profile;
use crate::sim::Mode;

pub fn show(ui: &Ui, profile: &Profile, mode: Mode) -> Option<Action> {
    ui.dim(0.8);
    ui.title("Paused", 230.0);
    let button =
        |y: f32, label: &str, color: u32| ui.button(Rect::new(60.0, y, 328.0, 60.0), label, ui.theme.blob(color));
    let resume = button(310.0, "Keep playing", 2);
    let restart = button(394.0, "Start over", 0);
    let title = button(478.0, "Save and quit", 4);
    if resume {
        Some(Action::Unpause)
    } else if restart {
        Some(Action::Start(mode))
    } else if title {
        Some(Action::ShowTitle)
    } else {
        ui.settings(572.0, profile)
    }
}
