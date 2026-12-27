//! The screens. Each one draws itself and reports what the player asked for.

pub mod pause;
pub mod play;
pub mod styles;
pub mod title;
mod ui;

pub use ui::{Ui, PAGE};

use crate::sim::Mode;

/// What the player asked for by tapping a button.
#[derive(Clone, Copy, Debug)]
pub enum Action {
    Start(Mode),
    ContinueSaved,
    Pause,
    Unpause,
    ShowTitle,
    ShowStyles,
    SelectTheme(usize),
    ToggleSound,
    ToggleVibration,
}

/// Seconds as `m:ss.t`.
fn format_time(seconds: f32) -> String {
    let tenths = (seconds * 10.0) as u64;
    format!("{}:{:02}.{}", tenths / 600, tenths / 10 % 60, tenths % 10)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn times_are_readable() {
        assert_eq!(format_time(0.0), "0:00.0");
        assert_eq!(format_time(75.25), "1:15.2");
        assert_eq!(format_time(3601.0), "60:01.0");
    }
}
