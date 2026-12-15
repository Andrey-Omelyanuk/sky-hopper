use sky_sim::{levels_dir, Level, Sim, DEFAULT_DT};

fn load_level13() -> Level {
    let path = levels_dir().join("level13.json");
    Level::from_path(&path)
        .unwrap_or_else(|error| panic!("{} should load: {error}", path.display()))
}

fn count_kind(level: &Level, kind: &str) -> usize {
    level
        .entities
        .iter()
        .filter(|entity| entity.kind() == kind)
        .count()
}

#[test]
fn stress_range_has_many_objects_for_performance_testing() {
    let level = load_level13();
    level.validate().expect("level13 should be valid");
    assert_eq!(level.name, "level13_stress_range");
    assert!(
        level.entity_count() >= 1000,
        "stress level should have at least 1000 entities: {}",
        level.entity_count()
    );
    assert!(count_kind(&level, "platform") >= 250);
    assert!(count_kind(&level, "spike") >= 50);
    assert!(count_kind(&level, "spider") >= 30);
    assert!(count_kind(&level, "drip") >= 20);
    assert!(level.coin_count() >= 600);
    assert!(level.blocking_count() >= 250);
    assert!(level.entities.iter().any(|entity| entity.kind() == "goal"));
}

#[test]
fn stress_range_simulates_and_spawns_safely() {
    let level = load_level13();
    let mut sim = Sim::new(&level, DEFAULT_DT);
    for _ in 0..120 {
        sim.step();
    }

    assert_eq!(sim.tick(), 120);
    assert_eq!(sim.gameplay().coins_total, level.coin_count());
    assert!(sim.player().alive);
    assert!((sim.player().pos.x - level.player_spawn.x).abs() < 1.0);
}
