//! Plain-text save format: a header line, the merge counters, one line per blob and an
//! end marker. Files that were cut short have no marker and are rejected.

use std::fmt::Write;
use std::str::{FromStr, SplitWhitespace};

use super::blob::{Blob, BlobState, Side};
use super::config::{MAX_LEVEL, MAX_SPAWN_LEVEL, MIN_POINTS};
use super::mode::Mode;
use super::rng::Rng;
use super::vec2::{vec2, Vec2};
use super::Sim;

const HEADER: &str = "squishy-merge-1";
const END: &str = "end";
const MAX_POINTS: usize = 10_000;

impl Sim {
    pub fn save(&self) -> String {
        let mut out = String::new();
        self.write_to(&mut out).expect("writing to a String cannot fail");
        out
    }

    fn write_to(&self, out: &mut String) -> std::fmt::Result {
        let [left, right] = self.spawner.next;
        let (mode, rng) = (self.mode.index(), self.rng.state());
        writeln!(out, "{HEADER} {mode} {} {} {rng} {left} {right}", self.time, self.next_id)?;
        for count in self.merges_into {
            write!(out, "{count} ")?;
        }
        writeln!(out)?;
        for blob in &self.blobs {
            let state = state_code(blob.state);
            let (counted, grounded) = (blob.counted as u8, blob.grounded as u8);
            write!(out, "{} {} {state} {counted} {grounded} {}", blob.id, blob.level, blob.points.len())?;
            for (p, v) in blob.points.iter().zip(&blob.velocities) {
                write!(out, " {:.2} {:.2} {:.1} {:.1}", p.x, p.y, v.x, v.y)?;
            }
            writeln!(out)?;
        }
        writeln!(out, "{END}")
    }

    /// Restore a saved run, or `None` when the text is not a complete, valid save.
    pub fn load(text: &str) -> Option<Sim> {
        let mut lines = text.lines();
        let mut header = lines.next()?.split_whitespace();
        if header.next()? != HEADER {
            return None;
        }
        let mode = Mode::from_index(field(&mut header)?)?;
        let time = finite(&mut header)?;
        let next_id = field(&mut header)?;
        let mut sim = Sim::new(mode, 0);
        sim.time = time;
        sim.next_id = next_id;
        sim.rng = Rng::new(field(&mut header)?);
        for next in &mut sim.spawner.next {
            *next = field::<u32>(&mut header)?.min(MAX_SPAWN_LEVEL);
        }

        let mut counts = lines.next()?.split_whitespace();
        for count in &mut sim.merges_into {
            *count = field(&mut counts)?;
        }

        loop {
            match lines.next()? {
                END => return Some(sim),
                line => sim.blobs.push(parse_blob(line)?),
            }
        }
    }
}

fn parse_blob(line: &str) -> Option<Blob> {
    let mut fields = line.split_whitespace();
    let id = field(&mut fields)?;
    let level = field(&mut fields)?;
    let state = state_from_code(field(&mut fields)?)?;
    let counted = field::<u8>(&mut fields)? != 0;
    let grounded = field::<u8>(&mut fields)? != 0;
    let count = field(&mut fields)?;
    if level > MAX_LEVEL || !(MIN_POINTS..=MAX_POINTS).contains(&count) {
        return None;
    }
    let mut points = Vec::with_capacity(count);
    let mut velocities = Vec::with_capacity(count);
    for _ in 0..count {
        points.push(point(&mut fields)?);
        velocities.push(point(&mut fields)?);
    }
    let mut blob = Blob::new(id, level, state, points, velocities);
    blob.counted = counted;
    blob.grounded = grounded;
    Some(blob)
}

fn field<T: FromStr>(fields: &mut SplitWhitespace) -> Option<T> {
    fields.next()?.parse().ok()
}

fn finite(fields: &mut SplitWhitespace) -> Option<f32> {
    field(fields).filter(|x: &f32| x.is_finite())
}

fn point(fields: &mut SplitWhitespace) -> Option<Vec2> {
    Some(vec2(finite(fields)?, finite(fields)?))
}

fn state_code(state: BlobState) -> u8 {
    match state {
        BlobState::Free => 0,
        BlobState::Bar => 1,
        BlobState::Entering(Side::Left) => 2,
        BlobState::Entering(Side::Right) => 3,
    }
}

fn state_from_code(code: u8) -> Option<BlobState> {
    match code {
        0 => Some(BlobState::Free),
        1 => Some(BlobState::Bar),
        2 => Some(BlobState::Entering(Side::Left)),
        3 => Some(BlobState::Entering(Side::Right)),
        _ => None,
    }
}
