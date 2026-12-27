//! Everything that is remembered between runs: records, awards and settings.

use std::collections::HashMap;

use crate::awards::Award;
use crate::sim::{Mode, Sim};
use crate::storage::{self, File};
use crate::theme::{Theme, THEMES};

#[derive(Clone, Debug, PartialEq)]
pub struct Profile {
    pub sound: bool,
    pub vibration: bool,
    theme: usize,
    awards: [bool; Award::ALL.len()],
    /// Best score per mode. Sprint stores its best time in milliseconds. 0 means none.
    records: [u64; Mode::ALL.len()],
}

impl Default for Profile {
    fn default() -> Profile {
        Profile {
            sound: true,
            vibration: true,
            theme: 0,
            awards: [false; Award::ALL.len()],
            records: [0; Mode::ALL.len()],
        }
    }
}

impl Profile {
    pub fn load() -> Profile {
        storage::read(File::Profile).map(|text| Profile::parse(&text)).unwrap_or_default()
    }

    pub fn save(&self) {
        storage::write(File::Profile, self.to_text());
    }

    pub fn theme(&self) -> &'static Theme {
        &THEMES[self.theme]
    }

    pub fn theme_index(&self) -> usize {
        self.theme
    }

    pub fn is_unlocked(&self, theme: usize) -> bool {
        theme == 0 || self.awards.get(theme - 1).copied().unwrap_or(false)
    }

    /// Switch themes. Locked ones are ignored.
    pub fn select_theme(&mut self, theme: usize) {
        if self.is_unlocked(theme) {
            self.theme = theme;
        }
    }

    /// Returns true when the award is new.
    pub fn earn(&mut self, award: Award) -> bool {
        !std::mem::replace(&mut self.awards[award.index()], true)
    }

    pub fn record(&self, mode: Mode) -> Option<u64> {
        Some(self.records[mode.index()]).filter(|&record| record > 0)
    }

    /// Enter a finished run. Returns true when it set a new record.
    pub fn enter_result(&mut self, sim: &Sim) -> bool {
        let record = &mut self.records[sim.mode().index()];
        let (result, better) = if sim.mode() == Mode::Sprint {
            let time = (sim.time() * 1000.0) as u64;
            (time, sim.goal_reached() && (*record == 0 || time < *record))
        } else {
            (sim.score(), sim.score() > *record)
        };
        if better {
            *record = result;
        }
        better
    }

    fn to_text(&self) -> String {
        let awards = self.awards.map(|earned| if earned { "1" } else { "0" }).concat();
        let records = self.records.map(|record| record.to_string()).join(" ");
        format!(
            "sound={}\nvibration={}\ntheme={}\nawards={awards}\nrecords={records}\n",
            self.sound, self.vibration, self.theme
        )
    }

    /// Unknown or damaged entries fall back to their defaults.
    fn parse(text: &str) -> Profile {
        let entries: HashMap<&str, &str> = text.lines().filter_map(|line| line.split_once('=')).collect();
        let get = |key: &str| entries.get(key).copied().unwrap_or_default();
        let mut profile = Profile::default();
        profile.sound = get("sound").parse().unwrap_or(profile.sound);
        profile.vibration = get("vibration").parse().unwrap_or(profile.vibration);
        for (earned, flag) in profile.awards.iter_mut().zip(get("awards").chars()) {
            *earned = flag == '1';
        }
        for (record, value) in profile.records.iter_mut().zip(get("records").split(' ')) {
            *record = value.parse().unwrap_or(0);
        }
        profile.select_theme(get("theme").parse().unwrap_or(0));
        profile
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trip() {
        let mut profile = Profile { sound: false, records: [120, 0, 9_000, 64], ..Profile::default() };
        assert!(profile.earn(Award::BarMerge));
        assert!(!profile.earn(Award::BarMerge));
        profile.select_theme(Award::BarMerge.theme());
        assert_eq!(Profile::parse(&profile.to_text()), profile);
    }

    #[test]
    fn records_from_before_a_mode_was_added_survive() {
        let profile = Profile::parse("records=120 0 9000");
        assert_eq!(profile.record(Mode::Classic), Some(120));
        assert_eq!(profile.record(Mode::Sprint), Some(9_000));
        assert_eq!(profile.record(Mode::Tilt), None);
    }

    #[test]
    fn locked_themes_cannot_be_selected() {
        let mut profile = Profile::default();
        profile.select_theme(3);
        assert_eq!(profile.theme_index(), 0);
        profile.select_theme(usize::MAX);
        assert_eq!(profile.theme_index(), 0);
    }

    #[test]
    fn garbage_gives_defaults() {
        assert_eq!(Profile::parse("theme=99\nrecords=x\n???"), Profile::default());
    }
}
