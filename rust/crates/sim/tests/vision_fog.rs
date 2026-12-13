use std::f32::consts::PI;

use sky_sim::vision::{HALF_ANGLE, VISION_RANGE};
use sky_sim::{
    with_synthetic, Bounds, Entity, Level, LevelWorld, Point, Sim, StaticWorld, SyntheticOptions,
    Vec2, Vision, DEFAULT_DT,
};

const LEVEL: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../levels/level1.json");

fn level() -> Level {
    let level = Level::from_path(LEVEL).expect("level1.json should load");
    level.validate().expect("level1.json should be valid");
    level
}

fn long_platform_level() -> Level {
    Level {
        format: 1,
        name: "fog_clip_test".to_string(),
        world: LevelWorld {
            bounds: Bounds {
                min: Point::new(-200.0, -1000.0),
                max: Point::new(4200.0, 1050.0),
            },
            kill_plane_y: 800.0,
            gravity: 1500.0,
        },
        player_spawn: Point::new(250.0, 620.0),
        entities: vec![
            Entity::Platform {
                name: "Stand".to_string(),
                pos: Point::new(75.0, 664.0),
                size: Point::new(450.0, 48.0),
                casts_shadow: true,
            },
            Entity::Platform {
                name: "Ground".to_string(),
                pos: Point::new(2100.0, 664.0),
                size: Point::new(3400.0, 48.0),
                casts_shadow: true,
            },
        ],
    }
}

#[test]
fn remembered_geometry_keeps_only_the_seen_chunk() {
    let mut sim = Sim::new(&long_platform_level(), DEFAULT_DT);

    // Look right long enough to remember the near half of a very long floor.
    sim.set_facing(0.0);
    for _ in 0..120 {
        sim.step();
    }

    // Look up so the floor leaves the cone and becomes a memory silhouette.
    sim.set_facing(-PI / 2.0);
    for _ in 0..30 {
        sim.step();
    }

    let memory = sim.fog_memory();
    let platform = memory
        .entries()
        .iter()
        .find(|entry| entry.kind == "platform" && entry.bounds.max.x > 3000.0)
        .expect("the long floor has a memory entry");
    assert!(platform.seen, "the floor should be remembered");
    assert!(!platform.visible, "the floor is outside the upward cone");

    let cells: Vec<Vec2> = memory.seen_cell_centers_in(platform.bounds).collect();
    assert!(!cells.is_empty(), "no floor cells were revealed");

    let max_x = cells.iter().map(|cell| cell.x).fold(f32::MIN, f32::max);
    let min_y = cells.iter().map(|cell| cell.y).fold(f32::MAX, f32::min);
    let max_y = cells.iter().map(|cell| cell.y).fold(f32::MIN, f32::max);

    let far = Vec2::new(platform.bounds.max.x - 8.0, platform.bounds.center().y);
    assert!(
        max_x < far.x - 100.0,
        "the unseen far edge leaked into memory: {max_x} vs {}",
        far.x
    );
    assert!(
        memory.remembered_entry_at(far).is_none(),
        "a point that was never seen must stay unknown"
    );
    assert!(
        max_y - min_y > 20.0,
        "the platform was remembered as its top surface only ({min_y}..{max_y})"
    );
}

#[test]
fn vision_cone_is_150_degrees_and_stops_at_its_range() {
    assert!(
        (HALF_ANGLE.to_degrees() * 2.0 - 150.0).abs() < 0.01,
        "cone = {:.2} degrees",
        HALF_ANGLE.to_degrees() * 2.0
    );
    assert!(
        VISION_RANGE < 1000.0,
        "view distance should be bounded, got {VISION_RANGE}"
    );

    let world = StaticWorld::from_level(&level());
    let mut vision = Vision::new();
    // Look into the open sky: no wall blocks these rays, so they stop at range.
    vision.cast(&world, Vec2::new(120.0, 600.0), -PI / 2.0);
    assert!(
        vision
            .distances
            .iter()
            .all(|&distance| distance <= VISION_RANGE),
        "a ray reached past the view range"
    );
    assert!(
        vision
            .distances
            .iter()
            .any(|&distance| (distance - VISION_RANGE).abs() < 0.01),
        "no ray stopped at the view range"
    );
}

#[test]
fn raycast_hits_ground_and_right_wall() {
    let world = StaticWorld::from_level(&level());

    let down = world
        .raycast(Vec2::new(380.0, 600.0), Vec2::new(0.0, 1.0), 1000.0)
        .expect("ray should hit the ground");
    assert!((down - 40.0).abs() < 0.5, "down hit = {down}");

    assert!(
        world
            .raycast(Vec2::new(120.0, 600.0), Vec2::new(0.0, -1.0), 1000.0)
            .is_none(),
        "there should be open sky above the spawn"
    );

    let right = world
        .raycast(Vec2::new(120.0, 300.0), Vec2::new(1.0, 0.0), 5000.0)
        .expect("ray should hit the right wall");
    assert!((3000.0..4000.0).contains(&right), "right hit = {right}");

    assert!(world
        .raycast(Vec2::new(120.0, 300.0), Vec2::new(1.0, 0.0), 100.0)
        .is_none());
}

#[test]
fn vision_cone_has_128_rays_and_hits_the_floor() {
    let mut sim = Sim::new(&level(), DEFAULT_DT);
    for _ in 0..120 {
        sim.step();
    }

    assert_eq!(sim.vision_distances().len(), 128);
    assert!(sim.vision_distances().iter().all(|d| d.is_finite()));

    let nearest = sim.nearest_hit();
    assert!(
        nearest > 0.0 && nearest < 100.0,
        "nearest vision hit = {nearest}"
    );
}

#[test]
fn fog_remembers_blocking_objects_and_erases_disabled_coins() {
    let mut sim = Sim::new(&level(), DEFAULT_DT);
    for _ in 0..120 {
        sim.step();
    }

    let stats = sim.memory_stats();
    assert!(stats.visible > 0, "nothing visible: {stats:?}");
    assert!(stats.seen_cells > 0, "seen grid stayed empty: {stats:?}");

    let coin_id = sim
        .fog_memory()
        .entries()
        .iter()
        .find(|entry| entry.kind == "coin" && entry.visible)
        .map(|entry| entry.id)
        .expect("a coin should be visible to the right");
    let blocking_id = sim
        .fog_memory()
        .entries()
        .iter()
        .find(|entry| entry.blocking && entry.visible)
        .map(|entry| entry.id)
        .expect("a blocking object should be visible to the right");
    let seen_before = sim.seen_cells();

    // Look up: the remembered floor stays in memory outside the cone.
    sim.set_facing(-PI / 2.0);
    for _ in 0..30 {
        sim.step();
    }

    let blocking = sim
        .fog_memory()
        .entries()
        .iter()
        .find(|entry| entry.id == blocking_id)
        .expect("blocking entry");
    assert!(blocking.seen, "blocking memory disappeared");
    assert!(!blocking.visible, "floor should be outside the upward cone");
    assert!(sim.memory_stats().remembered > 0);
    assert!(sim.seen_cells() >= seen_before);

    // Look right again, then pretend the coin was collected.
    sim.set_facing(0.0);
    for _ in 0..5 {
        sim.step();
    }
    sim.set_memory_present(coin_id, false);
    for _ in 0..5 {
        sim.step();
    }

    let coin = sim
        .fog_memory()
        .entries()
        .iter()
        .find(|entry| entry.id == coin_id)
        .expect("coin entry");
    assert!(
        !coin.seen,
        "memory about a collected coin should be erased when it is looked at"
    );
}

#[test]
fn synthetic_objects_join_the_memory_grid() {
    let base = level();
    let base_entries = sky_sim::FogMemory::from_level(&base).entries().len();

    let synth = with_synthetic(
        &base,
        SyntheticOptions {
            memory: 100,
            solids: 10,
            seed: 7,
        },
    );
    assert_eq!(synth.entity_count(), base.entity_count() + 110);

    let mut sim = Sim::new(&synth, DEFAULT_DT);
    for _ in 0..30 {
        sim.step();
    }

    let stats = sim.memory_stats();
    assert_eq!(stats.entries, base_entries + 110);
    assert!(stats.candidates > 0, "spatial grid returned no candidates");
    assert!(stats.seen_cells > 0);
}
