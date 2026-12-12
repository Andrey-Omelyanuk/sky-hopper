use sky_sim::{Level, Sim, DEFAULT_DT};

const LEVEL: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../levels/level1.json");

#[test]
fn level1_contract_matches_the_rust_layout() {
    // The Rust cave story intentionally changes the shared level before the
    // Godot scene catches up. Keep the pinned counts aligned with the JSON.
    let level = Level::from_path(LEVEL).expect("level1.json should load");
    level.validate().expect("level1.json should be valid");

    assert_eq!(level.name, "level1_night_hills");
    assert_eq!(level.coin_count(), 14);
    assert_eq!(level.blocking_count(), 31);
    assert_eq!(level.entity_count(), 55);
    assert_eq!(level.player_spawn.x, 120.0);
    assert_eq!(level.player_spawn.y, 600.0);
}

#[test]
fn sim_advances_exactly_one_tick_per_step() {
    let level = Level::from_path(LEVEL).expect("level1.json should load");
    let mut sim = Sim::new(&level, DEFAULT_DT);

    assert_eq!(sim.tick(), 0);

    for _ in 0..60 {
        sim.step();
    }

    assert_eq!(sim.tick(), 60);
    assert!(
        (sim.elapsed() - 1.0).abs() < 1e-9,
        "elapsed = {}",
        sim.elapsed()
    );
    assert_eq!(sim.level_meta().coins_total, 14);
    assert_eq!(sim.level_meta().entity_count, 55);
}
