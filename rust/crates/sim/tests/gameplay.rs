use sky_sim::{
    Bounds, Entity, InputFrame, Level, LevelWorld, Point, Sim, SpiderState, Weapon, DEFAULT_DT,
};

const RIGHT: InputFrame = InputFrame {
    move_x: 1.0,
    jump: false,
    aim: None,
    shoot: false,
    interact: false,
    steal: false,
    weapon: Weapon::None,
};

fn ground() -> Entity {
    Entity::Platform {
        name: "Ground".to_string(),
        pos: Point::new(900.0, 664.0),
        size: Point::new(2000.0, 48.0),
        casts_shadow: true,
    }
}

/// A flat test level: one long floor and `entities` on top of it.
fn flat_level(entities: Vec<Entity>) -> Level {
    let mut all = vec![ground()];
    all.extend(entities);
    Level {
        format: 1,
        name: "gameplay_test".to_string(),
        world: LevelWorld {
            bounds: Bounds {
                min: Point::new(-200.0, -1000.0),
                max: Point::new(2200.0, 1050.0),
            },
            kill_plane_y: 800.0,
            gravity: 1500.0,
        },
        player_spawn: Point::new(100.0, 620.0),
        entities: all,
    }
}

#[test]
fn coin_is_collected_on_contact() {
    let level = flat_level(vec![Entity::Coin {
        name: "Coin".to_string(),
        pos: Point::new(250.0, 605.0),
    }]);
    level.validate().expect("test level is valid");

    let mut sim = Sim::new(&level, DEFAULT_DT);
    for _ in 0..30 {
        sim.step();
    }
    assert_eq!(
        sim.gameplay().coins_taken,
        0,
        "an idle player should not collect a distant coin"
    );

    for _ in 0..120 {
        sim.step_with_input(RIGHT);
    }

    assert_eq!(sim.gameplay().coins_total, 1);
    assert_eq!(
        sim.gameplay().coins_taken,
        1,
        "the player walked into the coin"
    );
    assert!(sim.gameplay().coins()[0].taken);

    let coin_entry = sim
        .fog_memory()
        .entries()
        .iter()
        .find(|entry| entry.kind == "coin")
        .expect("the coin has a memory entry");
    assert!(
        !coin_entry.present,
        "a collected coin must disappear from fog memory"
    );
}

#[test]
fn spike_kills_and_player_respawns() {
    let level = flat_level(vec![Entity::Spike {
        name: "Spike".to_string(),
        pos: Point::new(300.0, 632.0),
    }]);

    let mut sim = Sim::new(&level, DEFAULT_DT);
    let mut died = false;
    for _ in 0..300 {
        sim.step_with_input(RIGHT);
        if !sim.player().alive {
            died = true;
            break;
        }
    }
    assert!(died, "the spike should kill the player");
    assert_eq!(sim.gameplay().deaths, 1);

    // Let the respawn timer elapse; no input, so the player stays at spawn.
    for _ in 0..40 {
        sim.step();
    }

    let player = sim.player();
    assert!(player.alive, "the player should respawn");
    assert!(
        (player.pos.x - 100.0).abs() < 1.0,
        "respawn x = {}",
        player.pos.x
    );
    assert_eq!(sim.gameplay().deaths, 1, "respawning must not add deaths");
}

#[test]
fn spider_drops_and_kills_the_player() {
    let level = flat_level(vec![Entity::Spider {
        name: "Spider".to_string(),
        pos: Point::new(400.0, 420.0),
        trigger_radius: 90.0,
        drop_delay: 0.06,
        fall_gravity: 4200.0,
        max_fall_speed: 1600.0,
        recover_delay: 1.4,
        climb_speed: 160.0,
    }]);

    let mut sim = Sim::new(&level, DEFAULT_DT);
    let mut died = false;
    for _ in 0..240 {
        sim.step_with_input(RIGHT);
        if !sim.player().alive {
            died = true;
            break;
        }
    }

    assert!(died, "the waiting spider should drop and kill the player");
    assert_eq!(sim.gameplay().deaths, 1);
    assert_ne!(
        sim.gameplay().spiders()[0].state,
        SpiderState::Hanging,
        "the spider should have left its silk"
    );
}

#[test]
fn reaching_the_goal_sets_the_flag() {
    let level = flat_level(vec![Entity::Goal {
        name: "Goal".to_string(),
        pos: Point::new(400.0, 640.0),
    }]);

    let mut sim = Sim::new(&level, DEFAULT_DT);
    for _ in 0..200 {
        sim.step_with_input(RIGHT);
        if sim.gameplay().goal_reached {
            break;
        }
    }

    assert!(
        sim.gameplay().goal_reached,
        "walking into the flag should win"
    );
}
