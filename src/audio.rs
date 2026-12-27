//! Plays sound effects and vibrations for game events.

use macroquad::audio::{load_sound_from_bytes, play_sound, PlaySoundParams, Sound};
use macroquad::logging::warn;
use macroquad::time::get_time;

use crate::platform;
use crate::profile::Profile;
use crate::sim::{Event, Merge};
use crate::synth;

const POP_LEVELS: u32 = 15;
/// Piles rumble a lot, so impacts are rate limited.
const THUD_INTERVAL: f64 = 0.09;

pub struct Audio {
    pops: Vec<Option<Sound>>,
    launch: Option<Sound>,
    thud: Option<Sound>,
    game_over: Option<Sound>,
    fanfare: Option<Sound>,
    last_thud: f64,
}

impl Audio {
    pub async fn load() -> Audio {
        let mut pops = Vec::new();
        for level in 0..POP_LEVELS {
            pops.push(load(synth::pop(level)).await);
        }
        Audio {
            pops,
            launch: load(synth::launch()).await,
            thud: load(synth::thud()).await,
            game_over: load(synth::game_over()).await,
            fanfare: load(synth::fanfare()).await,
            last_thud: 0.0,
        }
    }

    pub fn play(&mut self, event: &Event, profile: &Profile) {
        match event {
            Event::Launch { power } => {
                play(&self.launch, 0.25 + 0.5 * power, profile);
                buzz(8, profile);
            }
            Event::Impact { speed } => {
                if get_time() - self.last_thud > THUD_INTERVAL {
                    self.last_thud = get_time();
                    play(&self.thud, (speed / 1200.0).clamp(0.08, 0.6), profile);
                }
            }
            Event::Merge(Merge { level, .. }) => {
                let pop = &self.pops[(*level).min(POP_LEVELS - 1) as usize];
                play(pop, 0.7, profile);
                buzz(10 + 3 * *level as i32, profile);
            }
            Event::GameOver { won: true } => self.play_fanfare(profile),
            Event::GameOver { won: false } => {
                play(&self.game_over, 0.7, profile);
                buzz(180, profile);
            }
        }
    }

    pub fn play_fanfare(&self, profile: &Profile) {
        play(&self.fanfare, 0.6, profile);
    }

    pub fn click(&self, profile: &Profile) {
        play(&self.pops[2], 0.35, profile);
    }
}

/// The game stays playable without sound, so a failure is only logged.
async fn load(wav: Vec<u8>) -> Option<Sound> {
    match load_sound_from_bytes(&wav).await {
        Ok(sound) => Some(sound),
        Err(error) => {
            warn!("could not load a sound: {:?}", error);
            None
        }
    }
}

fn play(sound: &Option<Sound>, volume: f32, profile: &Profile) {
    if let (Some(sound), true) = (sound, profile.sound) {
        play_sound(sound, PlaySoundParams { looped: false, volume });
    }
}

fn buzz(milliseconds: i32, profile: &Profile) {
    if profile.vibration {
        platform::vibrate(milliseconds);
    }
}
