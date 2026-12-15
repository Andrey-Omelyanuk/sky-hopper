use sky_sim::{
    Bounds, Entity, InputFrame, Level, LevelWorld, Point, Sim, SpiderState, Weapon, DEFAULT_DT,
};

const AIM: Point = Point::new(400.0, 420.0);

fn ground() -> Entity {
    Entity::Platform {
        name: "Ground".to_string(),
        pos: Point::new(900.0, 664.0),
        size: Point::new(2000.0, 48.0),
        casts_shadow: true,
    }
}

fn spider() -> Entity {
    Entity::Spider {
        name: "Spider".to_string(),
        pos: Point::new(400.0, 420.0),
        trigger_radius: 90.0,
        drop_delay: 0.06,
        fall_gravity: 4200.0,
        max_fall_speed: 1600.0,
        recover_delay: 1.4,
        climb_speed: 160.0,
    }
}

fn level(extra: Vec<Entity>) -> Level {
    let mut entities = vec![ground(), spider()];
    entities.extend(extra);
    Level {
        format: 1,
        name: "weapons_test".to_string(),
        world: LevelWorld {
            bounds: Bounds {
                min: Point::new(-200.0, -1000.0),
                max: Point::new(2200.0, 1050.0),
            },
            kill_plane_y: 800.0,
            gravity: 1500.0,
        },
        player_spawn: Point::new(100.0, 620.0),
        entities,
    }
}

fn fire(weapon: Weapon) -> InputFrame {
    InputFrame {
        move_x: 0.0,
        jump: false,
        aim: Some(AIM),
        shoot: true,
        interact: false,
        steal: false,
        weapon,
    }
}

fn hold(weapon: Weapon) -> InputFrame {
    InputFrame {
        move_x: 0.0,
        jump: false,
        aim: Some(AIM),
        shoot: false,
        interact: false,
        steal: false,
        weapon,
    }
}

fn settled(level: &Level) -> Sim {
    let mut sim = Sim::new(level, DEFAULT_DT);
    for _ in 0..30 {
        sim.step();
    }
    // The spider is far to the right, so it must still be waiting on silk.
    assert_eq!(sim.gameplay().spiders()[0].state, SpiderState::Hanging);
    sim
}

#[test]
fn laser_kills_a_hanging_spider() {
    let mut sim = settled(&level(Vec::new()));

    sim.step_with_input(fire(Weapon::Laser));

    assert_eq!(
        sim.gameplay().spiders()[0].state,
        SpiderState::Dead,
        "the laser should burn the spider"
    );
    assert_eq!(sim.gameplay().spiders_alive(), 0);
    assert_eq!(sim.gameplay().lasers().len(), 1, "a beam should be visible");

    let spider_entry = sim
        .fog_memory()
        .entries()
        .iter()
        .find(|entry| entry.kind == "spider")
        .expect("the spider has a memory entry");
    assert!(
        !spider_entry.present,
        "a burned spider must disappear from memory"
    );

    for _ in 0..20 {
        sim.step();
    }
    assert!(
        sim.gameplay().lasers().is_empty(),
        "the laser beam should fade out"
    );
}

#[test]
fn a_platform_blocks_the_laser() {
    let mut sim = settled(&level(vec![Entity::Platform {
        name: "Blocker".to_string(),
        pos: Point::new(250.0, 500.0),
        size: Point::new(40.0, 120.0),
        casts_shadow: true,
    }]));

    sim.step_with_input(fire(Weapon::Laser));

    assert_eq!(
        sim.gameplay().spiders()[0].state,
        SpiderState::Hanging,
        "the platform should stop the beam"
    );
    assert_eq!(sim.gameplay().spiders_alive(), 1);
}

#[test]
fn fireball_kills_the_spider_after_flight() {
    let mut sim = settled(&level(Vec::new()));

    sim.step_with_input(fire(Weapon::Fireball));
    assert_eq!(
        sim.gameplay().fireballs().len(),
        1,
        "a fireball should be in flight"
    );

    let mut killed = false;
    for _ in 0..120 {
        sim.step_with_input(hold(Weapon::Fireball));
        if sim.gameplay().spiders_alive() == 0 {
            killed = true;
            break;
        }
    }

    assert!(killed, "the fireball should reach and burn the spider");
    assert_eq!(sim.gameplay().spiders()[0].state, SpiderState::Dead);
}

#[test]
fn weapon_cooldown_limits_the_laser() {
    let mut sim = settled(&level(Vec::new()));

    // Hold fire for a few ticks; only the first shot should spawn a beam
    // because the cooldown is 0.22 s (about 13 ticks).
    sim.step_with_input(fire(Weapon::Laser));
    let beams = sim.gameplay().lasers().len();
    for _ in 0..5 {
        sim.step_with_input(fire(Weapon::Laser));
    }
    assert_eq!(
        sim.gameplay().lasers().len(),
        beams,
        "the laser must respect its cooldown"
    );
}
