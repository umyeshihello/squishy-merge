//! Game modes.

use super::config::BOX_HEIGHT;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    /// Narrow box, play for score.
    Classic,
    /// Wider box, longer games.
    Wide,
    /// Reach 8192 as fast as possible, then slam both bumpers.
    Sprint,
    /// Tipping the phone shifts gravity.
    Tilt,
}

impl Mode {
    pub const ALL: [Mode; 4] = [Mode::Classic, Mode::Wide, Mode::Sprint, Mode::Tilt];

    pub fn index(self) -> usize {
        self as usize
    }

    pub fn from_index(index: usize) -> Option<Mode> {
        Mode::ALL.get(index).copied()
    }

    pub fn name(self) -> &'static str {
        match self {
            Mode::Classic => "Classic",
            Mode::Wide => "Wide",
            Mode::Sprint => "Sprint",
            Mode::Tilt => "Tilt",
        }
    }

    pub fn description(self) -> &'static str {
        match self {
            Mode::Classic => "Merge for the highest score",
            Mode::Wide => "A bigger box for longer runs",
            Mode::Sprint => "Make 8192, then hit both bumpers",
            Mode::Tilt => "Tip your phone to shift gravity",
        }
    }

    pub fn box_width(self) -> f32 {
        match self {
            Mode::Classic | Mode::Sprint | Mode::Tilt => 400.0,
            Mode::Wide => 500.0,
        }
    }

    pub fn box_height(self) -> f32 {
        BOX_HEIGHT
    }
}
