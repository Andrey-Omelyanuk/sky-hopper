use sky_sim::{Bounds, Entity, InputFrame, Level, LevelWorld, Point, Sim, DEFAULT_DT};

fn level() -> Level {
    Level {
        format: 1,
        name: "memory_dynamic_test".to_string(),
        world: LevelWorld {
            bounds: Bounds {
                min: Point::new(-200.0, -1000.0),
                max: Point::new(2200.0, 1050.0),
            },
            kill_plane_y: 800.0,
            gravity: 1500.0,
        },
        player_spawn: Point::new(250.0, 620.0),
        entities: vec![
            Entity::Platform {
                name: "Ground".to_string(),
                pos: Point::new(900.0, 664.0),
                size: Point::new(2000.0, 48.0),
                casts_shadow: true,
            },
            Entity::Spider {
                name: "Spider".to_string(),
                pos: Point::new(250.0, 300.0),
                trigger_radius: 500.0,
                drop_delay: 0.0,
                fall_gravity: 200.0,
                max_fall_speed: 500.0,
                recover_delay: 10.0,
                climb_speed: 0.0,
            },
        ],
    }
}

fn look_at(x: f32, y: f32) -> InputFrame {
    InputFrame {
        aim: Some(Point::new(x, y)),
        ..InputFrame::default()
    }
}

#[test]
fn spider_memory_follows_the_last_seen_position() {
    let mut sim = Sim::new(&level(), DEFAULT_DT);

    // Look straight up so the slowly falling spider stays visible.
    let up = look_at(250.0, 0.0);
    for _ in 0..30 {
        sim.step_with_input(up);
    }

    let spider_pos = sim.gameplay().spiders()[0].pos;
    let entry = sim
        .fog_memory()
        .entries()
        .iter()
        .find(|entry| entry.kind == "spider")
        .expect("the spider has a memory entry");
    assert!(entry.seen && entry.visible, "the spider should be visible");
    assert!(
        (entry.anchor - spider_pos).length() < 1.0,
        "memory anchor {:?} should follow the spider {:?}",
        entry.anchor,
        spider_pos
    );
    let last_seen = entry.anchor;

    // Look right: the spider leaves the cone and keeps falling.
    let right = look_at(1000.0, 620.0);
    for _ in 0..20 {
        sim.step_with_input(right);
    }

    let entry = sim
        .fog_memory()
        .entries()
        .iter()
        .find(|entry| entry.kind == "spider")
        .expect("the spider has a memory entry");
    assert!(!entry.visible, "the spider is outside the cone now");
    assert!(
        (entry.anchor - last_seen).length() < 1.0,
        "memory must freeze at the last seen position"
    );

    let spider_pos = sim.gameplay().spiders()[0].pos;
    assert!(
        (spider_pos - entry.anchor).length() > 1.0,
        "the real spider kept moving away from the frozen memory"
    );
}
