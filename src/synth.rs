//! Sound effects computed at start-up, so no audio files are needed.

use std::f32::consts::TAU;

const SAMPLE_RATE: u32 = 44_100;

/// Soft bubble pop, higher levels sounding deeper.
pub fn pop(level: u32) -> Vec<u8> {
    // Walk down a major pentatonic scale from C6.
    const SCALE: [i32; 5] = [0, -3, -5, -8, -10];
    let step = level as usize;
    let semitones = SCALE[step % SCALE.len()] - 12 * (step / SCALE.len()) as i32;
    let pitch = 1046.5 * 2f32.powf(semitones as f32 / 12.0);
    let length = 0.16 + 0.02 * level as f32;
    let mut phase = 0.0;
    render(length, move |t| {
        // The pitch bends upwards at the start, like a bubble surfacing.
        phase += pitch * (1.0 - 0.45 * (-t * 45.0).exp()) / SAMPLE_RATE as f32;
        let tone = (phase * TAU).sin() + 0.25 * (phase * 2.0 * TAU).sin();
        0.55 * tone * attack(t, 0.004) * (-t * 5.0 / length).exp()
    })
}

pub fn launch() -> Vec<u8> {
    let mut noise = Noise::default();
    render(0.18, move |t| 0.9 * noise.next(0.05 + 0.5 * t) * attack(t, 0.02) * (-t * 18.0).exp())
}

pub fn thud() -> Vec<u8> {
    let mut noise = Noise::default();
    render(0.14, move |t| {
        let body = (TAU * (95.0 - 180.0 * t) * t).sin();
        (0.7 * body + 0.4 * noise.next(0.08)) * attack(t, 0.003) * (-t * 28.0).exp()
    })
}

pub fn game_over() -> Vec<u8> {
    let mut phase = 0.0;
    render(0.9, move |t| {
        phase += 330.0 * 2f32.powf(-1.8 * t) / SAMPLE_RATE as f32;
        let wobble = 1.0 + 0.3 * (TAU * 9.0 * t).sin();
        0.5 * (phase * TAU).sin() * wobble * attack(t, 0.01) * (-t * 3.0).exp()
    })
}

pub fn fanfare() -> Vec<u8> {
    const NOTES: [f32; 4] = [523.25, 659.25, 783.99, 1046.5];
    const NOTE_LENGTH: f32 = 0.09;
    render(0.8, |t| {
        let note = ((t / NOTE_LENGTH) as usize).min(NOTES.len() - 1);
        let since = t - note as f32 * NOTE_LENGTH;
        0.4 * (TAU * NOTES[note] * t).sin() * attack(since, 0.005) * (-since * 6.0).exp()
    })
}

fn attack(t: f32, length: f32) -> f32 {
    (t / length).min(1.0)
}

/// White noise through a one-pole low-pass filter.
struct Noise {
    seed: u32,
    value: f32,
}

impl Default for Noise {
    fn default() -> Noise {
        Noise { seed: 0x1234_5678, value: 0.0 }
    }
}

impl Noise {
    fn next(&mut self, brightness: f32) -> f32 {
        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 17;
        self.seed ^= self.seed << 5;
        let white = self.seed as f32 / u32::MAX as f32 * 2.0 - 1.0;
        self.value += (white - self.value) * brightness;
        self.value
    }
}

/// Sample `wave` (a function of time) into a 16-bit mono WAV file.
fn render(seconds: f32, mut wave: impl FnMut(f32) -> f32) -> Vec<u8> {
    let count = (seconds * SAMPLE_RATE as f32) as u32;
    let data_size = count * 2;
    let mut wav = Vec::with_capacity(44 + data_size as usize);
    wav.extend(b"RIFF");
    wav.extend((36 + data_size).to_le_bytes());
    wav.extend(b"WAVEfmt ");
    wav.extend(16u32.to_le_bytes());
    wav.extend(1u16.to_le_bytes()); // PCM
    wav.extend(1u16.to_le_bytes()); // mono
    wav.extend(SAMPLE_RATE.to_le_bytes());
    wav.extend((SAMPLE_RATE * 2).to_le_bytes());
    wav.extend(2u16.to_le_bytes());
    wav.extend(16u16.to_le_bytes());
    wav.extend(b"data");
    wav.extend(data_size.to_le_bytes());
    for i in 0..count {
        // Fade the last few milliseconds so the sound never ends in a click.
        let fade = ((count - i) as f32 / 200.0).min(1.0);
        let sample = wave(i as f32 / SAMPLE_RATE as f32) * fade;
        wav.extend(((sample.clamp(-1.0, 1.0) * f32::from(i16::MAX)) as i16).to_le_bytes());
    }
    wav
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sounds_are_valid_and_audible() {
        let sounds = [pop(1), pop(14), launch(), thud(), game_over(), fanfare()];
        for wav in sounds {
            assert_eq!(&wav[..4], b"RIFF");
            assert_eq!(wav.len(), 8 + u32::from_le_bytes(wav[4..8].try_into().unwrap()) as usize);
            let peak = wav[44..].chunks(2).map(|s| i16::from_le_bytes([s[0], s[1]]).unsigned_abs()).max().unwrap();
            assert!(peak > 2_000, "peak is only {peak}");
        }
    }
}
