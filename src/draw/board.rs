//! The box with everything in it.

use macroquad::color::Color;
use macroquad::math::Rect;

use super::blob::draw_blobs;
use super::canvas::Canvas;
use crate::aim::{Aim, Shot, CANCEL_RADIUS};
use crate::effects::Effects;
use crate::sim::config::{BUMPER_RADIUS, CORNER};
use crate::sim::{vec2, Bumper, Side, Sim, Vec2};
use crate::theme::{fade, mix, Theme};

const FRAME: f32 = 14.0;
const FRAME_RADIUS: f32 = 26.0;
pub const ALARM: Color = Color::new(1.0, 0.33, 0.29, 1.0);

/// Draw the simulation `alpha` of the way between its last two ticks.
pub fn draw_board(canvas: &Canvas, sim: &Sim, alpha: f32, theme: &Theme, aim: Option<&Aim>, effects: Option<&Effects>) {
    draw_box(canvas, sim, theme);
    for bumper in sim.bumpers() {
        draw_bumper(canvas, bumper, alpha, theme);
    }
    draw_blobs(canvas, sim.blobs(), alpha, theme, aim.map(|aim| aim.blob));
    for droplet in effects.iter().flat_map(|effects| &effects.droplets) {
        canvas.circle(droplet.position_at(alpha), droplet.radius, droplet.color);
    }
    cover_outside(canvas, sim, theme);
    draw_clearance(canvas, sim, theme);
    if let Some(aim) = aim {
        draw_aim(canvas, sim, aim, alpha, theme);
    }
}

/// The arrow of the shot, and the ring to go back to for cancelling it.
fn draw_aim(canvas: &Canvas, sim: &Sim, aim: &Aim, alpha: f32, theme: &Theme) {
    let shot = aim.shot();
    draw_cancel_ring(canvas, aim.start(), shot.is_none(), theme);
    if let (Some(shot), Some(blob)) = (shot, sim.blob(aim.blob)) {
        draw_arrow(canvas, blob.center_at(alpha), shot, theme);
    }
}

fn draw_cancel_ring(canvas: &Canvas, center: Vec2, active: bool, theme: &Theme) {
    const THICKNESS: f32 = 3.0;
    const ARM: f32 = 7.0;
    let color = if active { ALARM } else { fade(theme.text, 0.5) };
    canvas.ring(center, CANCEL_RADIUS, THICKNESS, color);
    canvas.line(center - vec2(ARM, ARM), center + vec2(ARM, ARM), THICKNESS, color);
    canvas.line(center - vec2(ARM, -ARM), center + vec2(ARM, -ARM), THICKNESS, color);
}

fn draw_box(canvas: &Canvas, sim: &Sim, theme: &Theme) {
    let (width, height) = (sim.width(), sim.height());
    let frame = Rect::new(-FRAME, -FRAME, width + 2.0 * FRAME, height + 2.0 * FRAME);
    canvas.rounded_rect(frame, FRAME_RADIUS, theme.frame);
    let well = [
        vec2(0.0, 0.0),
        vec2(width, 0.0),
        vec2(width, height - CORNER),
        vec2(width - CORNER, height),
        vec2(CORNER, height),
        vec2(0.0, height - CORNER),
    ];
    canvas.polygon(&well, theme.well);
}

/// Bumpers turn red the further they are pushed in.
fn draw_bumper(canvas: &Canvas, bumper: &Bumper, alpha: f32, theme: &Theme) {
    let center = bumper.center_at(alpha);
    let color = mix(theme.frame, ALARM, bumper.press());
    canvas.circle(center, BUMPER_RADIUS, color);
    canvas.circle(center, BUMPER_RADIUS - 8.0, mix(color, theme.well, 0.35));
}

/// Hide the parts of bumpers and entering blobs that are still inside or behind the walls.
fn cover_outside(canvas: &Canvas, sim: &Sim, theme: &Theme) {
    let visible = canvas.visible();
    // Allow for screen shake moving the canvas.
    let reach = visible.w;
    let wall_height = sim.height() - CORNER;
    canvas.rect(Rect::new(-FRAME - reach, 0.0, reach, wall_height), theme.background);
    canvas.rect(Rect::new(sim.width() + FRAME, 0.0, reach, wall_height), theme.background);
    canvas.rect(Rect::new(-FRAME, FRAME_RADIUS, FRAME, wall_height - FRAME_RADIUS), theme.frame);
    canvas.rect(Rect::new(sim.width(), FRAME_RADIUS, FRAME, wall_height - FRAME_RADIUS), theme.frame);
}

/// Lines in the top edge show how much room each side has for new blobs.
fn draw_clearance(canvas: &Canvas, sim: &Sim, theme: &Theme) {
    let color = fade(theme.text, 0.35);
    let y = -FRAME * 0.5;
    for side in Side::BOTH {
        let length = sim.clearance(side).min(sim.width() * 0.5 - 6.0);
        let x = if side == Side::Left { 0.0 } else { sim.width() - length };
        if length > 4.0 {
            canvas.rounded_rect(Rect::new(x, y - 1.5, length, 3.0), 1.5, color);
        }
    }
}

fn draw_arrow(canvas: &Canvas, from: Vec2, shot: Shot, theme: &Theme) {
    const HEAD: f32 = 17.0;
    let tip = from + shot.direction * (52.0 + 170.0 * shot.power);
    let neck = tip - shot.direction * HEAD;
    let side = shot.direction.outward() * (HEAD * 0.62);
    canvas.circle(from, 5.0, theme.text);
    canvas.line(from, neck + shot.direction, 5.0, theme.text);
    canvas.polygon(&[tip, neck - side, neck + side], theme.text);
}
