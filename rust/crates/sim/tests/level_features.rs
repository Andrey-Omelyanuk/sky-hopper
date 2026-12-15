use sky_sim::{levels_dir, InputFrame, Level, Point, Sim, SpiderState, Vec2, Weapon, DEFAULT_DT};

fn load(file: &str) -> Level {
    let path = levels_dir().join(file);
    Level::from_path(&path)
        .unwrap_or_else(|error| panic!("{} should load: {error}", path.display()))
}

fn step_for(sim: &mut Sim, ticks: u32) {
    for _ in 0..ticks {
        sim.step();
    }
}

fn right() -> InputFrame {
    InputFrame {
        move_x: 1.0,
        ..InputFrame::default()
    }
}

fn fire(aim: Point, weapon: Weapon) -> InputFrame {
    InputFrame {
        aim: Some(aim),
        shoot: true,
        weapon,
        ..InputFrame::default()
    }
}

fn blind_entry(sim: &Sim) -> &sky_sim::fog::MemoryEntry {
    sim.fog_memory()
        .entries()
        .iter()
        .find(|entry| {
            entry.kind == "platform" && entry.bounds.min.x < 200.0 && entry.bounds.max.x > 100.0
        })
        .expect("blind ledge memory entry")
}

#[test]
fn jump_lab_tests_variable_jump_height() {
    let level = load("level3.json");
    level.validate().expect("level3 should be valid");

    let mut full = Sim::new(&level, DEFAULT_DT);
    step_for(&mut full, 20);
    let start_y = full.player().pos.y;
    let mut highest = start_y;
    for _ in 0..45 {
        full.step_with_input(InputFrame {
            jump: true,
            ..InputFrame::default()
        });
        highest = highest.min(full.player().pos.y);
    }
    let full_rise = start_y - highest;

    let mut tap = Sim::new(&level, DEFAULT_DT);
    step_for(&mut tap, 20);
    let start_y = tap.player().pos.y;
    let mut highest = start_y;
    for tick in 0..45 {
        tap.step_with_input(InputFrame {
            jump: tick == 0,
            ..InputFrame::default()
        });
        highest = highest.min(tap.player().pos.y);
    }
    let tap_rise = start_y - highest;

    assert!(
        full_rise > 112.0,
        "a held jump should clear the first 112 px ledge: {full_rise}"
    );
    assert!(
        tap_rise < 80.0,
        "a short tap should not reach the high ledge: {tap_rise}"
    );
    assert!(
        full_rise > tap_rise + 50.0,
        "held ({full_rise}) and tap ({tap_rise}) jumps should differ"
    );
}

#[test]
fn blind_climb_remembers_the_side_ledge_after_looking_left() {
    let level = load("level4.json");
    level.validate().expect("level4 should be valid");

    let mut sim = Sim::new(&level, DEFAULT_DT);
    step_for(&mut sim, 20);

    assert!(
        !blind_entry(&sim).seen,
        "the side ledge starts behind the player"
    );

    sim.set_facing(std::f32::consts::PI);
    step_for(&mut sim, 4);
    assert!(
        blind_entry(&sim).seen,
        "looking left reveals the side ledge"
    );
    assert!(
        blind_entry(&sim).visible,
        "the side ledge is visible in the cone"
    );

    sim.set_facing(0.0);
    step_for(&mut sim, 4);
    let entry = blind_entry(&sim);
    assert!(entry.seen && !entry.visible);
    assert!(entry.remembered(), "the ledge stays as a fog silhouette");
}

#[test]
fn house_laser_is_blocked_by_walls_but_passes_through_the_opening() {
    let level = load("level5.json");
    level.validate().expect("level5 should be valid");

    let mut blocked = Sim::new(&level, DEFAULT_DT);
    blocked.set_player_position(Vec2::new(850.0, 445.0));
    step_for(&mut blocked, 5);
    blocked.step_with_input(fire(Point::new(430.0, 435.0), Weapon::Laser));
    assert_eq!(
        blocked.gameplay().spiders()[0].state,
        SpiderState::Hanging,
        "the house wall should stop the laser"
    );

    let mut open = Sim::new(&level, DEFAULT_DT);
    open.set_player_position(Vec2::new(850.0, 625.0));
    step_for(&mut open, 5);
    open.step_with_input(fire(Point::new(430.0, 620.0), Weapon::Laser));
    assert_eq!(
        open.gameplay().spiders()[2].state,
        SpiderState::Dead,
        "the beam should pass through the open lower part of the house"
    );
}

#[test]
fn house_wall_stops_a_fireball() {
    let level = load("level5.json");
    let mut sim = Sim::new(&level, DEFAULT_DT);
    sim.set_player_position(Vec2::new(850.0, 445.0));
    step_for(&mut sim, 5);
    sim.step_with_input(fire(Point::new(430.0, 435.0), Weapon::Fireball));
    step_for(&mut sim, 40);

    assert_eq!(
        sim.gameplay().spiders()[0].state,
        SpiderState::Hanging,
        "the fireball should explode against the house wall"
    );
}

#[test]
fn spider_gallery_spiders_drop_land_and_return() {
    let level = load("level6.json");
    level.validate().expect("level6 should be valid");

    let mut sim = Sim::new(&level, DEFAULT_DT);
    step_for(&mut sim, 10);
    assert!(sim
        .gameplay()
        .spiders()
        .iter()
        .all(|spider| spider.state == SpiderState::Hanging));

    sim.set_player_position(Vec2::new(520.0, 600.0));
    sim.step();
    assert_ne!(
        sim.gameplay().spiders()[0].state,
        SpiderState::Hanging,
        "standing under the spider should trigger it"
    );

    sim.set_player_position(Vec2::new(100.0, 600.0));
    let mut landed = false;
    let mut returning = false;
    let mut returned = false;
    for _ in 0..300 {
        sim.step();
        match sim.gameplay().spiders()[0].state {
            SpiderState::Landed => landed = true,
            SpiderState::Returning => returning = true,
            SpiderState::Hanging if landed && returning => {
                returned = true;
                break;
            }
            _ => {}
        }
    }

    assert!(landed, "the spider should reach the floor");
    assert!(
        returning,
        "the spider should climb back after recover_delay"
    );
    assert!(returned, "the spider should return to its silk");
    assert!(sim.player().alive);
}

#[test]
fn echo_cave_drips_follow_shared_periods() {
    let level = load("level7.json");
    level.validate().expect("level7 should be valid");
    assert!(level
        .entities
        .iter()
        .any(|entity| entity.kind() == "cave_tunnel"));

    let mut sim = Sim::new(&level, DEFAULT_DT);
    assert_eq!(sim.drips().all().len(), 3);
    let periods: Vec<f32> = sim.drips().all().iter().map(|drip| drip.period).collect();
    assert_eq!(periods, vec![1.8, 2.7, 3.4]);
    for drip in sim.drips().all() {
        assert!((drip.landing_pos().y - 840.0).abs() < 0.01);
    }

    step_for(&mut sim, 240);
    assert!(
        sim.drips()
            .all()
            .iter()
            .all(|drip| drip.landed_tick.is_some()),
        "every drip should land within its period"
    );
}

#[test]
fn spike_gauntlet_kills_once_and_respawns_with_invulnerability() {
    let level = load("level8.json");
    level.validate().expect("level8 should be valid");

    let mut sim = Sim::new(&level, DEFAULT_DT);
    step_for(&mut sim, 10);
    sim.set_player_position(Vec2::new(520.0, 620.0));
    sim.step();
    assert!(!sim.player().alive, "the spike should kill the player");
    assert_eq!(sim.gameplay().deaths, 1);

    for _ in 0..60 {
        sim.step();
        if sim.player().alive {
            break;
        }
    }
    assert!(sim.player().alive, "the player should respawn");
    assert!(
        (sim.player().pos.x - 120.0).abs() < 1.0,
        "respawn x = {}",
        sim.player().pos.x
    );
    assert_eq!(sim.gameplay().deaths, 1);

    sim.set_player_position(Vec2::new(520.0, 620.0));
    sim.step();
    assert!(
        sim.player().alive && sim.gameplay().deaths == 1,
        "spawn invulnerability should protect the player briefly"
    );

    let mut died_again = false;
    for _ in 0..80 {
        sim.step();
        if sim.gameplay().deaths >= 2 {
            died_again = true;
            break;
        }
    }
    assert!(
        died_again,
        "the spike should kill again after invulnerability"
    );
}

#[test]
fn abyss_fall_below_the_kill_plane_kills_and_respawns() {
    let level = load("level9.json");
    level.validate().expect("level9 should be valid");
    assert!(
        level
            .entities
            .iter()
            .all(|entity| entity.kind() != "cave_tunnel"),
        "the abyss level should have no cave rescue"
    );

    let mut sim = Sim::new(&level, DEFAULT_DT);
    sim.set_player_position(Vec2::new(350.0, 600.0));
    let mut died = false;
    for _ in 0..120 {
        sim.step();
        if !sim.player().alive {
            died = true;
        }
    }

    assert!(died, "falling into the abyss should kill the player");
    assert!(sim.player().alive, "the player should respawn");
    assert!(
        (sim.player().pos.x - 120.0).abs() < 1.0,
        "respawn x = {}",
        sim.player().pos.x
    );
    assert_eq!(sim.gameplay().deaths, 1);
}

#[test]
fn weapon_range_laser_hits_within_range_and_stops_at_walls() {
    let level = load("level10.json");
    level.validate().expect("level10 should be valid");

    let mut mid = Sim::new(&level, DEFAULT_DT);
    step_for(&mut mid, 20);
    mid.step_with_input(fire(Point::new(800.0, 480.0), Weapon::Laser));
    assert_eq!(
        mid.gameplay().spiders()[1].state,
        SpiderState::Dead,
        "the mid-range spider should be burned"
    );
    assert_eq!(
        mid.gameplay().spiders()[2].state,
        SpiderState::Hanging,
        "the laser should not reach the far spider"
    );

    let mut far = Sim::new(&level, DEFAULT_DT);
    step_for(&mut far, 20);
    far.step_with_input(fire(Point::new(1180.0, 480.0), Weapon::Laser));
    assert_eq!(
        far.gameplay().spiders()[2].state,
        SpiderState::Hanging,
        "the laser range should stop before 900 px"
    );

    let mut walled = Sim::new(&level, DEFAULT_DT);
    walled.set_player_position(Vec2::new(700.0, 625.0));
    step_for(&mut walled, 5);
    walled.step_with_input(fire(Point::new(1150.0, 500.0), Weapon::Laser));
    assert_eq!(
        walled.gameplay().spiders()[3].state,
        SpiderState::Hanging,
        "the screen should block the laser"
    );
}

#[test]
fn weapon_range_is_underground_and_the_screen_is_passable() {
    let level = load("level10.json");
    level.validate().expect("level10 should be valid");
    assert!(
        level
            .entities
            .iter()
            .any(|entity| entity.kind() == "cave_tunnel"),
        "the weapon range should be an underground cave"
    );

    let mut sim = Sim::new(&level, DEFAULT_DT);
    sim.set_player_position(Vec2::new(900.0, 625.0));
    step_for(&mut sim, 5);
    for _ in 0..40 {
        sim.step_with_input(right());
    }
    assert!(
        sim.player().pos.x > 1000.0,
        "the player should walk under the blast wall: x={}",
        sim.player().pos.x
    );
    assert!(sim.player().alive);
}

#[test]
fn weapon_range_fireball_hits_a_distant_spider() {
    let level = load("level10.json");
    let mut sim = Sim::new(&level, DEFAULT_DT);
    step_for(&mut sim, 20);
    sim.step_with_input(fire(Point::new(800.0, 480.0), Weapon::Fireball));
    step_for(&mut sim, 120);

    assert_eq!(
        sim.gameplay().spiders()[1].state,
        SpiderState::Dead,
        "the fireball should reach and burn the mid-range spider"
    );
}

#[test]
fn two_routes_collect_coins_and_reach_the_goal() {
    let level = load("level11.json");
    level.validate().expect("level11 should be valid");

    let upper = level
        .entities
        .iter()
        .filter(|entity| entity.name().starts_with("Up"))
        .count();
    let spikes = level
        .entities
        .iter()
        .filter(|entity| entity.kind() == "spike")
        .count();
    assert!(upper >= 5, "upper route should have platforms: {upper}");
    assert!(spikes >= 3, "lower route should have spikes: {spikes}");
    assert!(level.coin_count() >= 6);

    let mut sim = Sim::new(&level, DEFAULT_DT);
    sim.set_player_position(Vec2::new(1700.0, 620.0));
    step_for(&mut sim, 5);
    for _ in 0..90 {
        sim.step_with_input(right());
        if sim.gameplay().goal_reached {
            break;
        }
    }

    assert!(sim.gameplay().coins_taken >= 1);
    assert!(sim.gameplay().goal_reached, "the goal should end the level");
}
