use sky_sim::{InputFrame, Level, Replay, ReplayCursor, Sim, DEFAULT_DT};

const LEVEL: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../levels/level1.json");
const REPLAY: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../../levels/replays/jump_right.json"
);

fn level() -> Level {
    let level = Level::from_path(LEVEL).expect("level1.json should load");
    level.validate().expect("level1.json should be valid");
    level
}

#[test]
fn player_falls_and_lands_on_the_ground() {
    let mut sim = Sim::new(&level(), DEFAULT_DT);
    for _ in 0..120 {
        sim.step();
    }

    let player = sim.player();
    assert!(player.grounded, "player should be on the floor");
    // Ground top is y=640, player half-height is 15.
    assert!(
        (player.pos.y - 625.0).abs() < 0.5,
        "player y = {}",
        player.pos.y
    );
}

#[test]
fn player_accelerates_to_move_speed() {
    let mut sim = Sim::new(&level(), DEFAULT_DT);
    for _ in 0..120 {
        sim.step();
    }

    let start_x = sim.player().pos.x;
    for _ in 0..60 {
        sim.step_with_input(InputFrame {
            move_x: 1.0,
            jump: false,
            aim: None,
            ..InputFrame::default()
        });
    }

    let player = sim.player();
    assert!(
        player.pos.x > start_x + 200.0,
        "player x = {}",
        player.pos.x
    );
    assert!(
        (player.velocity.x - 280.0).abs() < 1.0,
        "velocity.x = {}",
        player.velocity.x
    );
}

#[test]
fn full_jump_rises_and_lands_again() {
    let mut sim = Sim::new(&level(), DEFAULT_DT);
    for _ in 0..120 {
        sim.step();
    }
    assert!(sim.player().grounded);
    let ground_y = sim.player().pos.y;

    sim.step_with_input(InputFrame {
        move_x: 0.0,
        jump: true,
        aim: None,
        ..InputFrame::default()
    });
    assert!(!sim.player().grounded, "jump should leave the floor");

    let mut min_y = sim.player().pos.y;
    for _ in 0..30 {
        min_y = min_y.min(sim.player().pos.y);
        sim.step_with_input(InputFrame {
            move_x: 0.0,
            jump: true,
            aim: None,
            ..InputFrame::default()
        });
    }

    let mut landed_tick = None;
    for _ in 0..180 {
        min_y = min_y.min(sim.player().pos.y);
        if sim.player().grounded {
            landed_tick = Some(sim.tick());
            break;
        }
        sim.step_with_input(InputFrame {
            move_x: 0.0,
            jump: false,
            aim: None,
            ..InputFrame::default()
        });
    }

    assert!(
        min_y < ground_y - 120.0,
        "jump apex {} should be well above ground {}",
        min_y,
        ground_y
    );
    assert!(landed_tick.is_some(), "player should land again");
    assert!(sim.player().alive);
}

#[test]
fn replay_cursor_holds_the_last_frame() {
    let replay = Replay::from_path(REPLAY).expect("replay should load");
    replay
        .validate(Some("level1_night_hills"))
        .expect("replay should be valid");

    assert_eq!(replay.total_ticks(), 230);

    let mut cursor = ReplayCursor::new(&replay);
    assert_eq!(cursor.advance(0).move_x, 0.0);
    assert_eq!(cursor.advance(89).move_x, 0.0);
    assert_eq!(cursor.advance(90).move_x, 1.0);
    assert!(!cursor.advance(99).jump);
    assert!(cursor.advance(100).jump);
    assert!(!cursor.advance(122).jump);
}

#[test]
fn replay_moves_the_player_across_the_level() {
    let level = level();
    let replay = Replay::from_path(REPLAY).expect("replay should load");
    let mut sim = Sim::new(&level, DEFAULT_DT);
    let mut cursor = ReplayCursor::new(&replay);

    // Same untimed settle tick as the Godot harness.
    sim.step();

    for tick in 0..replay.total_ticks() {
        sim.step_with_input(cursor.advance(tick));
    }

    let player = sim.player();
    assert!(player.alive);
    assert!(
        player.pos.x > 300.0,
        "player should travel to the right, x = {}",
        player.pos.x
    );
}
