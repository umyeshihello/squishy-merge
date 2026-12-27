//! The slingshot gesture: touch, drag in the direction to shoot, let go.

use crate::sim::{Blob, Sim, Vec2};

/// Letting go this close to where the drag started cancels the shot.
pub const CANCEL_RADIUS: f32 = 24.0;
/// So does letting go above the box, which is at 0.
const CANCEL_ABOVE: f32 = -14.0;
pub const FULL_DRAG: f32 = 210.0;

#[derive(Clone, Copy, Debug)]
pub struct Aim {
    pub blob: u32,
    start: Vec2,
    current: Vec2,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shot {
    pub direction: Vec2,
    /// From 0 to 1.
    pub power: f32,
}

impl Aim {
    /// Pick the waiting blob closest to the finger. The finger may be anywhere below the
    /// bar, so a thumb at the bottom of the screen works too.
    pub fn begin(sim: &Sim, finger: Vec2) -> Option<Aim> {
        let distance = |blob: &Blob| {
            blob.points.iter().map(|p| (p.x - finger.x).abs()).fold(f32::MAX, f32::min)
                + if blob.contains(finger) { -f32::MAX / 2.0 } else { 0.0 }
        };
        let blob = sim.launchable().min_by(|a, b| distance(a).total_cmp(&distance(b)))?;
        Some(Aim { blob: blob.id, start: finger, current: finger })
    }

    pub fn drag_to(&mut self, finger: Vec2) {
        self.current = finger;
    }

    /// Where the finger went down.
    pub fn start(&self) -> Vec2 {
        self.start
    }

    /// The shot that letting go now would fire, or `None` when it would cancel.
    pub fn shot(&self) -> Option<Shot> {
        let drag = self.current - self.start;
        let length = drag.length();
        if length < CANCEL_RADIUS || self.current.y < CANCEL_ABOVE {
            return None;
        }
        let power = (length - CANCEL_RADIUS) / (FULL_DRAG - CANCEL_RADIUS);
        Some(Shot { direction: drag.normalized(), power: power.min(1.0) })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::{vec2, Mode};

    fn aim(drag: Vec2) -> Aim {
        Aim { blob: 1, start: vec2(50.0, 50.0), current: vec2(50.0, 50.0) + drag }
    }

    #[test]
    fn returning_to_the_start_cancels() {
        let mut aim = aim(vec2(0.0, 120.0));
        assert!(aim.shot().is_some());
        aim.drag_to(aim.start() + vec2(5.0, 5.0));
        assert_eq!(aim.shot(), None);
    }

    #[test]
    fn leaving_through_the_top_cancels() {
        assert_eq!(aim(vec2(0.0, -80.0)).shot(), None);
    }

    #[test]
    fn power_grows_and_saturates() {
        let soft = aim(vec2(0.0, 60.0)).shot().unwrap();
        let hard = aim(vec2(0.0, 900.0)).shot().unwrap();
        assert_eq!(soft.direction, vec2(0.0, 1.0));
        assert!(soft.power > 0.0 && soft.power < 0.5);
        assert_eq!(hard.power, 1.0);
    }

    #[test]
    fn picks_the_nearest_waiting_blob() {
        let mut sim = Sim::new(Mode::Wide, 9);
        assert!(Aim::begin(&sim, vec2(0.0, 600.0)).is_none(), "nothing to aim yet");
        for _ in 0..300 {
            sim.tick();
        }
        let leftmost = sim.launchable().min_by(|a, b| a.center().x.total_cmp(&b.center().x)).unwrap();
        assert_eq!(Aim::begin(&sim, vec2(0.0, 600.0)).unwrap().blob, leftmost.id);
        for blob in sim.launchable() {
            assert_eq!(Aim::begin(&sim, blob.center()).unwrap().blob, blob.id);
        }
    }
}
