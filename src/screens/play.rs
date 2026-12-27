//! The game itself: score, box, hints and the result at the end.

use macroquad::color::WHITE;
use macroquad::math::Rect;

use super::{format_time, Action, Ui};
use crate::draw::{draw_board, Align, ALARM};
use crate::profile::Profile;
use crate::session::Session;
use crate::sim::{vec2, Mode, Sim, Vec2};
use crate::theme::fade;

const SIDE_MARGIN: f32 = 24.0;
const HEADER: f32 = 150.0;
const FOOTER: f32 = 70.0;
const MENU_BUTTON: Rect = Rect { x: -14.0, y: -112.0, w: 56.0, h: 56.0 };
/// Give the player a moment to see what happened before showing the result.
const RESULT_DELAY: f32 = 1.0;

/// The part of the world this screen shows.
pub fn view(sim: &Sim) -> Rect {
    Rect::new(-SIDE_MARGIN, -HEADER, sim.width() + 2.0 * SIDE_MARGIN, HEADER + sim.height() + FOOTER)
}

/// Whether a gesture starting here should aim, rather than press a button.
pub fn accepts_aim(ui: &Ui) -> bool {
    ui.finger().y > MENU_BUTTON.bottom()
}

pub fn show(ui: &Ui, session: &Session, profile: &Profile, alpha: f32) -> Option<Action> {
    let sim = &session.sim;
    let shaken = ui.canvas.shifted(session.effects.shake_offset());
    draw_board(&shaken, sim, alpha, ui.theme, session.aim.as_ref(), Some(&session.effects));
    draw_header(ui, session, profile);
    if let Some(aim) = &session.aim {
        draw_cancel_zone(ui, sim, aim.shot().is_none());
    }
    draw_footer(ui, session);
    if session.over_for > RESULT_DELAY {
        return show_result(ui, session);
    }
    let menu_visible = !sim.is_over() && session.aim.is_none();
    (menu_visible && menu_button(ui)).then_some(Action::Pause)
}

fn draw_header(ui: &Ui, session: &Session, profile: &Profile) {
    let sim = &session.sim;
    let middle = sim.width() * 0.5;
    ui.canvas.text(&headline(sim), vec2(middle, -88.0), 56.0, Align::Center, ui.theme.text);

    let caption = match profile.record(sim.mode()) {
        Some(record) if sim.mode() == Mode::Sprint => format!("best {}", format_time(record as f32 / 1000.0)),
        Some(record) => format!("best {record}"),
        None => sim.mode().name().to_lowercase(),
    };
    let caption = if sim.goal_reached() { "hit both bumpers!".to_string() } else { caption };
    ui.canvas.text(&caption, vec2(middle, -42.0), 18.0, Align::Center, fade(ui.theme.text, 0.6));

    for (i, popup) in session.effects.popups.iter().enumerate() {
        let at = vec2(sim.width(), -96.0 + 21.0 * i as f32);
        ui.canvas.text(&format!("+{}", popup.points), at, 20.0, Align::Right, fade(ui.theme.text, popup.strength()));
    }
}

/// Hints for new players and, in tilt mode, the level.
fn draw_footer(ui: &Ui, session: &Session) {
    let sim = &session.sim;
    let below = |distance: f32| vec2(sim.width() * 0.5, sim.height() + distance);
    let hint = |text: &str| ui.canvas.text(text, below(32.0), 19.0, Align::Center, ui.theme.text);
    match (sim.mode(), session.has_shot) {
        (Mode::Tilt, false) => hint("Tip your phone to shift gravity"),
        (_, false) => hint("Drag to aim, let go to shoot"),
        (_, true) => {}
    }
    if sim.mode() == Mode::Tilt {
        draw_level(ui, below(54.0), sim.tilt());
    }
}

/// Like a spirit level, but the ball rolls to where things fall.
fn draw_level(ui: &Ui, center: Vec2, tilt: f32) {
    const HALF_WIDTH: f32 = 90.0;
    const RADIUS: f32 = 9.0;
    let tube = Rect::new(center.x - HALF_WIDTH, center.y - RADIUS, 2.0 * HALF_WIDTH, 2.0 * RADIUS);
    ui.canvas.rounded_rect(tube, RADIUS, ui.theme.frame);
    ui.canvas.line(center - vec2(0.0, RADIUS), center + vec2(0.0, RADIUS), 2.0, fade(ui.theme.text, 0.4));
    let ball = center + vec2(tilt * (HALF_WIDTH - RADIUS), 0.0);
    ui.canvas.circle(ball, RADIUS - 1.5, ui.theme.blob(1));
}

/// Tells the player that letting go up here cancels the shot.
fn draw_cancel_zone(ui: &Ui, sim: &Sim, active: bool) {
    let zone = Rect::new(-14.0, -140.0, sim.width() + 28.0, 118.0);
    let color = if active { ALARM } else { ui.theme.frame };
    ui.canvas.rounded_rect(zone, 24.0, color);
    let center = vec2(zone.x + zone.w * 0.5, zone.y + zone.h * 0.5);
    let label = if active { "Let go to cancel" } else { "Drag here to cancel" };
    ui.canvas.text(label, center, 28.0, Align::Center, WHITE);
}

/// The big number at the top: score, or time in sprint mode.
fn headline(sim: &Sim) -> String {
    match sim.mode() {
        Mode::Sprint => format_time(sim.time()),
        Mode::Classic | Mode::Wide | Mode::Tilt => sim.score().to_string(),
    }
}

fn menu_button(ui: &Ui) -> bool {
    for line in 0..3 {
        let bar = Rect::new(MENU_BUTTON.x + 14.0, MENU_BUTTON.y + 16.0 + 10.0 * line as f32, 28.0, 5.0);
        ui.canvas.rounded_rect(bar, 2.5, fade(ui.theme.text, 0.8));
    }
    ui.tapped(MENU_BUTTON)
}

fn show_result(ui: &Ui, session: &Session) -> Option<Action> {
    let sim = &session.sim;
    let middle = sim.width() * 0.5;
    ui.dim(0.78);
    let heading = match (sim.mode(), sim.goal_reached()) {
        (Mode::Sprint, true) => "Sprint finished!",
        (Mode::Sprint, false) => "No 8192 this time",
        _ => "Game over",
    };
    ui.canvas.text(heading, vec2(middle, 140.0), 38.0, Align::Center, ui.theme.text);
    ui.canvas.text(&headline(sim), vec2(middle, 225.0), 84.0, Align::Center, ui.theme.blob(2));
    if session.new_record {
        ui.canvas.text("New best!", vec2(middle, 292.0), 26.0, Align::Center, ui.theme.blob(1));
    }
    let button = |y: f32, label: &str, color: u32| {
        ui.button(Rect::new(middle - 150.0, y, 300.0, 62.0), label, ui.theme.blob(color))
    };
    let again = button(350.0, "Play again", 2);
    let title = button(436.0, "Menu", 4);
    if again {
        Some(Action::Start(sim.mode()))
    } else {
        title.then_some(Action::ShowTitle)
    }
}
