//! One pointer, driven by the first finger on the screen or by the mouse.

use macroquad::input::{
    is_mouse_button_down, is_mouse_button_pressed, is_mouse_button_released, mouse_position, touches, MouseButton,
    Touch, TouchPhase,
};
use macroquad::math::{vec2, Vec2};

#[derive(Clone, Debug, Default)]
pub struct Pointer {
    /// Position in screen pixels.
    pub position: Vec2,
    /// Where the current or last gesture started.
    pub origin: Vec2,
    pub down: bool,
    pub pressed: bool,
    pub released: bool,
    /// The system took the gesture away, so it must not count as a release.
    pub cancelled: bool,
    finger: Option<u64>,
    /// All fingers that were on the screen in the last frame.
    fingers_down: Vec<u64>,
}

impl Pointer {
    /// Call once per frame.
    pub fn update(&mut self) {
        self.read_input();
        if self.pressed {
            self.origin = self.position;
            self.down = true;
        }
        if self.released || self.cancelled {
            self.down = false;
        }
    }

    fn read_input(&mut self) {
        self.pressed = false;
        self.released = false;
        self.cancelled = false;
        let touches = touches();
        if touches.is_empty() && self.finger.is_none() {
            self.fingers_down.clear();
            self.follow_mouse();
            return;
        }

        if self.finger.is_none() {
            // Only the latest phase of each touch is visible, so its start can be hidden
            // by a move in the same frame. Any finger that was not down before is new.
            if let Some(touch) = touches.iter().find(|touch| !self.fingers_down.contains(&touch.id)) {
                self.finger = Some(touch.id);
                self.pressed = true;
            }
        }
        self.fingers_down = touches.iter().filter(|touch| !is_lifted(touch)).map(|touch| touch.id).collect();

        let Some(finger) = self.finger else { return };
        match touches.iter().find(|touch| touch.id == finger) {
            Some(touch) => {
                self.position = touch.position;
                self.released = touch.phase == TouchPhase::Ended;
                self.cancelled = touch.phase == TouchPhase::Cancelled;
            }
            None => self.cancelled = true,
        }
        if self.released || self.cancelled {
            self.finger = None;
        }
    }

    fn follow_mouse(&mut self) {
        self.pressed = is_mouse_button_pressed(MouseButton::Left);
        self.released = is_mouse_button_released(MouseButton::Left);
        if self.pressed || self.released || is_mouse_button_down(MouseButton::Left) {
            self.position = vec2(mouse_position().0, mouse_position().1);
        }
    }
}

fn is_lifted(touch: &Touch) -> bool {
    matches!(touch.phase, TouchPhase::Ended | TouchPhase::Cancelled)
}
