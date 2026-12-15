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
mod captions;
mod draw;
mod editor_ui;
mod lighting;
mod settings;

use macroquad::prelude::*;
use sky_sim::level::{levels_dir, Level, LevelManifest, Point};
use sky_sim::{InputFrame, LevelEditor, Replay, Sim, Weapon, DEFAULT_DT, DEFAULT_TICK_RATE};
use std::time::Instant;

use crate::camera::{Camera, Limits};
use crate::captions::Captions;
use crate::draw::{OverlayKind, SceneFlags, ScreenState};
use crate::settings::Settings;

fn window_conf() -> Conf {
    let mut conf = Conf {
        window_title: "Sky Hopper — Rust (M3)".to_owned(),
        window_width: 1280,
        window_height: 720,
        high_dpi: false,
        fullscreen: false,
        sample_count: 4,
        window_resizable: true,
        ..Default::default()
    };
    if std::env::var_os("SKY_VIEW_NO_VSYNC").is_some() {
        conf.platform.swap_interval = Some(0);
    }
    conf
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

    let manifest = LevelManifest::from_default()
        .map_err(|error| format!("failed to load level manifest: {error}"))?;
    manifest
        .validate()
        .map_err(|error| format!("invalid level manifest: {error}"))?;
    let selected_file = args
        .level
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or_default();
    let mut menu_selected = manifest
        .levels
        .iter()
        .position(|entry| entry.file == selected_file)
        .unwrap_or(0)
        .min(manifest.levels.len().saturating_sub(1));

    let mut settings = Settings::load();
    set_fullscreen(settings.fullscreen);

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
    let gameplay_zoom = args.zoom * ui_scale;
    let mut camera = Camera::new(
        gameplay_zoom,
        viewport,
        Limits::from_bounds(level.world.bounds),
    );
    camera.snap_to(sim_world(sim.player().pos));

    let mut flags = SceneFlags {
        torch: true,
        vision: args.show_vision && settings.vision,
        memory: args.show_memory && settings.memory,
        seen_grid: args.show_seen_grid,
        glows: settings.glows(),
        vignette: settings.vignette(),
        contact_shadows: settings.contact_shadows(),
        dynamic_lights: settings.dynamic_lights(),
    };
    let mut lighting = lighting::Lighting::new(&level, sim.static_world());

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
        let mut screenshot_captions = Captions::new();
        if !sim.goblins().is_talking() {
            screenshot_captions.level_hint(level_hint(&manifest, &args.level, &level));
        }
        screenshot_captions.update(ticks_done as f32 / DEFAULT_TICK_RATE as f32);
        draw::draw_frame(&level, &sim, &camera, &flags, hud, &mut lighting);
        captions::draw(&screenshot_captions, &camera);
        match args.overlay {
            args::OverlayMode::None => draw::draw_overlay(OverlayKind::None, &sim, &camera),
            args::OverlayMode::Menu => {
                draw::draw_level_menu(&manifest.levels, menu_selected, &camera)
            }
            args::OverlayMode::Win => draw::draw_overlay(OverlayKind::Win, &sim, &camera),
            args::OverlayMode::Settings => draw::draw_settings(&settings, 0, &camera),
        }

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

    let mut sfx = if args.audio && args.bench_frames == 0 {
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
    let mut editor: Option<editor_ui::EditorUi> = None;
    let mut caption_queue = Captions::new();

    let mut bench_left = args.bench_frames as i32;
    if bench_left > 0 {
        screen = ScreenState::Playing;
    }
    if screen == ScreenState::Playing {
        caption_queue.level_hint(level_hint(&manifest, &args.level, &level));
    }
    let mut bench_sim: Vec<f32> = Vec::new();
    let mut bench_draw: Vec<f32> = Vec::new();
    let mut bench_present: Vec<f32> = Vec::new();
    const SETTINGS_ROWS: usize = 6;
    let mut settings_row = 0usize;

    loop {
        let frame_started = Instant::now();
        camera.viewport = vec2(screen_width(), screen_height());
        camera.center = camera.clamped_center(camera.center);

        if is_key_pressed(KeyCode::Escape) {
            match screen {
                ScreenState::Menu => break,
                ScreenState::Settings => {
                    screen = ScreenState::Menu;
                }
                ScreenState::Editor => {
                    camera.limits = Limits::from_bounds(level.world.bounds);
                    camera.zoom = gameplay_zoom;
                    camera.snap_to(sim_world(sim.player().pos));
                    caption_queue.clear();
                    screen = ScreenState::Menu;
                }
                ScreenState::Playing => {
                    caption_queue.clear();
                    screen = ScreenState::Menu;
                    accumulator = 0.0;
                }
            }
        }

        if screen == ScreenState::Menu {
            let count = manifest.levels.len();
            if count > 0 {
                const PAGE: usize = 5;
                if is_key_pressed(KeyCode::Up) || is_key_pressed(KeyCode::W) {
                    menu_selected = (menu_selected + count - 1) % count;
                } else if is_key_pressed(KeyCode::Down) {
                    menu_selected = (menu_selected + 1) % count;
                } else if is_key_pressed(KeyCode::PageUp) {
                    menu_selected = menu_selected.saturating_sub(PAGE);
                } else if is_key_pressed(KeyCode::PageDown) {
                    menu_selected = (menu_selected + PAGE).min(count - 1);
                } else if is_key_pressed(KeyCode::Home) {
                    menu_selected = 0;
                } else if is_key_pressed(KeyCode::End) {
                    menu_selected = count - 1;
                }
                let (_, wheel_y) = mouse_wheel();
                if wheel_y > 0.0 {
                    menu_selected = (menu_selected + count - 1) % count;
                } else if wheel_y < 0.0 {
                    menu_selected = (menu_selected + 1) % count;
                }
            }
            if is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::Space) {
                if let Some(entry) = manifest.levels.get(menu_selected) {
                    let path = entry.path(&levels_dir());
                    apply_level(&mut level, &mut sim, &mut lighting, &path)?;
                    caption_queue.clear();
                    caption_queue.level_hint(level_hint(&manifest, &path, &level));
                    camera.limits = Limits::from_bounds(level.world.bounds);
                    camera.zoom = gameplay_zoom;
                    camera.snap_to(sim_world(sim.player().pos));
                    ticks_done = 0;
                    replay_index = 0;
                    held_input = InputFrame::default();
                    active_weapon = Weapon::None;
                    if let Some(sfx) = &mut sfx {
                        sfx.reset(&sim);
                    }
                    screen = ScreenState::Playing;
                    accumulator = 0.0;
                }
            }
            if is_key_pressed(KeyCode::E) {
                if let Some(entry) = manifest.levels.get(menu_selected) {
                    let path = entry.path(&levels_dir());
                    match LevelEditor::load(&path) {
                        Ok(model) => {
                            let bounds = model.level.world.bounds;
                            camera.limits = Limits::from_bounds(bounds);
                            let span_x = (bounds.max.x - bounds.min.x).max(1.0);
                            let span_y = (bounds.max.y - bounds.min.y).max(1.0);
                            camera.zoom = (camera.viewport.x / span_x)
                                .min(camera.viewport.y / span_y)
                                .max(0.05)
                                * 0.85;
                            camera.center = camera.clamped_center(vec2(
                                (bounds.min.x + bounds.max.x) * 0.5,
                                (bounds.min.y + bounds.max.y) * 0.5,
                            ));
                            editor = Some(editor_ui::EditorUi::new(model));
                            screen = ScreenState::Editor;
                        }
                        Err(error) => {
                            eprintln!(
                                "sky-view: failed to open editor {}: {error}",
                                path.display()
                            );
                        }
                    }
                }
            }
            if is_key_pressed(KeyCode::S) {
                screen = ScreenState::Settings;
                settings_row = 0;
            }
            draw::draw_frame(&level, &sim, &camera, &flags, false, &mut lighting);
            draw::draw_level_menu(&manifest.levels, menu_selected, &camera);
            next_frame().await;
            apply_frame_cap(frame_started, settings.fps_cap.limit());
            continue;
        }

        if screen == ScreenState::Settings {
            let mut changed = false;
            if is_key_pressed(KeyCode::Up) || is_key_pressed(KeyCode::W) {
                settings_row = (settings_row + SETTINGS_ROWS - 1) % SETTINGS_ROWS;
            } else if is_key_pressed(KeyCode::Down) || is_key_pressed(KeyCode::S) {
                settings_row = (settings_row + 1) % SETTINGS_ROWS;
            } else if is_key_pressed(KeyCode::Left) || is_key_pressed(KeyCode::A) {
                changed = change_setting(&mut settings, settings_row, -1);
            } else if is_key_pressed(KeyCode::Right) || is_key_pressed(KeyCode::D) {
                changed = change_setting(&mut settings, settings_row, 1);
            } else if is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::Space) {
                if settings_row + 1 == SETTINGS_ROWS {
                    screen = ScreenState::Menu;
                } else {
                    changed = change_setting(&mut settings, settings_row, 1);
                }
            }

            if changed {
                apply_settings(&settings, &mut flags, &mut camera);
                settings.save();
            }

            draw::draw_frame(&level, &sim, &camera, &flags, false, &mut lighting);
            draw::draw_settings(&settings, settings_row, &camera);
            next_frame().await;
            apply_frame_cap(frame_started, settings.fps_cap.limit());
            continue;
        }

        if screen == ScreenState::Editor {
            let command = match editor.as_mut() {
                Some(ui) => ui.update(&mut camera),
                None => {
                    screen = ScreenState::Menu;
                    editor_ui::EditorCommand::None
                }
            };

            match command {
                editor_ui::EditorCommand::Save => {
                    if let Some(ui) = editor.as_mut() {
                        match ui.editor.save() {
                            Ok(()) => ui.status = format!("Saved: {}", ui.editor.path.display()),
                            Err(error) => ui.status = format!("Save failed: {error}"),
                        }
                    }
                }
                editor_ui::EditorCommand::Play => {
                    if let Some(new_level) = editor.as_ref().map(|ui| ui.editor.level.clone()) {
                        match new_level.validate() {
                            Ok(()) => {
                                let mut new_sim = Sim::new(&new_level, DEFAULT_DT);
                                new_sim.step();
                                lighting =
                                    lighting::Lighting::new(&new_level, new_sim.static_world());
                                level = new_level;
                                sim = new_sim;
                                let hint = editor
                                    .as_ref()
                                    .map(|ui| level_hint(&manifest, &ui.editor.path, &level));
                                caption_queue.clear();
                                if let Some(hint) = hint {
                                    caption_queue.level_hint(hint);
                                }
                                camera.limits = Limits::from_bounds(level.world.bounds);
                                camera.zoom = gameplay_zoom;
                                camera.snap_to(sim_world(sim.player().pos));
                                ticks_done = 0;
                                replay_index = 0;
                                held_input = InputFrame::default();
                                active_weapon = Weapon::None;
                                if let Some(sfx) = &mut sfx {
                                    sfx.reset(&sim);
                                }
                                screen = ScreenState::Playing;
                                accumulator = 0.0;
                            }
                            Err(error) => {
                                if let Some(ui) = editor.as_mut() {
                                    ui.status = format!("Invalid level: {error}");
                                }
                            }
                        }
                    }
                }
                editor_ui::EditorCommand::Menu => {
                    camera.limits = Limits::from_bounds(level.world.bounds);
                    camera.zoom = gameplay_zoom;
                    camera.snap_to(sim_world(sim.player().pos));
                    caption_queue.clear();
                    screen = ScreenState::Menu;
                }
                editor_ui::EditorCommand::None => {}
            }

            if let Some(ui) = &editor {
                editor_ui::draw(ui, &camera);
            }
            next_frame().await;
            apply_frame_cap(frame_started, settings.fps_cap.limit());
            continue;
        }

        if is_key_pressed(KeyCode::R) {
            sim = Sim::new(&level, DEFAULT_DT);
            sim.step();
            ticks_done = 0;
            replay_index = 0;
            held_input = InputFrame::default();
            active_weapon = Weapon::None;
            caption_queue.clear();
            if let Some(sfx) = &mut sfx {
                sfx.reset(&sim);
            }
            camera.snap_to(sim_world(sim.player().pos));
        }
        if is_key_pressed(KeyCode::T) {
            flags.torch = !flags.torch;
        }
        if is_key_pressed(KeyCode::F) {
            flags.vision = !flags.vision;
            settings.vision = flags.vision;
            settings.save();
        }
        if is_key_pressed(KeyCode::M) {
            flags.memory = !flags.memory;
            settings.memory = flags.memory;
            settings.save();
        }
        if is_key_pressed(KeyCode::F11) {
            settings.fullscreen = !settings.fullscreen;
            apply_settings(&settings, &mut flags, &mut camera);
            settings.save();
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
        caption_queue.update(frame_dt);
        accumulator += frame_dt;
        let mut steps = 0;
        let sim_started = Instant::now();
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
        let sim_ms = sim_started.elapsed().as_secs_f32() * 1000.0;

        if let Some(sfx) = &mut sfx {
            sfx.update(&sim);
        }
        if sim.goblins().is_talking() {
            caption_queue.clear();
        }
        camera.follow(sim_world(sim.player().pos), frame_dt, 7.0);

        let draw_started = Instant::now();
        draw::draw_frame(&level, &sim, &camera, &flags, hud, &mut lighting);
        captions::draw(&caption_queue, &camera);
        let overlay = if sim.gameplay().goal_reached {
            OverlayKind::Win
        } else {
            OverlayKind::None
        };
        draw::draw_overlay(overlay, &sim, &camera);
        let draw_ms = draw_started.elapsed().as_secs_f32() * 1000.0;

        let present_started = Instant::now();
        let bench_frame = bench_left > 0;
        next_frame().await;
        let present_ms = present_started.elapsed().as_secs_f32() * 1000.0;

        if bench_left > 0 {
            bench_sim.push(sim_ms);
            bench_draw.push(draw_ms);
            bench_present.push(present_ms);
            bench_left -= 1;
            if bench_left == 0 {
                print_bench("sim", &bench_sim);
                print_bench("draw", &bench_draw);
                print_bench("present", &bench_present);
                break;
            }
        }

        if !bench_frame {
            apply_frame_cap(frame_started, settings.fps_cap.limit());
        }
    }

    Ok(())
}

/// Purpose text for the bottom HUD caption, taken from the shared manifest.
fn level_hint(manifest: &LevelManifest, path: &std::path::Path, level: &Level) -> String {
    let file = path
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or_default();
    manifest
        .levels
        .iter()
        .find(|entry| entry.file == file)
        .map(|entry| entry.display_subtitle().to_string())
        .unwrap_or_else(|| level.name.clone())
}

/// Replace the running level with the selected shared JSON file.
fn apply_level(
    level: &mut Level,
    sim: &mut Sim,
    lighting: &mut lighting::Lighting,
    path: &std::path::Path,
) -> Result<(), String> {
    let new_level = Level::from_path(path)
        .map_err(|error| format!("failed to load {}: {error}", path.display()))?;
    new_level
        .validate()
        .map_err(|error| format!("invalid level {}: {error}", path.display()))?;

    let mut new_sim = Sim::new(&new_level, DEFAULT_DT);
    new_sim.step();
    *lighting = lighting::Lighting::new(&new_level, new_sim.static_world());
    *level = new_level;
    *sim = new_sim;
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
    let interact = is_key_pressed(KeyCode::Q) || is_key_pressed(KeyCode::Enter);
    let steal = is_key_pressed(KeyCode::X);

    let (mouse_x, mouse_y) = mouse_position();
    let aim = camera.screen_to_world(vec2(mouse_x, mouse_y));

    InputFrame {
        move_x,
        jump,
        aim: Some(Point::new(aim.x, aim.y)),
        shoot,
        interact,
        steal,
        weapon,
    }
}

fn change_setting(settings: &mut Settings, row: usize, delta: i32) -> bool {
    match row {
        0 => settings.fps_cap = settings.fps_cap.cycle(delta),
        1 => settings.quality = settings.quality.cycle(delta),
        2 => settings.vision = !settings.vision,
        3 => settings.memory = !settings.memory,
        4 => settings.fullscreen = !settings.fullscreen,
        _ => return false,
    }
    true
}

fn apply_settings(settings: &Settings, flags: &mut SceneFlags, camera: &mut Camera) {
    flags.vision = settings.vision;
    flags.memory = settings.memory;
    flags.glows = settings.glows();
    flags.vignette = settings.vignette();
    flags.contact_shadows = settings.contact_shadows();
    flags.dynamic_lights = settings.dynamic_lights();
    set_fullscreen(settings.fullscreen);
    camera.viewport = vec2(screen_width(), screen_height());
    camera.center = camera.clamped_center(camera.center);
}

fn apply_frame_cap(started: Instant, cap: Option<u32>) {
    let Some(cap) = cap else {
        return;
    };
    let target = std::time::Duration::from_secs_f32(1.0 / cap as f32);
    let elapsed = started.elapsed();
    if elapsed < target {
        std::thread::sleep(target - elapsed);
    }
}

fn sim_world(point: sky_sim::Vec2) -> Vec2 {
    vec2(point.x, point.y)
}

fn print_bench(name: &str, values: &[f32]) {
    if values.is_empty() {
        return;
    }
    let mut sorted = values.to_vec();
    sorted.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    let mean = sorted.iter().sum::<f32>() / sorted.len() as f32;
    let p50 = sorted[sorted.len() / 2];
    let p95 = sorted[((sorted.len() as f32 * 0.95) as usize).min(sorted.len() - 1)];
    let max = *sorted.last().unwrap();
    println!("[bench] {name}: mean={mean:.3} ms p50={p50:.3} p95={p95:.3} max={max:.3}");
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::settings::{FpsCap, Quality};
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

    #[test]
    fn settings_rows_change_values() {
        let mut settings = Settings::default();
        assert!(change_setting(&mut settings, 0, 1));
        assert_eq!(settings.fps_cap, FpsCap::Fps90);
        assert!(change_setting(&mut settings, 1, -1));
        assert_eq!(settings.quality, Quality::Medium);
        assert!(change_setting(&mut settings, 2, 1));
        assert!(!settings.vision);
        assert!(change_setting(&mut settings, 3, 1));
        assert!(!settings.memory);
        assert!(change_setting(&mut settings, 4, 1));
        assert!(settings.fullscreen);
        assert!(!change_setting(&mut settings, 5, 1));
    }

    #[test]
    fn frame_cap_waits_for_the_remaining_frame() {
        let started = Instant::now();
        apply_frame_cap(started, Some(60));
        assert!(started.elapsed() >= std::time::Duration::from_millis(12));
    }
}
