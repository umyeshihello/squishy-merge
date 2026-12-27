use super::*;

/// A box without new blobs coming in.
fn quiet_sim() -> Sim {
    let mut sim = Sim::new(Mode::Classic, 7);
    sim.spawner.cooldown = [f32::MAX; 2];
    sim.spawner.empty_for = f32::MIN;
    sim
}

fn add_blob(sim: &mut Sim, level: u32, x: f32, y: f32) -> u32 {
    let id = sim.take_id();
    let area = blob::level_area(level);
    sim.blobs.push(Blob::circle(id, level, BlobState::Free, vec2(x, y), area));
    id
}

fn run(sim: &mut Sim, seconds: f32) {
    for _ in 0..(seconds / TICK) as usize {
        sim.tick();
    }
}

#[test]
fn twins_merge_into_the_next_number() {
    let mut sim = quiet_sim();
    add_blob(&mut sim, 0, 180.0, 600.0);
    add_blob(&mut sim, 0, 220.0, 600.0);
    assert_eq!(sim.score(), 0, "blobs that never merged must not score");
    run(&mut sim, 1.5);
    assert_eq!(sim.blobs().len(), 1);
    assert_eq!(sim.blobs()[0].value(), 2);
    assert_eq!(sim.score(), 2);
    let area = geometry::area(&sim.blobs()[0].points);
    assert!((area / blob::level_area(1) - 1.0).abs() < 0.08, "settled at area {area}");
}

#[test]
fn different_numbers_do_not_merge() {
    let mut sim = quiet_sim();
    add_blob(&mut sim, 0, 180.0, 600.0);
    add_blob(&mut sim, 1, 220.0, 600.0);
    run(&mut sim, 2.0);
    assert_eq!(sim.blobs().len(), 2);
    assert_eq!(sim.score(), 0);
}

#[test]
fn merging_a_counted_blob_with_a_fresh_one_counts_both() {
    let mut sim = quiet_sim();
    add_blob(&mut sim, 1, 180.0, 600.0);
    add_blob(&mut sim, 1, 220.0, 600.0);
    sim.blobs[0].counted = true;
    assert_eq!(sim.score(), 2);
    run(&mut sim, 1.0);
    assert_eq!(sim.score(), 4);
}

#[test]
fn falling_merge_counts_as_in_air() {
    let mut sim = quiet_sim();
    add_blob(&mut sim, 0, 180.0, 200.0);
    add_blob(&mut sim, 0, 220.0, 200.0);
    run(&mut sim, 0.3);
    let merges: Vec<Merge> = sim
        .take_events()
        .into_iter()
        .filter_map(|event| match event {
            Event::Merge(merge) => Some(merge),
            _ => None,
        })
        .collect();
    assert_eq!(merges.len(), 1);
    assert!(merges[0].in_air);
}

#[test]
fn spawn_levels_unlock_in_order() {
    let mut sim = quiet_sim();
    assert_eq!(sim.spawn_level_limit(), 0);
    sim.merges_into[1] = 1;
    assert_eq!(sim.spawn_level_limit(), 1);
    sim.merges_into[2] = 2;
    assert_eq!(sim.spawn_level_limit(), 1);
    sim.merges_into[2] = 3;
    assert_eq!(sim.spawn_level_limit(), 2);
    sim.merges_into.fill(99);
    assert_eq!(sim.spawn_level_limit(), MAX_SPAWN_LEVEL);
}

#[test]
fn launching_takes_a_blob_off_the_bar_once() {
    let mut sim = Sim::new(Mode::Classic, 42);
    run(&mut sim, 4.0);
    let id = sim.launchable().next().expect("the bar has filled").id;
    assert!(sim.launch(id, vec2(0.0, 1.0), 0.3));
    assert!(!sim.launch(id, vec2(0.0, 1.0), 0.3));
    run(&mut sim, 2.0);
    if let Some(blob) = sim.blob(id) {
        assert!(blob.center().y > 500.0, "stopped at {:?}", blob.center());
    }
}

#[test]
fn the_bar_never_exceeds_its_capacity() {
    let mut sim = Sim::new(Mode::Wide, 3);
    sim.merges_into.fill(99);
    for _ in 0..600 {
        sim.tick();
        assert!(sim.blobs().iter().filter(|b| b.is_on_bar()).count() <= BAR_CAPACITY);
    }
}

#[test]
fn one_bumper_does_not_end_the_run() {
    let mut sim = quiet_sim();
    for _ in 0..60 {
        sim.bumpers[0].push_in();
        sim.tick();
    }
    assert!(!sim.is_over());
}

#[test]
fn an_overfull_box_ends_the_run() {
    let mut sim = quiet_sim();
    // Nine different numbers, so nothing can merge and make room.
    for (i, level) in (5..14).rev().enumerate() {
        let x = if i % 2 == 0 { 120.0 } else { 280.0 };
        add_blob(&mut sim, level, x, 600.0 - 60.0 * i as f32);
    }
    run(&mut sim, 12.0);
    assert!(sim.is_over());
}

#[test]
fn saves_round_trip() {
    for mode in Mode::ALL {
        let mut sim = Sim::new(mode, 6);
        run(&mut sim, 3.0);
        let text = sim.save();
        let loaded = Sim::load(&text).expect("a fresh save loads");
        assert_eq!(loaded.mode(), mode);
        assert_eq!(loaded.save(), text);
    }
}

#[test]
fn damaged_saves_are_rejected() {
    let mut sim = Sim::new(Mode::Classic, 6);
    run(&mut sim, 3.0);
    let text = sim.save();
    for cut in [0, 10, text.len() / 2, text.len() - 4] {
        assert!(Sim::load(&text[..cut]).is_none(), "accepted a save cut at {cut}");
    }
    assert!(Sim::load(&text.replacen("squishy", "other", 1)).is_none());
}

#[test]
fn broken_blobs_are_rebuilt() {
    let mut sim = quiet_sim();
    let id = add_blob(&mut sim, 3, 200.0, 600.0);
    sim.blobs[0].points.fill(vec2(f32::NAN, f32::NAN));
    sim.tick();
    assert_eq!(sim.repairs(), 1);
    run(&mut sim, 1.0);
    assert!(sim.blob(id).expect("still there").center().is_finite());
}

/// Where a lone blob ends up after leaning the phone for a while.
fn rest_position(mode: Mode, lean: f32) -> f32 {
    let mut sim = quiet_sim();
    sim.mode = mode;
    let id = add_blob(&mut sim, 2, 200.0, 600.0);
    sim.set_lean(lean);
    run(&mut sim, 4.0);
    sim.blob(id).expect("nothing to merge with").center().x
}

#[test]
fn leaning_the_phone_moves_blobs_in_tilt_mode() {
    assert!(rest_position(Mode::Tilt, 0.5) > 330.0);
    assert!(rest_position(Mode::Tilt, -0.5) < 70.0);
    assert!((rest_position(Mode::Tilt, 0.0) - 200.0).abs() < 5.0);
}

#[test]
fn other_modes_ignore_the_lean() {
    for mode in [Mode::Classic, Mode::Wide, Mode::Sprint] {
        assert!((rest_position(mode, 0.5) - 200.0).abs() < 5.0, "{mode:?} leaned");
    }
}

#[test]
fn gravity_keeps_its_strength_and_never_points_up() {
    let mut sim = Sim::new(Mode::Tilt, 1);
    for lean in [-1.5, -0.3, 0.0, 0.7, 1.5] {
        sim.set_lean(lean);
        run(&mut sim, 1.0);
        assert!((sim.gravity().length() - GRAVITY).abs() < 0.1);
        assert!(sim.gravity().y > 0.0);
        assert!(sim.tilt().abs() <= 1.0);
    }
}

/// Seconds until two resting blobs with the given gap merge, if they do.
fn time_to_merge(level: u32, gap: f32) -> Option<f32> {
    let mut sim = quiet_sim();
    let radius = (blob::level_area(level) / std::f32::consts::PI).sqrt();
    let y = BOX_HEIGHT - radius - 1.0;
    add_blob(&mut sim, level, 200.0 - radius - gap * 0.5, y);
    add_blob(&mut sim, level, 200.0 + radius + gap * 0.5, y);
    for _ in 0..180 {
        sim.tick();
        if sim.blobs().len() == 1 {
            return Some(sim.time());
        }
    }
    None
}

#[test]
fn nearby_twins_attract_each_other() {
    for level in [0, 3, 7] {
        let close = time_to_merge(level, 20.0).expect("a small gap closes");
        assert!(close < 0.8, "level {level} took {close} seconds");
    }
    assert!(time_to_merge(0, 90.0).is_none(), "distant twins must stay apart");
}

#[test]
fn different_numbers_do_not_attract() {
    let mut sim = quiet_sim();
    let y = BOX_HEIGHT - 28.0;
    let left = add_blob(&mut sim, 0, 160.0, y);
    add_blob(&mut sim, 1, 232.0, y);
    run(&mut sim, 2.0);
    let moved = (sim.blob(left).expect("still there").center().x - 160.0).abs();
    assert!(moved < 3.0, "moved by {moved}");
}

#[test]
fn a_merge_does_not_jump_between_frames() {
    let mut sim = quiet_sim();
    add_blob(&mut sim, 0, 170.0, 200.0);
    add_blob(&mut sim, 0, 230.0, 200.0);
    for _ in 0..120 {
        let before = geometry::mean(&sim.blobs().iter().map(Blob::center).collect::<Vec<_>>());
        sim.tick();
        if let [merged] = sim.blobs() {
            let jump = (merged.center_at(0.0) - before).length();
            assert!(jump < 3.0, "jumped by {jump}");
            return;
        }
    }
    panic!("the blobs never merged");
}

#[test]
#[ignore = "prints numbers for tuning"]
fn magnet_table() {
    for level in [0, 2, 4, 7, 10] {
        let times = [6.0, 12.0, 20.0, 30.0, 38.0].map(|gap| time_to_merge(level, gap));
        eprintln!("level {level}: {times:?}");
    }
}
