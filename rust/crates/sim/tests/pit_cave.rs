use sky_sim::{InputFrame, Level, Sim, DEFAULT_DT};

const LEVEL: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../levels/level1.json");

fn load_level() -> Level {
    Level::from_path(LEVEL).expect("level1.json should load")
}

fn is_in_cave(y: f32) -> bool {
    y > 690.0 && y < 880.0
}

#[test]
fn drips_fall_from_the_cave_ceiling_periodically() {
    let mut sim = Sim::new(&load_level(), DEFAULT_DT);
    assert_eq!(sim.drips().all().len(), 3, "cave should have three drips");

    let first = &sim.drips().all()[0];
    assert!(
        first.drop_pos().y >= first.pos.y && first.drop_pos().y <= first.landing_pos().y,
        "the drop should be between the ceiling and the floor"
    );
    let before = first.progress();

    for _ in 0..10 {
        sim.step();
    }
    let first = &sim.drips().all()[0];
    assert!(
        (first.progress() - before).abs() > 0.001 || first.landed_tick.is_some(),
        "the drip should be moving or landing"
    );

    let mut landed = false;
    for _ in 0..240 {
        sim.step();
        if sim.drips().all()[0].landed_tick.is_some() {
            landed = true;
            break;
        }
    }
    assert!(landed, "the drip should land within a few periods");
}

#[test]
fn falling_into_the_first_pit_puts_the_player_in_the_cave_and_keeps_them_alive() {
    let mut sim = Sim::new(&load_level(), DEFAULT_DT);
    sim.set_player_position(sky_sim::Vec2::new(850.0, 600.0));

    for _ in 0..180 {
        sim.step();
    }

    let player = sim.player();
    assert!(player.alive, "the player died in the first pit");
    assert!(
        is_in_cave(player.pos.y),
        "the player did not reach the cave: y={}",
        player.pos.y
    );
    assert!(
        (760.0..=1640.0).contains(&player.pos.x),
        "the player is outside the cave: x={}",
        player.pos.x
    );
}

#[test]
fn falling_into_the_second_pit_puts_the_player_in_the_cave_and_keeps_them_alive() {
    let mut sim = Sim::new(&load_level(), DEFAULT_DT);
    sim.set_player_position(sky_sim::Vec2::new(1500.0, 600.0));

    for _ in 0..180 {
        sim.step();
    }

    let player = sim.player();
    assert!(player.alive, "the player died in the second pit");
    assert!(
        is_in_cave(player.pos.y),
        "the player did not reach the cave: y={}",
        player.pos.y
    );
    assert!(
        (760.0..=1640.0).contains(&player.pos.x),
        "the player is outside the cave: x={}",
        player.pos.x
    );
}

#[test]
fn walking_through_the_cave_from_the_first_pit_to_the_second_lets_the_player_leave_through_the_second_pit(
) {
    let mut sim = Sim::new(&load_level(), DEFAULT_DT);
    sim.set_player_position(sky_sim::Vec2::new(850.0, 825.0));

    let escaped = walk_and_climb(&mut sim, 1.0, 1520.0, |x, y| x > 1640.0 && y < 650.0);
    assert!(
        escaped,
        "the player did not leave through the second pit: {:?}",
        sim.player().pos
    );
}

#[test]
fn walking_through_the_cave_from_the_second_pit_to_the_first_lets_the_player_leave_through_the_first_pit(
) {
    let mut sim = Sim::new(&load_level(), DEFAULT_DT);
    sim.set_player_position(sky_sim::Vec2::new(1500.0, 825.0));

    let escaped = walk_and_climb(&mut sim, -1.0, 840.0, |x, y| x < 760.0 && y < 650.0);
    assert!(
        escaped,
        "the player did not leave through the first pit: {:?}",
        sim.player().pos
    );
}

/// Hold a direction and jump periodically once the player is inside an exit
/// pit. The exact jump rhythm does not matter: every step climbs one ledge.
fn walk_and_climb(
    sim: &mut Sim,
    direction: f32,
    jump_line: f32,
    escaped: impl Fn(f32, f32) -> bool,
) -> bool {
    let mut jump_hold = 0u32;

    for _ in 0..2400 {
        let player = sim.player();
        let near_exit = if direction > 0.0 {
            player.pos.x > jump_line
        } else {
            player.pos.x < jump_line
        };

        // Hold the jump long enough for the full arc; tapping it would cut the
        // ascent and make the 41 px cave steps unreachable.
        if player.grounded && near_exit && jump_hold == 0 {
            jump_hold = 24;
        }
        let jump = jump_hold > 0;
        jump_hold = jump_hold.saturating_sub(1);

        sim.step_with_input(InputFrame {
            move_x: direction,
            jump,
            ..InputFrame::default()
        });

        let player = sim.player();
        if player.alive && escaped(player.pos.x, player.pos.y) {
            return true;
        }
    }
    false
}
