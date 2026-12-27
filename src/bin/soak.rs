//! Headless soak test: a simple bot plays whole games while invariants are checked.
//!
//! Usage: `soak [games] [classic|wide|sprint|tilt] [minutes]`

use std::time::Instant;

use squishy_merge::bot::Bot;
use squishy_merge::sim::{BlobState, Mode, Sim};

const TICKS_PER_SHOT: u32 = 50;
const OVERLAP_CHECK_INTERVAL: u32 = 30;

#[derive(Default)]
struct Report {
    ticks: u32,
    shots: u32,
    total_ms: f64,
    worst_ms: f64,
    most_blobs: usize,
    repairs: u32,
    worst_overlap: f32,
}

fn main() {
    let mut args = std::env::args().skip(1);
    let games: u64 = args.next().and_then(|arg| arg.parse().ok()).unwrap_or(5);
    let mode = match args.next().as_deref() {
        Some("wide") => Mode::Wide,
        Some("sprint") => Mode::Sprint,
        Some("tilt") => Mode::Tilt,
        _ => Mode::Classic,
    };
    let minutes: u32 = args.next().and_then(|arg| arg.parse().ok()).unwrap_or(5);

    for game in 1..=games {
        let mut sim = Sim::new(mode, game.wrapping_mul(0x9E37_79B9_7F4A_7C15));
        let report = play(&mut sim, minutes * 60 * 60, game as u32);
        println!(
            "game {game}: over={} score={} best={} shots={} time={:.0}s blobs<={} avg={:.2}ms worst={:.1}ms repairs={} overlap<={:.1}%",
            sim.is_over(),
            sim.score(),
            1u64 << sim.highest_level(),
            report.shots,
            sim.time(),
            report.most_blobs,
            report.total_ms / f64::from(report.ticks),
            report.worst_ms,
            report.repairs,
            report.worst_overlap * 100.0,
        );
    }
}

fn play(sim: &mut Sim, max_ticks: u32, seed: u32) -> Report {
    let mut report = Report::default();
    let mut bot = Bot::new(seed);
    while !sim.is_over() && report.ticks < max_ticks {
        if report.ticks % TICKS_PER_SHOT == 0 {
            if let Some(shot) = bot.choose(sim) {
                report.shots += u32::from(sim.launch(shot.blob, shot.direction, shot.power));
            }
        }
        // Rock the phone back and forth. Only tilt mode notices.
        sim.set_lean((sim.time() * 0.9).sin() * 0.8);
        let start = Instant::now();
        sim.tick();
        let ms = start.elapsed().as_secs_f64() * 1000.0;
        sim.take_events();

        report.ticks += 1;
        report.total_ms += ms;
        report.worst_ms = report.worst_ms.max(ms);
        report.most_blobs = report.most_blobs.max(sim.blobs().len());
        report.repairs += sim.repairs();
        check_positions(sim);
        if report.ticks % OVERLAP_CHECK_INTERVAL == 0 {
            report.worst_overlap = report.worst_overlap.max(overlap(sim));
        }
    }
    report
}

fn check_positions(sim: &Sim) {
    for blob in sim.blobs() {
        for p in &blob.points {
            assert!(p.is_finite(), "blob {} has a broken outline", blob.id);
            if blob.state == BlobState::Free {
                let in_box = (0.0..=sim.width()).contains(&p.x) && (0.0..=sim.height()).contains(&p.y);
                assert!(in_box, "blob {} left the box at {p:?}", blob.id);
            }
        }
    }
}

/// Fraction of outline points that are inside another blob.
fn overlap(sim: &Sim) -> f32 {
    let (mut total, mut inside) = (0, 0);
    for blob in sim.blobs() {
        for &p in &blob.points {
            total += 1;
            inside += u32::from(sim.blobs().iter().any(|other| other.id != blob.id && other.contains(p)));
        }
    }
    inside as f32 / total.max(1) as f32
}
