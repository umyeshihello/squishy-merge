//! Evens out frame times.

/// Longer frames count as a hiccup. The game slows down instead of jumping ahead.
const MAX_FRAME_TIME: f32 = 0.05;
/// How quickly the average follows a change of the frame rate.
const ADAPTATION: f32 = 0.05;
/// Share of the drift from real time that is made up per frame.
const CATCH_UP: f32 = 0.1;

/// Screens refresh at a steady rate, but the measured time between frames jitters by a few
/// milliseconds. Moving things by the measured time makes them tremble, so this hands out
/// steady steps that still add up to real time.
pub struct FrameClock {
    average: f32,
    /// Real time that has not been handed out yet.
    drift: f32,
}

impl FrameClock {
    pub fn new() -> FrameClock {
        FrameClock { average: 1.0 / 60.0, drift: 0.0 }
    }

    /// Turn the measured length of a frame into the time to advance the game by.
    pub fn step(&mut self, measured: f32) -> f32 {
        if measured > MAX_FRAME_TIME {
            self.drift = 0.0;
            return MAX_FRAME_TIME;
        }
        self.average += (measured - self.average) * ADAPTATION;
        self.drift += measured - self.average;
        let correction = self.drift * CATCH_UP;
        self.drift -= correction;
        (self.average + correction).max(0.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn jitter_is_reduced_but_no_time_is_lost() {
        let mut clock = FrameClock::new();
        let (mut real, mut game) = (0.0, 0.0);
        for frame in 0..600 {
            let measured = if frame % 2 == 0 { 0.012 } else { 0.0213 };
            let step = clock.step(measured);
            real += measured;
            game += step;
            assert!((step - 1.0 / 60.0).abs() < 0.0015, "uneven step of {step}");
        }
        assert!((real - game).abs() < 0.02, "drifted by {}", real - game);
    }

    #[test]
    fn adapts_to_fast_screens() {
        let mut clock = FrameClock::new();
        let steps: Vec<f32> = (0..300).map(|_| clock.step(1.0 / 120.0)).collect();
        assert!((steps[299] - 1.0 / 120.0).abs() < 0.0001);
    }

    #[test]
    fn hiccups_are_capped() {
        assert_eq!(FrameClock::new().step(3.0), MAX_FRAME_TIME);
    }
}
