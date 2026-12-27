//! Achievements. Each one unlocks a colour theme.

use crate::sim::{Event, Mode, Sim};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Award {
    FirstMerge,
    Make256,
    BarMerge,
    AirMerge,
    Chain4,
    Make2048,
    NothingAtAll,
    Chain6,
    Make8192,
    SprintDone,
}

impl Award {
    pub const ALL: [Award; 10] = [
        Award::FirstMerge,
        Award::Make256,
        Award::BarMerge,
        Award::AirMerge,
        Award::Chain4,
        Award::Make2048,
        Award::NothingAtAll,
        Award::Chain6,
        Award::Make8192,
        Award::SprintDone,
    ];

    pub fn index(self) -> usize {
        self as usize
    }

    /// Index of the theme this award unlocks. Theme 0 needs no award.
    pub fn theme(self) -> usize {
        self.index() + 1
    }

    pub fn description(self) -> &'static str {
        match self {
            Award::FirstMerge => "Merge two blobs",
            Award::Make256 => "Make a 256",
            Award::BarMerge => "Merge a 16 on the bar",
            Award::AirMerge => "Merge a 16 in mid-air",
            Award::Chain4 => "Chain 4 merges",
            Award::Make2048 => "Make a 2048",
            Award::NothingAtAll => "Lose with a score of 0",
            Award::Chain6 => "Chain 6 merges",
            Award::Make8192 => "Make an 8192",
            Award::SprintDone => "Finish a sprint",
        }
    }

    /// Whether the event just earned this award.
    fn is_earned(self, event: &Event, sim: &Sim) -> bool {
        match (self, event) {
            (Award::FirstMerge, Event::Merge(_)) => true,
            (Award::Make256, Event::Merge(merge)) => merge.level >= 8,
            (Award::Make2048, Event::Merge(merge)) => merge.level >= 11,
            (Award::Make8192, Event::Merge(merge)) => merge.level >= 13,
            (Award::BarMerge, Event::Merge(merge)) => merge.on_bar && merge.level >= 4,
            (Award::AirMerge, Event::Merge(merge)) => merge.in_air && merge.level >= 4,
            (Award::Chain4, Event::Merge(merge)) => merge.chain >= 4,
            (Award::Chain6, Event::Merge(merge)) => merge.chain >= 6,
            (Award::NothingAtAll, Event::GameOver { .. }) => sim.mode() != Mode::Sprint && sim.score() == 0,
            (Award::SprintDone, Event::GameOver { won }) => *won,
            _ => false,
        }
    }
}

pub fn earned_by<'a>(event: &'a Event, sim: &'a Sim) -> impl Iterator<Item = Award> + 'a {
    Award::ALL.into_iter().filter(move |award| award.is_earned(event, sim))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme::THEMES;

    #[test]
    fn every_award_unlocks_its_own_theme() {
        assert_eq!(THEMES.len(), Award::ALL.len() + 1);
        for (i, award) in Award::ALL.into_iter().enumerate() {
            assert_eq!(award.index(), i);
        }
    }
}
