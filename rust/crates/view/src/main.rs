//! Interactive renderer for the Rust Sky Hopper simulation (M3).
//!
//! Run with a window (`cargo run -p sky-view`) or capture a deterministic
//! frame for comparison with Godot:
//!
//! ```sh
//! cargo run -p sky-view -- --replay ../levels/replays/jump_right.json \
//!   --screenshot /tmp/rust_view.png --at-tick 140
//! ```

mod args;
mod audio;
mod camera;
mod draw;
mod lighting;
mod overlay;

use macroquad::prelude::*;
use sky_sim::level::{Level, Point};
use sky_sim::{InputFrame, Replay, Sim, Weapon, DEFAULT_DT, DEFAULT_TICK_RATE};

use crate::camera::{Camera, Limits};
use crate::draw::{OverlayKind, SceneFlags, ScreenState};

fn window_conf() -> Conf {
    Conf {
        window_title: "Sky Hopper — Rust (M3)".to_owned(),
        window_width: 1280,
        window_height: 720,
        high_dpi: false,
        fullscreen: false,
        sample_count: 4,
        window_resizable: true,
        ..Default::default()
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    if let Err(error) = run().await {
        eprintln!("sky-view: {error}");
        std::process::exit(1);
    }
}

async fn run() -> Result<(), String> {
    let args = match args::parse_env()? {
        Some(args) => args,
        None => {
            println!("{}", args::help());
            return Ok(());
        }
    };

    let mut level = Level::from_path(&args.level)
        .map_err(|error| format!("failed to load {}: {error}", args.level.display()))?;
    if let Some((x, y)) = args.spawn {
        level.player_spawn = Point::new(x, y);
    }
    level
        .validate()
        .map_err(|error| format!("invalid level {}: {error}", args.level.display()))?;

    let replay = match &args.replay {
        Some(path) => {
            let replay = Replay::from_path(path)
                .map_err(|error| format!("failed to load {}: {error}", path.display()))?;
            replay
                .validate(Some(&level.name))
                .map_err(|error| format!("invalid replay {}: {error}", path.display()))?;
            Some(replay)
        }
        None => None,
    };

    let mut sim = Sim::new(&level, DEFAULT_DT);
    // One settle tick after spawn, matching the Godot harness and sky-bench.
    sim.step();

    let mut ticks_done = 0u64;
    let mut replay_index = 0usize;
    let mut held_input = InputFrame::default();

    let viewport = vec2(screen_width(), screen_height());
    let ui_scale = (viewport.x / camera::DESIGN_WIDTH)
        .min(viewport.y / camera::DESIGN_HEIGHT)
        .max(0.01);
    let mut camera = Camera::new(args.zoom * ui_scale, viewport, Limits::GODOT_LEVEL1);
    camera.snap_to(sim_world(sim.player().pos));

    let mut flags = SceneFlags {
        vision: args.show_vision,
        memory: args.show_memory,
        seen_grid: args.show_seen_grid,
    };
    let mut lighting = lighting::Lighting::new();

    if let Some(path) = &args.screenshot {
        let target = args
            .at_tick
            .unwrap_or_else(|| replay.as_ref().map_or(0, Replay::total_ticks));

        while ticks_done < target {
            let input = replay_input(&replay, &mut replay_index, &mut held_input, ticks_done);
            sim.step_with_input(input);
            ticks_done += 1;
        }

        camera.snap_to(sim_world(sim.player().pos));
        let hud = args.hud.unwrap_or(false);
        draw::draw_frame(&level, &sim, &camera, &flags, hud, &mut lighting);
        let overlay = match args.overlay {
            args::OverlayMode::None => OverlayKind::None,
            args::OverlayMode::Menu => OverlayKind::Menu,
            args::OverlayMode::Win => OverlayKind::Win,
        };
        draw::draw_overlay(overlay, &sim, &camera);

        if let Some(parent) = path.parent() {
            if !parent.as_os_str().is_empty() {
                std::fs::create_dir_all(parent)
                    .map_err(|error| format!("failed to create {}: {error}", parent.display()))?;
            }
        }
        let path_str = path
            .to_str()
            .ok_or_else(|| format!("screenshot path is not UTF-8: {}", path.display()))?;
        get_screen_data().export_png(path_str);
        println!(
            "screenshot: {} (tick {}, level {})",
            path.display(),
            sim.tick(),
            level.name
        );
        return Ok(());
    }

    let mut sfx = if args.audio {
        Some(audio::Sfx::new(&sim))
    } else {
        None
    };
    if args.sfx_test {
        if let Some(sfx) = &sfx {
            sfx.play_all();
        }
        std::thread::sleep(std::time::Duration::from_millis(500));
        return Ok(());
    }

    let mut accumulator = 0.0f32;
    let step = 1.0 / DEFAULT_TICK_RATE as f32;
    let hud = args.hud.unwrap_or(true);
    let mut active_weapon = Weapon::None;
    let mut screen = if replay.is_some() {
        ScreenState::Playing
    } else {
        ScreenState::Menu
    };

    loop {
        if is_key_pressed(KeyCode::Escape) {
            match screen {
                ScreenState::Menu => break,
                ScreenState::Playing => {
                    screen = ScreenState::Menu;
                    accumulator = 0.0;
                }
            }
        }

        if screen == ScreenState::Menu {
            if is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::Space) {
                screen = ScreenState::Playing;
                accumulator = 0.0;
            }
            draw::draw_frame(&level, &sim, &camera, &flags, false, &mut lighting);
            draw::draw_overlay(OverlayKind::Menu, &sim, &camera);
            next_frame().await;
            continue;
        }

        if is_key_pressed(KeyCode::R) {
            sim = Sim::new(&level, DEFAULT_DT);
            sim.step();
            ticks_done = 0;
            replay_index = 0;
            held_input = InputFrame::default();
            active_weapon = Weapon::None;
            if let Some(sfx) = &mut sfx {
                sfx.reset(&sim);
            }
            camera.snap_to(sim_world(sim.player().pos));
        }
        if is_key_pressed(KeyCode::F) {
            flags.vision = !flags.vision;
        }
        if is_key_pressed(KeyCode::M) {
            flags.memory = !flags.memory;
        }
        if is_key_pressed(KeyCode::G) {
            flags.seen_grid = !flags.seen_grid;
        }
        if is_key_pressed(KeyCode::F12) || is_key_pressed(KeyCode::P) {
            let path = "/tmp/sky-hopper-view.png";
            get_screen_data().export_png(path);
            println!("screenshot: {path} (tick {})", sim.tick());
        }
        if replay.is_none() {
            if is_key_pressed(KeyCode::Key1) {
                active_weapon = toggle_weapon(active_weapon, Weapon::Laser);
            }
            if is_key_pressed(KeyCode::Key2) {
                active_weapon = toggle_weapon(active_weapon, Weapon::Fireball);
            }
        }

        let frame_dt = get_frame_time().min(0.25);
        accumulator += frame_dt;
        let mut steps = 0;
        while accumulator >= step && steps < 8 {
            let input = if replay.is_some() {
                replay_input(&replay, &mut replay_index, &mut held_input, ticks_done)
            } else if sim.gameplay().goal_reached {
                InputFrame::default()
            } else {
                interactive_input(&camera, active_weapon)
            };
            sim.step_with_input(input);
            ticks_done += 1;
            accumulator -= step;
            steps += 1;
        }

        if let Some(sfx) = &mut sfx {
            sfx.update(&sim);
        }
        camera.follow(sim_world(sim.player().pos), frame_dt, 7.0);
        draw::draw_frame(&level, &sim, &camera, &flags, hud, &mut lighting);
        let overlay = if sim.gameplay().goal_reached {
            OverlayKind::Win
        } else {
            OverlayKind::None
        };
        draw::draw_overlay(overlay, &sim, &camera);
        next_frame().await;
    }

    Ok(())
}

fn replay_input(
    replay: &Option<Replay>,
    index: &mut usize,
    held: &mut InputFrame,
    tick: u64,
) -> InputFrame {
    let Some(replay) = replay else {
        return InputFrame::default();
    };

    while let Some(frame) = replay.frames.get(*index) {
        if frame.tick > tick {
            break;
        }
        *held = frame.input;
        *index += 1;
    }
    *held
}

fn toggle_weapon(current: Weapon, slot: Weapon) -> Weapon {
    if current == slot {
        Weapon::None
    } else {
        slot
    }
}

fn interactive_input(camera: &Camera, weapon: Weapon) -> InputFrame {
    let left = is_key_down(KeyCode::A) || is_key_down(KeyCode::Left);
    let right = is_key_down(KeyCode::D) || is_key_down(KeyCode::Right);
    let move_x = match (left, right) {
        (true, false) => -1.0,
        (false, true) => 1.0,
        _ => 0.0,
    };
    let jump = is_key_down(KeyCode::Space) || is_key_down(KeyCode::W) || is_key_down(KeyCode::Up);
    // E mirrors the Godot hint `E/ЛКМ — выстрел` and is friendlier than a
    // touchpad tap, which some drivers do not report as a held left button.
    let shoot = is_mouse_button_down(MouseButton::Left) || is_key_down(KeyCode::E);

    let (mouse_x, mouse_y) = mouse_position();
    let aim = camera.screen_to_world(vec2(mouse_x, mouse_y));

    InputFrame {
        move_x,
        jump,
        aim: Some(Point::new(aim.x, aim.y)),
        shoot,
        weapon,
    }
}

fn sim_world(point: sky_sim::Vec2) -> Vec2 {
    vec2(point.x, point.y)
}

#[cfg(test)]
mod tests {
    use super::*;
    use sky_sim::ReplayFrame;

    fn sample_replay() -> Replay {
        Replay {
            format: 1,
            level: "level1_night_hills".to_string(),
            tick_rate: 60,
            seed: 0,
            ticks: 0,
            frames: vec![
                ReplayFrame {
                    tick: 0,
                    input: InputFrame {
                        move_x: 0.0,
                        jump: false,
                        aim: None,
                        ..InputFrame::default()
                    },
                },
                ReplayFrame {
                    tick: 2,
                    input: InputFrame {
                        move_x: 1.0,
                        jump: false,
                        aim: None,
                        ..InputFrame::default()
                    },
                },
            ],
        }
    }

    #[test]
    fn replay_input_holds_the_last_frame() {
        let replay = Some(sample_replay());
        let mut index = 0;
        let mut held = InputFrame::default();

        assert_eq!(replay_input(&replay, &mut index, &mut held, 0).move_x, 0.0);
        assert_eq!(replay_input(&replay, &mut index, &mut held, 1).move_x, 0.0);
        assert_eq!(replay_input(&replay, &mut index, &mut held, 2).move_x, 1.0);
        assert_eq!(replay_input(&replay, &mut index, &mut held, 10).move_x, 1.0);
    }
}
