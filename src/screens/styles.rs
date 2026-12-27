//! Theme picker, which doubles as the list of awards.

use macroquad::math::Rect;

use super::ui::PAGE;
use super::{Action, Ui};
use crate::awards::Award;
use crate::draw::Align;
use crate::profile::Profile;
use crate::sim::vec2;
use crate::theme::{fade, Theme, THEMES};

const ROW_HEIGHT: f32 = 62.0;
const SWATCHES: u32 = 8;

pub fn show(ui: &Ui, profile: &Profile) -> Option<Action> {
    ui.title("Styles", 62.0);
    let mut action = None;
    for (index, theme) in THEMES.iter().enumerate() {
        let row = Rect::new(24.0, 106.0 + ROW_HEIGHT * index as f32, PAGE.w - 48.0, ROW_HEIGHT - 8.0);
        if profile.is_unlocked(index) {
            draw_unlocked(ui, row, theme, profile.theme_index() == index);
            if ui.tapped(row) {
                action = Some(Action::SelectTheme(index));
            }
        } else if let Some(award) = Award::ALL.into_iter().find(|award| award.theme() == index) {
            draw_locked(ui, row, award);
        }
    }
    if ui.button(Rect::new(60.0, 806.0, 328.0, 54.0), "Back", ui.theme.blob(4)) {
        action = Some(Action::ShowTitle);
    }
    action
}

fn draw_unlocked(ui: &Ui, row: Rect, theme: &Theme, selected: bool) {
    if selected {
        let border = Rect::new(row.x - 3.0, row.y - 3.0, row.w + 6.0, row.h + 6.0);
        ui.canvas.rounded_rect(border, 17.0, ui.theme.text);
    }
    ui.canvas.rounded_rect(row, 14.0, theme.well);
    let y = row.y + row.h * 0.5;
    ui.canvas.text(theme.name, vec2(row.x + 18.0, y), 21.0, Align::Left, theme.text);
    for level in 0..SWATCHES {
        let x = row.right() - 22.0 - 25.0 * (SWATCHES - 1 - level) as f32;
        ui.canvas.circle(vec2(x, y), 10.5, theme.blob(level));
    }
}

fn draw_locked(ui: &Ui, row: Rect, award: Award) {
    ui.canvas.rounded_rect(row, 14.0, fade(ui.theme.frame, 0.3));
    let y = row.y + row.h * 0.5;
    ui.canvas.text(award.description(), vec2(row.x + 18.0, y), 19.0, Align::Left, fade(ui.theme.text, 0.75));
    ui.canvas.text("locked", vec2(row.right() - 18.0, y), 16.0, Align::Right, fade(ui.theme.text, 0.45));
}
