//! Macroquad rendering for the Rust simulation.
//!
//! This is the first M3 slice: a night sky, the level geometry from
//! `levels/level1.json`, the player, the FOV overlay and optional fog-memory
//! debug layers. Lighting is approximated with flat colours; the goal is to
//! make the shape of the world and the vision cone comparable with Godot.

use macroquad::prelude::*;
use sky_sim::level::{Entity, LevelEntry};
use sky_sim::{Goblin, ItemKind, Level, Sim, SpiderState, FIREBALL_EXPLOSION_RADIUS};

use crate::camera::Camera;
use crate::lighting::Lighting;
use crate::settings::Settings;

const UI_TEXT: Color = Color::new(0.85, 0.92, 1.0, 0.85);
const UI_DIM: Color = Color::new(0.65, 0.75, 0.9, 0.55);
const PLATFORM_BODY: Color = Color::new(0.2, 0.255, 0.361, 1.0);
const PLATFORM_TOP: Color = Color::new(0.482, 0.847, 0.561, 1.0);
const WALL_BODY: Color = Color::new(0.12, 0.13, 0.16, 1.0);
const WALL_LIGHT: Color = Color::new(0.25, 0.28, 0.33, 1.0);
const COIN_BODY: Color = Color::new(1.0, 0.792, 0.322, 1.0);
const COIN_SHINE: Color = Color::new(1.0, 0.941, 0.722, 1.0);
const SPIKE_COLOR: Color = Color::new(1.0, 0.365, 0.451, 1.0);
const GOAL_POLE: Color = Color::new(0.859, 0.914, 0.961, 1.0);
const GOAL_FLAG: Color = Color::new(1.0, 0.459, 0.4, 1.0);
const PLAYER_BODY: Color = Color::new(0.56, 0.91, 1.0, 1.0);
const PLAYER_VISOR: Color = Color::new(0.043, 0.106, 0.169, 1.0);
const PLAYER_SCARF: Color = Color::new(1.0, 0.459, 0.4, 1.0);
const PLAYER_SCARF_DARK: Color = Color::new(0.878, 0.353, 0.31, 1.0);
const SPIDER_BODY: Color = Color::new(0.165, 0.129, 0.18, 1.0);
const SPIDER_EYE: Color = Color::new(1.0, 0.365, 0.451, 1.0);
const GOBLIN_SKIN: Color = Color::new(0.42, 0.67, 0.32, 1.0);
const GOBLIN_SKIN_DARK: Color = Color::new(0.26, 0.44, 0.21, 1.0);
const GOBLIN_LEATHER: Color = Color::new(0.36, 0.24, 0.14, 1.0);
const GOBLIN_EYE: Color = Color::new(1.0, 0.84, 0.32, 1.0);

/// Visibility halo radius from `Vision.get_self_radius()`: 520 * 0.06.
const SELF_RADIUS: f32 = 31.2;
const TORCH_COLOR: Color = Color::new(1.0, 0.78, 0.52, 1.0);
const MOON_RADIUS: f32 = 36.0;
/// Clouds cross the sky in design pixels per second.
const CLOUD_DRIFT: f32 = 26.0;
/// How much a fully cloud-covered moon dims the ambient scene.
const MOON_COVER_DARKNESS: f32 = 0.95;
/// Number of level rows that fit in the menu without overflowing 720px.
const MENU_MAX_VISIBLE_ROWS: usize = 6;
const MENU_ROW_HEIGHT: f32 = 76.0;

pub struct SceneFlags {
    pub torch: bool,
    pub vision: bool,
    pub memory: bool,
    pub seen_grid: bool,
    pub glows: bool,
    pub vignette: bool,
    pub contact_shadows: bool,
    pub dynamic_lights: bool,
}

/// Which full-screen UI layer to draw on top of the world.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScreenState {
    Menu,
    Settings,
    Editor,
    Playing,
}

/// Overlays that can be captured by `--screenshot --overlay`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OverlayKind {
    None,
    Win,
}

pub fn draw_frame(
    level: &Level,
    sim: &Sim,
    camera: &Camera,
    flags: &SceneFlags,
    hud: bool,
    lighting: &mut Lighting,
) {
    let time = sim.elapsed() as f32;
    let puffs = cloud_puffs(camera, screen_width(), time);
    let occlusion = moon_occlusion(camera, &puffs);
    let moon_light = moon_light_factor(occlusion);
    draw_sky(camera, moon_light);
    draw_moon(level, camera, sim, moon_light);
    let player = sim.player();
    let player_pos = vec2(player.pos.x, player.pos.y);
    if player.alive && !in_cave(level, player_pos) {
        draw_clouds(&puffs);
    }

    lighting.begin_world(sim, camera, flags.dynamic_lights, flags.torch, moon_light);
    draw_world(level, sim, camera);
    lighting.end_world();

    if flags.contact_shadows {
        draw_contact_shadows(level, sim, camera);
    }

    // Drips are presentation-only water; draw them unshaded so they stay
    // visible in the dark cave. The FOV overlay still hides them outside the
    // vision cone.
    draw_drips(sim, camera);
    if flags.glows {
        lighting.draw_glows(camera);
    }

    // Everything that belongs to the world—including the player, weapons and
    // their projectiles—is drawn before the screen-space FOV mask, so nothing
    // remains visible outside the vision cone. Memory is the only layer above
    // it by design (remembered silhouettes stay visible in the dark).
    draw_player(sim, camera, flags.torch);
    draw_weapons(sim, camera);
    if flags.vision {
        lighting.draw_fog(sim, camera);
        draw_self_halo(sim, camera, lighting);
    }
    if flags.memory {
        draw_memory(sim, camera);
    }
    if flags.vignette {
        lighting.draw_vignette();
    }
    if flags.seen_grid {
        draw_seen_grid(sim, camera);
    }
    if hud {
        draw_hud(sim, camera, flags);
        draw_inventory_hud(sim, camera);
    }
    draw_steal_prompt(sim, camera);
    draw_goblin_dialogue(sim, camera);

    if !sim.player().alive {
        draw_rectangle(
            0.0,
            0.0,
            screen_width(),
            screen_height(),
            Color::new(0.02, 0.031, 0.059, 0.55),
        );
    }
}

/// Start menu and win screen, mirroring `scenes/menu.tscn` and `WinPanel`
/// from `scenes/main.tscn`.
pub fn draw_overlay(kind: OverlayKind, sim: &Sim, camera: &Camera) {
    match kind {
        OverlayKind::None => {}
        OverlayKind::Win => draw_win(sim, camera),
    }
}

/// Shared level list: every level gets a Play row and a visible
/// "Редактировать" badge next to it. Lists longer than the panel scroll so the
/// selected entry always stays visible.
pub fn draw_level_menu(entries: &[LevelEntry], selected: usize, camera: &Camera) {
    let ui = camera.ui_scale();
    draw_rectangle(
        0.0,
        0.0,
        screen_width(),
        screen_height(),
        Color::new(0.02, 0.031, 0.059, 0.62),
    );

    let selected = if entries.is_empty() {
        0
    } else {
        selected.min(entries.len() - 1)
    };
    let (start, end) = menu_window(selected, entries.len(), MENU_MAX_VISIBLE_ROWS);
    let visible_rows = (end - start).max(1) as f32;
    let panel_width = 720.0;
    let panel_height = 250.0 + visible_rows * MENU_ROW_HEIGHT;
    let py = draw_panel(ui, panel_width, panel_height);
    let mut y = py + 54.0 * ui;
    draw_centered("SKY HOPPER", y, 52.0 * ui, Color::new(1.0, 0.459, 0.4, 1.0));
    y += 38.0 * ui;
    let counter = if entries.is_empty() {
        "0 / 0".to_string()
    } else {
        format!("{} / {}", selected + 1, entries.len())
    };
    draw_centered(
        &format!("Choose a level   {counter}"),
        y,
        20.0 * ui,
        UI_TEXT,
    );
    y += 42.0 * ui;
    let rows_top = y;

    for (index, entry) in entries[start..end].iter().enumerate() {
        let index = start + index;
        let is_selected = index == selected;
        let prefix = if is_selected { "> " } else { "  " };
        let color = if is_selected {
            Color::new(1.0, 0.792, 0.6, 1.0)
        } else {
            UI_TEXT
        };
        draw_centered(
            &format!("{prefix}{}", entry.display_title()),
            y,
            24.0 * ui,
            color,
        );
        y += 27.0 * ui;
        draw_centered("[ Edit ]", y, 16.0 * ui, UI_DIM);
        y += 24.0 * ui;
        draw_centered(entry.display_subtitle(), y, 14.0 * ui, UI_DIM);
        y += 25.0 * ui;
    }

    if entries.len() > MENU_MAX_VISIBLE_ROWS {
        let track_x = (screen_width() - panel_width * ui) * 0.5 + (panel_width - 18.0) * ui;
        let track_y = rows_top;
        let track_height = visible_rows * MENU_ROW_HEIGHT * ui - 12.0 * ui;
        draw_rectangle(
            track_x,
            track_y,
            4.0 * ui,
            track_height,
            Color::new(0.65, 0.75, 0.9, 0.16),
        );
        let (thumb_y, thumb_height) =
            menu_scroll_thumb(start, end - start, entries.len(), track_y, track_height);
        draw_rectangle(
            track_x - ui,
            thumb_y,
            6.0 * ui,
            thumb_height,
            Color::new(1.0, 0.792, 0.6, 0.85),
        );
    }

    y += 8.0 * ui;
    draw_centered(
        "Up/Down select   PgUp/PgDn fast   Enter play   E edit   S settings   Esc quit",
        y,
        16.0 * ui,
        Color::new(0.741, 0.851, 0.949, 0.8),
    );
}

/// Visible slice `(start, end)` of the level list for the current selection.
fn menu_window(selected: usize, total: usize, max_visible: usize) -> (usize, usize) {
    if total == 0 || max_visible == 0 {
        return (0, 0);
    }
    let visible = total.min(max_visible);
    let selected = selected.min(total - 1);
    if total <= visible {
        return (0, total);
    }
    let start = selected.saturating_sub(visible / 2).min(total - visible);
    (start, start + visible)
}

/// Scrollbar thumb position and length for a windowed list.
fn menu_scroll_thumb(
    start: usize,
    visible: usize,
    total: usize,
    track_y: f32,
    track_height: f32,
) -> (f32, f32) {
    if total <= visible || visible == 0 || total == 0 {
        return (track_y, track_height);
    }
    let thumb_height = (track_height * visible as f32 / total as f32).max(16.0);
    let max_start = (total - visible) as f32;
    let progress = (start as f32 / max_start).clamp(0.0, 1.0);
    (
        track_y + (track_height - thumb_height) * progress,
        thumb_height,
    )
}

pub fn draw_settings(settings: &Settings, selected: usize, camera: &Camera) {
    let ui = camera.ui_scale();
    draw_rectangle(
        0.0,
        0.0,
        screen_width(),
        screen_height(),
        Color::new(0.02, 0.031, 0.059, 0.72),
    );

    let py = draw_panel(ui, 620.0, 470.0);
    let mut y = py + 56.0 * ui;
    draw_centered("SETTINGS", y, 44.0 * ui, Color::new(1.0, 0.459, 0.4, 1.0));
    y += 52.0 * ui;

    let rows = [
        format!("Frame rate: < {} >", settings.fps_cap.label()),
        format!("Quality: < {} >", settings.quality.label()),
        format!("Vision cone: < {} >", on_off(settings.vision)),
        format!("Fog memory: < {} >", on_off(settings.memory)),
        format!("Fullscreen: < {} >", on_off(settings.fullscreen)),
        "Back".to_string(),
    ];

    for (index, row) in rows.iter().enumerate() {
        let selected_row = index == selected;
        let prefix = if selected_row { "> " } else { "  " };
        let color = if selected_row {
            Color::new(1.0, 0.792, 0.6, 1.0)
        } else {
            UI_TEXT
        };
        let size = if selected_row { 23.0 } else { 21.0 } * ui;
        draw_centered(&format!("{prefix}{row}"), y, size, color);
        y += 38.0 * ui;
    }

    y += 12.0 * ui;
    draw_centered(
        "Up/Down select   Left/Right change   Esc back",
        y,
        17.0 * ui,
        UI_DIM,
    );
}

fn draw_win(sim: &Sim, camera: &Camera) {
    let ui = camera.ui_scale();
    draw_rectangle(
        0.0,
        0.0,
        screen_width(),
        screen_height(),
        Color::new(0.02, 0.043, 0.078, 0.72),
    );

    let py = draw_panel(ui, 460.0, 330.0);
    let mut y = py + 60.0 * ui;
    let gameplay = sim.gameplay();

    draw_centered(
        "LEVEL COMPLETE!",
        y,
        44.0 * ui,
        Color::new(1.0, 0.459, 0.4, 1.0),
    );
    y += 56.0 * ui;
    draw_centered(
        &format!("Coins: {} / {}", gameplay.coins_taken, gameplay.coins_total),
        y,
        24.0 * ui,
        Color::new(0.859, 0.918, 1.0, 1.0),
    );
    y += 34.0 * ui;
    draw_centered(
        &format!("Deaths: {}", gameplay.deaths),
        y,
        24.0 * ui,
        Color::new(0.859, 0.918, 1.0, 1.0),
    );
    y += 50.0 * ui;
    draw_centered(
        "R - play again",
        y,
        22.0 * ui,
        Color::new(1.0, 0.792, 0.6, 1.0),
    );
    y += 32.0 * ui;
    draw_centered(
        "Esc - menu",
        y,
        20.0 * ui,
        Color::new(0.741, 0.851, 0.949, 0.7),
    );
}

fn draw_panel(ui: f32, width: f32, height: f32) -> f32 {
    let panel_width = width * ui;
    let panel_height = height * ui;
    let x = (screen_width() - panel_width) * 0.5;
    let y = (screen_height() - panel_height) * 0.5;
    draw_rectangle(
        x,
        y,
        panel_width,
        panel_height,
        Color::new(0.035, 0.071, 0.114, 0.94),
    );
    draw_rectangle_lines(
        x,
        y,
        panel_width,
        panel_height,
        1.0 * ui,
        Color::new(0.831, 0.902, 1.0, 0.14),
    );
    y
}

fn draw_centered(text: &str, y: f32, size: f32, color: Color) {
    let dimensions = measure_text(text, None, size as u16, 1.0);
    draw_text(
        text,
        (screen_width() - dimensions.width) * 0.5,
        y,
        size,
        color,
    );
}

// ---------------------------------------------------------------------------
// Background

fn draw_sky(camera: &Camera, moon_light: f32) {
    let width = screen_width();
    let height = screen_height();
    let top = dim(Color::new(0.031, 0.055, 0.11, 1.0), moon_light);
    let bottom = dim(Color::new(0.251, 0.376, 0.478, 1.0), moon_light);
    let bands = 40;
    for i in 0..bands {
        let t = (i as f32 + 0.5) / bands as f32;
        let color = lerp_color(top, bottom, t.powf(0.75));
        draw_rectangle(
            0.0,
            height * i as f32 / bands as f32 - 1.0,
            width,
            height / bands as f32 + 2.0,
            color,
        );
    }

    let mut rng = Lcg::new(42);
    let ui = camera.ui_scale();
    for _ in 0..70 {
        let x = rng.range(0.0, width);
        let y = rng.range(0.0, height * 0.55);
        let alpha = rng.range(0.12, 0.6) * moon_light;
        let radius = rng.range(0.7, 1.8) * ui;
        draw_circle(x, y, radius, Color::new(0.9, 0.95, 1.0, alpha));
    }

    draw_hills(camera, width, height, moon_light);
}

fn dim(color: Color, factor: f32) -> Color {
    Color::new(
        color.r * factor,
        color.g * factor,
        color.b * factor,
        color.a,
    )
}

fn moon_center(camera: &Camera) -> Vec2 {
    // The old sun used a world-anchored 980 px offset; with the clamped
    // platformer camera that put it off-screen for most of level 1. Keep a
    // gentle parallax, but anchor the moon to the screen so it is actually
    // visible in the night sky.
    let motion = 0.04;
    vec2(
        screen_width() * 0.76 - camera.center.x * motion * camera.zoom,
        screen_height() * 0.20 - camera.center.y * motion * camera.zoom,
    )
}

/// Pale, cool core of the moon. The old parallax disc was a warm sun; the
/// night scene now uses a clearly cold moon instead.
fn moon_color() -> Color {
    Color::new(0.80, 0.88, 1.0, 1.0)
}

fn moon_core_color() -> Color {
    Color::new(0.93, 0.97, 1.0, 1.0)
}

fn in_cave(level: &Level, pos: Vec2) -> bool {
    for entity in &level.entities {
        let Entity::CaveTunnel {
            pos: tunnel,
            width,
            height,
            ..
        } = entity
        else {
            continue;
        };
        let left = tunnel.x - width * 0.5;
        let right = tunnel.x + width * 0.5;
        let top = tunnel.y - height;
        if pos.x >= left && pos.x <= right && pos.y >= top && pos.y <= tunnel.y {
            return true;
        }
    }
    false
}

fn draw_moon(level: &Level, camera: &Camera, sim: &Sim, moon_light: f32) {
    let player = sim.player();
    if !player.alive {
        return;
    }
    if in_cave(level, vec2(player.pos.x, player.pos.y)) {
        return;
    }

    let center = moon_center(camera);
    let ui = camera.ui_scale();
    let halo_alpha = 0.015 * moon_light;
    for i in 0..24 {
        let t = i as f32 / 23.0;
        let radius = (150.0 - 110.0 * t) * ui;
        draw_circle(
            center.x,
            center.y,
            radius,
            Color::new(0.55, 0.7, 1.0, halo_alpha),
        );
    }
    draw_circle(center.x, center.y, MOON_RADIUS * ui, moon_color());
    draw_circle(center.x, center.y, 30.0 * ui, moon_core_color());
}

fn draw_hills(camera: &Camera, width: f32, height: f32, moon_light: f32) {
    let ui = camera.ui_scale();
    let layers = [
        (Color::new(0.165, 0.271, 0.341, 1.0), 0.82, 34.0, 0.0, 0.15),
        (Color::new(0.118, 0.216, 0.282, 1.0), 0.88, 46.0, 1.7, 0.1),
        (Color::new(0.078, 0.149, 0.204, 1.0), 0.94, 58.0, 3.1, 0.06),
    ];

    for (color, base_fraction, amplitude, phase, motion) in layers {
        let base = height * base_fraction;
        let amplitude = amplitude * ui;
        let mut points = Vec::with_capacity(64);
        for i in 0..=48 {
            let x = width * i as f32 / 48.0;
            let world_x = (x - width * 0.5) / camera.zoom + camera.center.x * motion;
            let y = base
                - (world_x * 0.0042 + phase * 1.7).sin() * amplitude
                - (world_x * 0.011 + phase * 0.8).sin() * amplitude * 0.35
                - camera.center.y * motion * camera.zoom * 0.4;
            points.push(vec2(x, y));
        }
        points.push(vec2(width, height));
        points.push(vec2(0.0, height));
        fill_poly(&points, dim(color, moon_light));
    }
}

#[derive(Clone, Copy)]
struct CloudPuff {
    center: Vec2,
    radius: f32,
}

/// Screen-space cloud puffs. They drift with the simulation clock and share
/// the sky's gentle camera parallax.
fn cloud_puffs(camera: &Camera, width: f32, time: f32) -> Vec<CloudPuff> {
    let mut rng = Lcg::new(12);
    let motion = 0.35;
    let ui = camera.ui_scale();
    let mut puffs = Vec::with_capacity(7 * 6);

    for i in 0..7 {
        let base = vec2(
            (-250.0 + i as f32 * 380.0 + rng.range(0.0, 120.0)) * ui
                + camera.center.x * motion * camera.zoom
                + time * CLOUD_DRIFT * ui,
            (100.0 + rng.range(0.0, 160.0)) * ui + camera.center.y * 0.04 * camera.zoom,
        );
        let scale = rng.range(1.8, 3.0) * ui;
        let center = vec2(base.x.rem_euclid(width + 400.0 * ui) - 200.0 * ui, base.y);

        puffs.push(CloudPuff {
            center,
            radius: 34.0 * scale,
        });
        puffs.push(CloudPuff {
            center: center + vec2(32.0, 6.0) * scale,
            radius: 26.0 * scale,
        });
        puffs.push(CloudPuff {
            center: center + vec2(-30.0, 8.0) * scale,
            radius: 22.0 * scale,
        });
        puffs.push(CloudPuff {
            center: center + vec2(4.0, -14.0) * scale,
            radius: 24.0 * scale,
        });
        puffs.push(CloudPuff {
            center: center + vec2(-16.0, -20.0) * scale,
            radius: 22.0 * scale,
        });
        puffs.push(CloudPuff {
            center: center + vec2(20.0, 16.0) * scale,
            radius: 24.0 * scale,
        });
    }

    puffs
}

fn draw_clouds(puffs: &[CloudPuff]) {
    let fade_top = screen_height() * 0.42;
    let fade_bottom = screen_height() * 0.60;
    for puff in puffs {
        let vertical_fade = 1.0 - smoothstep(fade_top, fade_bottom, puff.center.y);
        let fade = vertical_fade;
        if fade <= 0.01 {
            continue;
        }

        let radius = puff.radius;
        // Heavy night clouds: a soft dark rim, a dense body and a faint lit
        // top so they read as volume instead of flat discs.
        draw_circle(
            puff.center.x,
            puff.center.y,
            radius * 1.12,
            Color::new(0.05, 0.075, 0.12, 0.22 * fade),
        );
        draw_circle(
            puff.center.x,
            puff.center.y,
            radius,
            Color::new(0.10, 0.14, 0.20, 0.90 * fade),
        );
        draw_circle(
            puff.center.x - radius * 0.18,
            puff.center.y - radius * 0.26,
            radius * 0.62,
            Color::new(0.20, 0.25, 0.33, 0.20 * fade),
        );
    }
}

fn moon_occlusion(camera: &Camera, puffs: &[CloudPuff]) -> f32 {
    let moon = moon_center(camera);
    let radius = MOON_RADIUS * camera.ui_scale();
    occlusion_at(moon, radius, puffs)
}

fn moon_light_factor(occlusion: f32) -> f32 {
    (1.0 - MOON_COVER_DARKNESS * occlusion.clamp(0.0, 1.0)).clamp(0.0, 1.0)
}

/// Fraction of the moon disc covered by the union of cloud puffs. A small
/// sample grid with soft puff edges keeps the dimming smooth as they drift.
fn occlusion_at(moon: Vec2, radius: f32, puffs: &[CloudPuff]) -> f32 {
    const GRID: i32 = 9;
    let mut covered = 0.0;
    let mut samples = 0.0;

    for iy in 0..GRID {
        for ix in 0..GRID {
            let x = (ix as f32 + 0.5) / GRID as f32 * 2.0 - 1.0;
            let y = (iy as f32 + 0.5) / GRID as f32 * 2.0 - 1.0;
            if x * x + y * y > 1.0 {
                continue;
            }
            let point = moon + vec2(x, y) * radius;
            let cover = puffs
                .iter()
                .map(|puff| puff_coverage(*puff, point))
                .fold(0.0, f32::max);
            covered += cover;
            samples += 1.0;
        }
    }

    if samples <= 0.0 {
        0.0
    } else {
        (covered / samples).clamp(0.0, 1.0)
    }
}

fn puff_coverage(puff: CloudPuff, point: Vec2) -> f32 {
    let distance = (point - puff.center).length();
    let feather = puff.radius * 0.4;
    1.0 - smoothstep(puff.radius - feather, puff.radius, distance)
}

fn smoothstep(edge0: f32, edge1: f32, value: f32) -> f32 {
    let t = ((value - edge0) / (edge1 - edge0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

// ---------------------------------------------------------------------------
// Level geometry

/// Cheap contact shadows: a soft dark ellipse on the surface below each
/// platform or wall. A short downward ray finds the receiver, so floating
/// platforms cast onto the ground instead of leaving a blob in the air.
fn draw_contact_shadows(level: &Level, sim: &Sim, camera: &Camera) {
    let world = sim.static_world();
    for entity in &level.entities {
        let (pos, size) = match entity {
            Entity::Platform { pos, size, .. } | Entity::Wall { pos, size, .. } => (pos, size),
            _ => continue,
        };
        let origin = sky_sim::Vec2::new(pos.x, pos.y + size.y * 0.5 + 1.0);
        let Some(distance) = world.raycast(origin, sky_sim::Vec2::new(0.0, 1.0), 420.0) else {
            continue;
        };
        let center = camera.world_to_screen(vec2(origin.x, origin.y + distance));
        let spread = 1.0 + distance * 0.0025;
        let width = (size.x * 0.55).min(150.0) * camera.zoom * spread;
        let height = (10.0 * camera.zoom * spread).max(3.0);
        for band in 0..3 {
            let t = band as f32 / 2.0;
            draw_ellipse(
                center.x,
                center.y + (1.0 + t * 5.0) * camera.zoom,
                width.max(8.0) * (1.0 - t * 0.25),
                height * (1.0 - t * 0.3),
                0.0,
                Color::new(0.0, 0.0, 0.02, 0.10 * (1.0 - t * 0.5)),
            );
        }
    }
}

fn draw_world(level: &Level, sim: &Sim, camera: &Camera) {
    draw_world_static(level, camera);
    draw_gameplay(sim, camera);
}

fn draw_world_static(level: &Level, camera: &Camera) {
    // Cave backdrops are behind every solid, so they do not depend on JSON
    // entity order.
    for entity in &level.entities {
        if let Entity::CaveTunnel {
            pos, width, height, ..
        } = entity
        {
            draw_cave_tunnel(camera, *pos, *width, *height);
        }
    }

    for entity in &level.entities {
        match entity {
            Entity::Platform { pos, size, .. } => {
                fill_rect_world(
                    camera,
                    sky_sim::Vec2::new(pos.x, pos.y),
                    sky_sim::Vec2::new(size.x, size.y),
                    PLATFORM_BODY,
                );
                let top = size.y.min(6.0);
                fill_rect_world(
                    camera,
                    sky_sim::Vec2::new(pos.x, pos.y - size.y * 0.5 + top * 0.5),
                    sky_sim::Vec2::new(size.x, top),
                    PLATFORM_TOP,
                );
            }
            Entity::Wall { pos, size, .. } => {
                fill_rect_world(
                    camera,
                    sky_sim::Vec2::new(pos.x, pos.y),
                    sky_sim::Vec2::new(size.x, size.y),
                    WALL_BODY,
                );
                let top = size.y.min(8.0);
                fill_rect_world(
                    camera,
                    sky_sim::Vec2::new(pos.x, pos.y - size.y * 0.5 + top * 0.5),
                    sky_sim::Vec2::new(size.x, top),
                    WALL_LIGHT,
                );
            }
            Entity::House {
                pos,
                width,
                height,
                wall_thickness,
                door_height,
                ..
            } => draw_house(camera, *pos, *width, *height, *wall_thickness, *door_height),
            Entity::Cave {
                pos,
                width,
                height,
                wall_thickness,
                entrance_height,
                ..
            } => draw_cave(
                camera,
                *pos,
                *width,
                *height,
                *wall_thickness,
                *entrance_height,
            ),
            // Coins, spiders, goblins and drips are dynamic, drawn from simulation state.
            Entity::Coin { .. }
            | Entity::Spider { .. }
            | Entity::Goblin { .. }
            | Entity::CaveTunnel { .. }
            | Entity::Drip { .. }
            | Entity::KillZone { .. } => {}
            Entity::Spike { pos, .. } => draw_spike(camera, *pos),
            Entity::Goal { pos, .. } => draw_goal(camera, *pos),
        }
    }
}

/// Static editor view: the level geometry plus coins, spiders, drips and the
/// player spawn. Dynamic gameplay state is not simulated in the editor.
pub fn draw_editor_world(level: &Level, camera: &Camera) {
    let puffs = cloud_puffs(camera, screen_width(), 0.0);
    draw_sky(camera, 1.0);
    draw_clouds(&puffs);
    draw_world_static(level, camera);

    for entity in &level.entities {
        match entity {
            Entity::Coin { pos, .. } => {
                draw_coin_shape(
                    camera,
                    sky_sim::Vec2::new(pos.x, pos.y),
                    sky_sim::Vec2::new(1.0, 1.0),
                    1.0,
                );
            }
            Entity::Spider { pos, .. } => {
                draw_circle_world(
                    camera,
                    vec2(pos.x, pos.y),
                    12.0,
                    Color::new(0.5, 0.36, 0.55, 1.0),
                );
            }
            Entity::Drip { pos, fall, .. } => {
                let source = vec2(pos.x, pos.y);
                let landing = vec2(pos.x, pos.y + *fall);
                line_world(
                    camera,
                    source,
                    landing,
                    1.0,
                    Color::new(0.55, 0.8, 1.0, 0.6),
                );
                draw_circle_world(camera, source, 3.0, Color::new(0.55, 0.8, 1.0, 0.9));
            }
            Entity::Goblin { pos, has_torch, .. } => {
                let base = vec2(pos.x, pos.y);
                draw_circle_world(camera, base + vec2(0.0, -22.0), 13.0, GOBLIN_SKIN);
                draw_circle_world(camera, base + vec2(0.0, -40.0), 9.0, GOBLIN_SKIN);
                if *has_torch {
                    draw_circle_world(
                        camera,
                        base + vec2(16.0, -34.0),
                        7.0,
                        Color::new(1.0, 0.62, 0.24, 1.0),
                    );
                }
            }
            _ => {}
        }
    }

    let spawn = level.player_spawn;
    let p = vec2(spawn.x, spawn.y);
    draw_circle_world(camera, p, 13.0, Color::new(0.35, 0.95, 1.0, 0.25));
    draw_circle_world(camera, p, 5.0, Color::new(0.35, 0.95, 1.0, 1.0));
}

/// Coins (with bob/fade) and spiders at their simulated positions.
fn draw_gameplay(sim: &Sim, camera: &Camera) {
    let time = sim.elapsed() as f32;
    let dt = sim.dt() as f32;

    for coin in sim.gameplay().coins() {
        if coin.taken {
            if let Some(collected) = coin.collected_tick {
                let age = sim.tick().saturating_sub(collected) as f32 * dt;
                let fade = 0.25;
                if age < fade {
                    let t = age / fade;
                    let center = sky_sim::Vec2::new(coin.pos.x, coin.pos.y - 28.0 * t);
                    let scale = 1.0 + 0.7 * t;
                    draw_coin_shape(camera, center, sky_sim::Vec2::new(scale, scale), 1.0 - t);
                }
            }
            continue;
        }

        let phase = (coin.entity_id as f32 * 0.618_034).fract() * std::f32::consts::TAU;
        let bob = (time * 2.6 + phase).sin() * 3.0;
        let scale_x = 0.25 + 0.75 * (time * 2.2 + phase).cos().abs();
        let center = sky_sim::Vec2::new(coin.pos.x, coin.pos.y + bob);
        draw_coin_shape(camera, center, sky_sim::Vec2::new(scale_x, 1.0), 1.0);
    }

    for spider in sim.gameplay().spiders() {
        if spider.state == SpiderState::Dead {
            continue;
        }
        draw_spider(camera, spider);
    }

    for drop in sim.gameplay().dropped_items() {
        draw_dropped_item(camera, drop, time);
    }

    for goblin in sim.goblins().all() {
        draw_goblin(camera, goblin, time);
    }
}

fn draw_goblin(camera: &Camera, goblin: &Goblin, time: f32) {
    let base = vec2(goblin.pos.x, goblin.pos.y);
    let flip = if goblin.facing >= 0.0 { 1.0 } else { -1.0 };

    let shadow = camera.world_to_screen(base + vec2(0.0, 1.0));
    draw_ellipse(
        shadow.x,
        shadow.y,
        18.0 * camera.zoom,
        5.0 * camera.zoom,
        0.0,
        Color::new(0.0, 0.0, 0.02, 0.22),
    );

    fill_local(camera, base, -9.0, -16.0, -2.0, 0.0, GOBLIN_SKIN_DARK);
    fill_local(camera, base, 2.0, -16.0, 9.0, 0.0, GOBLIN_SKIN_DARK);
    fill_local(camera, base, -12.0, -36.0, 12.0, -14.0, GOBLIN_SKIN);
    fill_local(camera, base, -7.0, -31.0, 7.0, -21.0, GOBLIN_SKIN_DARK);
    fill_local(camera, base, -12.0, -22.0, 12.0, -18.0, GOBLIN_LEATHER);

    let hand = base + vec2(14.0 * flip, -26.0);
    line_world(
        camera,
        base + vec2(6.0 * flip, -33.0),
        hand,
        4.0,
        GOBLIN_SKIN_DARK,
    );

    fill_poly_local(
        camera,
        base,
        &[(-9.0, -48.0), (-24.0, -54.0), (-10.0, -40.0)],
        GOBLIN_SKIN_DARK,
    );
    fill_poly_local(
        camera,
        base,
        &[(9.0, -48.0), (24.0, -54.0), (10.0, -40.0)],
        GOBLIN_SKIN_DARK,
    );
    draw_circle_world(camera, base + vec2(0.0, -44.0), 11.0, GOBLIN_SKIN);
    draw_circle_world(camera, base + vec2(3.0 * flip, -46.0), 2.6, GOBLIN_EYE);
    draw_circle_world(camera, base + vec2(8.0 * flip, -46.0), 2.6, GOBLIN_EYE);

    if goblin.has_torch {
        let torch = hand + vec2(2.0 * flip, -10.0);
        line_world(
            camera,
            hand,
            torch,
            3.0,
            Color::new(0.361, 0.239, 0.145, 1.0),
        );
        let screen = camera.world_to_screen(torch);
        for i in 0..5 {
            let t = i as f32 / 4.0;
            draw_circle(
                screen.x,
                screen.y,
                (26.0 - 4.0 * t) * camera.zoom,
                Color::new(1.0, 0.55, 0.18, 0.035),
            );
        }
        let flicker = (time * 11.0 + goblin.entity_id as f32).sin() * 2.0;
        fill_poly_world(
            camera,
            &[
                torch + vec2(-6.0, 2.0),
                torch + vec2(-2.0, -8.0 - flicker),
                torch + vec2(0.0, -17.0 - flicker),
                torch + vec2(2.0, -8.0 - flicker),
                torch + vec2(6.0, 2.0),
                torch + vec2(0.0, -1.0),
            ],
            Color::new(1.0, 0.58, 0.22, 1.0),
        );
        fill_poly_world(
            camera,
            &[
                torch + vec2(-3.0, 1.0),
                torch + vec2(0.0, -10.0 - flicker),
                torch + vec2(3.0, 1.0),
            ],
            Color::new(1.0, 0.933, 0.6, 1.0),
        );
    }
}

fn draw_drips(sim: &Sim, camera: &Camera) {
    let zoom = camera.zoom;

    for drip in sim.drips().all() {
        let source = vec2(drip.pos.x, drip.pos.y);
        let landing = vec2(source.x, source.y + drip.fall);
        let drop = vec2(source.x, source.y + drip.progress() * drip.fall);

        let source_screen = camera.world_to_screen(source);
        draw_circle(
            source_screen.x,
            source_screen.y,
            (1.5 * zoom).max(1.0),
            Color::new(0.55, 0.78, 1.0, 0.45),
        );

        let drop_screen = camera.world_to_screen(drop);
        let radius = (2.6 * zoom).max(1.0);
        draw_circle(
            drop_screen.x,
            drop_screen.y,
            radius * 2.4,
            Color::new(0.45, 0.72, 1.0, 0.16),
        );
        draw_circle(
            drop_screen.x,
            drop_screen.y,
            radius,
            Color::new(0.68, 0.9, 1.0, 0.95),
        );

        if let Some(landed) = drip.landed_tick {
            let age = sim.tick().saturating_sub(landed) as f32 * sim.dt() as f32;
            let life = 0.45;
            if age < life {
                let t = age / life;
                let landing_screen = camera.world_to_screen(landing);
                draw_circle_lines(
                    landing_screen.x,
                    landing_screen.y,
                    (4.0 + 18.0 * t) * zoom,
                    (1.5 * zoom).max(1.0),
                    Color::new(0.55, 0.8, 1.0, 0.5 * (1.0 - t)),
                );
            }
        }
    }
}

fn draw_house(
    camera: &Camera,
    pos: sky_sim::Point,
    width: f32,
    height: f32,
    thickness: f32,
    door_height: f32,
) {
    let base = vec2(pos.x, pos.y);
    let t = thickness;
    let door = door_height.min(height - 40.0);
    let top = -height;
    let inner_left = -width * 0.5 + t;
    let inner_right = width * 0.5 - t;

    let back = Color::new(0.227, 0.165, 0.129, 1.0);
    let wall = Color::new(0.353, 0.251, 0.188, 1.0);
    let wall_dark = Color::new(0.263, 0.18, 0.133, 1.0);
    let wall_light = Color::new(0.427, 0.314, 0.235, 1.0);
    let trim = Color::new(0.541, 0.392, 0.278, 1.0);
    let roof = Color::new(0.255, 0.165, 0.184, 1.0);
    let roof_light = Color::new(0.341, 0.22, 0.251, 1.0);

    fill_local(camera, base, inner_left, top, inner_right, 0.0, back);
    fill_local(
        camera,
        base,
        -width * 0.5 - t,
        0.0,
        width * 0.5 + t,
        8.0,
        wall_dark,
    );
    fill_local(camera, base, inner_left, -1.0, inner_right, 2.0, back);

    let mut y = top + 24.0;
    while y < -2.0 {
        line_local(
            camera,
            base,
            inner_left,
            y,
            inner_right,
            y,
            2.0,
            Color::new(0.22, 0.15, 0.11, 0.8),
        );
        y += 26.0;
    }
    let mut stud = inner_left + 84.0;
    while stud < inner_right - 8.0 {
        line_local(
            camera,
            base,
            stud,
            top,
            stud,
            -6.0,
            3.0,
            Color::new(0.2, 0.14, 0.1, 0.55),
        );
        stud += 96.0;
    }

    fill_local(
        camera,
        base,
        inner_left,
        -16.0,
        inner_right,
        0.0,
        Color::new(0.17, 0.124, 0.097, 1.0),
    );
    draw_window(camera, base, vec2(width * 0.22, top + 74.0), trim);
    draw_picture(camera, base, vec2(-width * 0.24, top + 70.0), trim);

    fill_local(
        camera,
        base,
        -96.0,
        -8.0,
        96.0,
        0.0,
        Color::new(0.478, 0.231, 0.231, 1.0),
    );
    fill_local(
        camera,
        base,
        -80.0,
        -10.0,
        80.0,
        -6.0,
        Color::new(0.561, 0.286, 0.286, 1.0),
    );

    fill_local(
        camera,
        base,
        -width * 0.5,
        top,
        -width * 0.5 + t,
        top + height - door,
        wall,
    );
    fill_local(
        camera,
        base,
        width * 0.5 - t,
        top,
        width * 0.5,
        top + height - door,
        wall,
    );
    fill_local(
        camera,
        base,
        -width * 0.5 - t,
        top - t,
        width * 0.5 + t,
        top,
        wall,
    );

    fill_local(
        camera,
        base,
        inner_left - 2.0,
        top,
        inner_left,
        top + height - door,
        wall_light,
    );
    fill_local(
        camera,
        base,
        inner_right,
        top,
        inner_right + 2.0,
        top + height - door,
        wall_light,
    );
    fill_local(
        camera,
        base,
        -width * 0.5 - t,
        top - 2.0,
        width * 0.5 + t,
        top,
        wall_light,
    );

    fill_local(
        camera,
        base,
        -width * 0.5,
        -door - 10.0,
        -width * 0.5 + t,
        -door,
        trim,
    );
    fill_local(
        camera,
        base,
        width * 0.5 - t,
        -door - 10.0,
        width * 0.5,
        -door,
        trim,
    );
    fill_local(camera, base, inner_left - 4.0, -door, inner_left, 0.0, trim);
    fill_local(
        camera,
        base,
        inner_right,
        -door,
        inner_right + 4.0,
        0.0,
        trim,
    );

    let half = width * 0.5 + t + 16.0;
    let roof_base = top - t;
    let peak = roof_base - 74.0;
    fill_poly_local(
        camera,
        base,
        &[(-half, roof_base), (0.0, peak), (half, roof_base)],
        roof,
    );
    line_local(camera, base, -half, roof_base, 0.0, peak, 3.0, roof_light);
    line_local(camera, base, half, roof_base, 0.0, peak, 3.0, roof_light);
    fill_local(
        camera,
        base,
        -half,
        roof_base - 3.0,
        half,
        roof_base + 4.0,
        wall_dark,
    );
    fill_local(
        camera,
        base,
        width * 0.26,
        peak + 14.0,
        width * 0.26 + 34.0,
        peak + 74.0,
        wall_dark,
    );
    fill_local(
        camera,
        base,
        width * 0.26 - 4.0,
        peak + 10.0,
        width * 0.26 + 38.0,
        peak + 20.0,
        wall,
    );

    let lantern = vec2(0.0, -height + 70.0);
    line_local(
        camera,
        base,
        0.0,
        -height,
        lantern.x,
        lantern.y - 14.0,
        2.0,
        Color::new(0.35, 0.3, 0.25, 1.0),
    );
    fill_local(
        camera,
        base,
        lantern.x - 8.0,
        lantern.y - 12.0,
        lantern.x + 8.0,
        lantern.y + 10.0,
        Color::new(0.165, 0.129, 0.106, 1.0),
    );
    fill_local(
        camera,
        base,
        lantern.x - 6.0,
        lantern.y - 10.0,
        lantern.x + 6.0,
        lantern.y + 6.0,
        Color::new(1.0, 0.78, 0.42, 0.9),
    );
    fill_poly_local(
        camera,
        base,
        &[
            (lantern.x - 10.0, lantern.y - 12.0),
            (lantern.x, lantern.y - 18.0),
            (lantern.x + 10.0, lantern.y - 12.0),
        ],
        Color::new(0.227, 0.176, 0.141, 1.0),
    );
}

/// Underground cave chamber. The solid floor, walls and stairs are separate
/// platforms; this only paints the rock backdrop and the wet floor.
fn draw_cave_tunnel(camera: &Camera, pos: sky_sim::Point, width: f32, height: f32) {
    let base = vec2(pos.x, pos.y);
    let top = -height;
    let left = -width * 0.5;
    let right = width * 0.5;

    let rock = Color::new(0.075, 0.068, 0.064, 1.0);
    let rock_dark = Color::new(0.045, 0.04, 0.038, 1.0);
    let rock_light = Color::new(0.13, 0.115, 0.105, 1.0);
    let wet = Color::new(0.13, 0.16, 0.19, 1.0);

    fill_local(camera, base, left, top, right, 0.0, rock);

    let mut y = top + 18.0;
    while y < -6.0 {
        let mut x = left;
        while x < right {
            let next = (x + 28.0).min(right);
            let wave0 = (x * 0.045 + y * 0.7).sin() * 4.0;
            let wave1 = (next * 0.045 + y * 0.7).sin() * 4.0;
            line_local(camera, base, x, y + wave0, next, y + wave1, 1.5, rock_dark);
            x = next;
        }
        y += 24.0;
    }

    fill_local(camera, base, left, top, right, top + 8.0, rock_dark);
    fill_local(camera, base, left, -6.0, right, 0.0, rock_light);
    fill_local(camera, base, left, -4.0, right, 0.0, wet);

    for i in 0..9 {
        let ratio = (i as f32 + 0.5) / 9.0;
        let x = left + width * ratio;
        let length = 8.0 + (i as f32 * 7.0) % 18.0;
        fill_poly_local(
            camera,
            base,
            &[
                (x - 6.0, top + 2.0),
                (x, top + length),
                (x + 6.0, top + 2.0),
            ],
            rock_dark,
        );
    }
}

fn draw_cave(
    camera: &Camera,
    pos: sky_sim::Point,
    width: f32,
    height: f32,
    thickness: f32,
    entrance_height: f32,
) {
    let base = vec2(pos.x, pos.y);
    let t = thickness;
    let entrance = entrance_height.min(height - 50.0);
    let top = -height;
    let inner_left = -width * 0.5 + t;
    let inner_right = width * 0.5 - t;

    let rock = Color::new(0.169, 0.153, 0.137, 1.0);
    let rock_dark = Color::new(0.11, 0.098, 0.09, 1.0);
    let rock_light = Color::new(0.231, 0.212, 0.188, 1.0);
    let back = Color::new(0.09, 0.078, 0.075, 1.0);
    let line = Color::new(0.13, 0.11, 0.1, 0.9);
    let crystal = Color::new(0.498, 0.91, 1.0, 1.0);

    fill_local(camera, base, inner_left, top, inner_right, 0.0, back);
    fill_local(camera, base, -width * 0.5, 0.0, width * 0.5, 8.0, rock_dark);
    fill_local(camera, base, inner_left, -1.0, inner_right, 2.0, rock);

    let mut strata_y = top + 24.0;
    while strata_y < -2.0 {
        let mut x = inner_left;
        while x < inner_right {
            let next = (x + 18.0).min(inner_right);
            let y0 = strata_y + (x * 0.05 + strata_y * 0.7).sin() * 3.5;
            let y1 = strata_y + (next * 0.05 + strata_y * 0.7).sin() * 3.5;
            line_local(camera, base, x, y0, next, y1, 2.0, line);
            x = next;
        }
        strata_y += 26.0;
    }

    fill_local(
        camera,
        base,
        -width * 0.5,
        top,
        -width * 0.5 + t,
        top + height - entrance,
        rock,
    );
    fill_local(
        camera,
        base,
        width * 0.5 - t,
        top,
        width * 0.5,
        top + height - entrance,
        rock,
    );
    fill_local(camera, base, -width * 0.5, top - t, width * 0.5, top, rock);

    let dome_left = -width * 0.5 - 30.0;
    let dome_right = width * 0.5 + 30.0;
    let mut dome = Vec::with_capacity(21);
    dome.push((dome_left, top + 2.0));
    for i in 0..=18 {
        let ratio = i as f32 / 18.0;
        let x = dome_left + (dome_right - dome_left) * ratio;
        let hump = (ratio * std::f32::consts::PI).sin() * 52.0;
        let wobble = (i as f32 * 2.3).sin() * 6.0;
        dome.push((x, top - 4.0 - hump + wobble));
    }
    dome.push((dome_right, top + 2.0));
    fill_poly_local(camera, base, &dome, Color::new(0.155, 0.141, 0.126, 1.0));

    line_local(
        camera,
        base,
        -width * 0.16,
        top - 36.0,
        -width * 0.05,
        top - 12.0,
        2.0,
        rock_dark,
    );
    line_local(
        camera,
        base,
        width * 0.2,
        top - 40.0,
        width * 0.1,
        top - 16.0,
        2.0,
        rock_dark,
    );

    for i in 0..4 {
        let y = -entrance + 14.0 + i as f32 * 24.0;
        fill_poly_local(
            camera,
            base,
            &[
                (inner_left, y),
                (inner_left - 9.0, y + 12.0),
                (inner_left, y + 24.0),
            ],
            rock_dark,
        );
        fill_poly_local(
            camera,
            base,
            &[
                (inner_right, y),
                (inner_right + 9.0, y + 12.0),
                (inner_right, y + 24.0),
            ],
            rock_dark,
        );
    }
    line_local(
        camera,
        base,
        inner_left,
        -entrance,
        inner_right,
        -entrance,
        4.0,
        rock_dark,
    );

    let span = inner_right - inner_left - 60.0;
    for i in 0..7 {
        let x = inner_left + 30.0 + span * i as f32 / 6.0;
        let length = 14.0 + (i as f32 * 11.0) % 26.0;
        fill_poly_local(
            camera,
            base,
            &[
                (x - 7.0, top + 2.0),
                (x, top + length),
                (x + 7.0, top + 2.0),
            ],
            Color::new(0.162, 0.148, 0.131, 1.0),
        );
    }
    for i in 0..2 {
        let x = inner_left + 22.0 + i as f32 * 26.0;
        fill_poly_local(
            camera,
            base,
            &[(x - 8.0, 0.0), (x, -22.0 - i as f32 * 8.0), (x + 8.0, 0.0)],
            Color::new(0.185, 0.169, 0.15, 1.0),
        );
    }

    fill_local(
        camera,
        base,
        inner_left - 2.0,
        top,
        inner_left,
        top + height - entrance,
        rock_light,
    );
    fill_local(
        camera,
        base,
        inner_right,
        top,
        inner_right + 2.0,
        top + height - entrance,
        rock_light,
    );

    let crystal_origin = vec2(width * 0.18, 0.0);
    draw_crystal(camera, base, crystal_origin, crystal);
}

fn draw_crystal(camera: &Camera, base: Vec2, origin: Vec2, color: Color) {
    let center = base + origin - vec2(0.0, 14.0);
    for i in 0..4 {
        let t = i as f32 / 3.0;
        draw_circle(
            camera.world_to_screen(center).x,
            camera.world_to_screen(center).y,
            (34.0 - 6.0 * t) * camera.zoom,
            Color::new(color.r, color.g, color.b, 0.035),
        );
    }

    fill_poly_local(
        camera,
        base,
        &[
            (origin.x - 12.0, origin.y),
            (origin.x - 5.0, origin.y - 26.0),
            (origin.x, origin.y),
        ],
        Color::new(color.r * 0.85, color.g * 0.85, color.b * 0.85, 1.0),
    );
    fill_poly_local(
        camera,
        base,
        &[
            (origin.x - 2.0, origin.y),
            (origin.x + 7.0, origin.y - 36.0),
            (origin.x + 13.0, origin.y),
        ],
        color,
    );
    fill_poly_local(
        camera,
        base,
        &[
            (origin.x + 10.0, origin.y),
            (origin.x + 16.0, origin.y - 20.0),
            (origin.x + 21.0, origin.y),
        ],
        Color::new(color.r * 0.75, color.g * 0.75, color.b * 0.75, 1.0),
    );
}

fn draw_window(camera: &Camera, base: Vec2, center: Vec2, trim: Color) {
    fill_local(
        camera,
        base,
        center.x - 46.0,
        center.y - 42.0,
        center.x + 46.0,
        center.y + 42.0,
        trim,
    );
    fill_local(
        camera,
        base,
        center.x - 42.0,
        center.y - 38.0,
        center.x + 42.0,
        center.y + 38.0,
        Color::new(0.063, 0.106, 0.188, 1.0),
    );
    fill_local(
        camera,
        base,
        center.x - 38.0,
        center.y - 34.0,
        center.x + 38.0,
        center.y + 34.0,
        Color::new(0.106, 0.173, 0.29, 1.0),
    );

    for offset in [
        vec2(-24.0, -18.0),
        vec2(12.0, -24.0),
        vec2(28.0, -6.0),
        vec2(-8.0, 8.0),
        vec2(20.0, 20.0),
    ] {
        draw_circle_world(
            camera,
            base + center + offset,
            1.8,
            Color::new(0.9, 0.95, 1.0, 0.8),
        );
    }
    line_local(
        camera,
        base,
        center.x,
        center.y - 38.0,
        center.x,
        center.y + 38.0,
        4.0,
        trim,
    );
    line_local(
        camera,
        base,
        center.x - 42.0,
        center.y,
        center.x + 42.0,
        center.y,
        4.0,
        trim,
    );
}

fn draw_picture(camera: &Camera, base: Vec2, center: Vec2, trim: Color) {
    fill_local(
        camera,
        base,
        center.x - 30.0,
        center.y - 24.0,
        center.x + 30.0,
        center.y + 24.0,
        trim,
    );
    fill_local(
        camera,
        base,
        center.x - 26.0,
        center.y - 20.0,
        center.x + 26.0,
        center.y + 20.0,
        Color::new(0.169, 0.231, 0.247, 1.0),
    );
    fill_poly_local(
        camera,
        base,
        &[
            (center.x - 23.0, center.y + 17.0),
            (center.x - 6.0, center.y - 8.0),
            (center.x + 23.0, center.y + 17.0),
        ],
        Color::new(0.247, 0.373, 0.341, 1.0),
    );
    draw_circle_world(
        camera,
        base + center + vec2(10.0, -5.0),
        5.0,
        Color::new(0.843, 0.639, 0.357, 1.0),
    );
}

fn draw_coin_shape(camera: &Camera, center: sky_sim::Vec2, scale: sky_sim::Vec2, alpha: f32) {
    fill_rect_world(
        camera,
        center,
        sky_sim::Vec2::new(16.0 * scale.x, 16.0 * scale.y),
        with_alpha(COIN_BODY, COIN_BODY.a * alpha),
    );
    fill_rect_world(
        camera,
        center,
        sky_sim::Vec2::new(8.0 * scale.x, 8.0 * scale.y),
        with_alpha(COIN_SHINE, COIN_SHINE.a * alpha),
    );
}

fn draw_spike(camera: &Camera, pos: sky_sim::Point) {
    let base = vec2(pos.x, pos.y);
    let width = 48.0;
    let height = 18.0;
    let step = width / 3.0;
    let base_y = height * 0.45;
    let tip_y = -height * 0.55;

    fill_rect_world(
        camera,
        sky_sim::Vec2::new(base.x, base.y + base_y - 2.0),
        sky_sim::Vec2::new(width, 4.0),
        Color::new(
            SPIKE_COLOR.r * 0.55,
            SPIKE_COLOR.g * 0.55,
            SPIKE_COLOR.b * 0.55,
            1.0,
        ),
    );
    for i in 0..3 {
        let x0 = -width * 0.5 + i as f32 * step;
        fill_poly_local(
            camera,
            base,
            &[
                (x0 + 1.0, base_y),
                (x0 + step * 0.5, tip_y),
                (x0 + step - 1.0, base_y),
            ],
            SPIKE_COLOR,
        );
    }
}

fn draw_goal(camera: &Camera, pos: sky_sim::Point) {
    let base = vec2(pos.x, pos.y);
    fill_rect_world(
        camera,
        sky_sim::Vec2::new(base.x, base.y - 56.0),
        sky_sim::Vec2::new(4.0, 112.0),
        GOAL_POLE,
    );
    fill_poly_local(
        camera,
        base,
        &[(2.0, -110.0), (60.0, -94.0), (2.0, -78.0)],
        GOAL_FLAG,
    );
    fill_rect_world(
        camera,
        sky_sim::Vec2::new(base.x, base.y - 4.0),
        sky_sim::Vec2::new(32.0, 8.0),
        Color::new(0.051, 0.125, 0.188, 1.0),
    );
}

fn draw_dropped_item(camera: &Camera, drop: &sky_sim::DroppedItem, time: f32) {
    let bob = if drop.landed {
        (time * 3.2 + drop.pos.x * 0.05).sin() * 1.5
    } else {
        0.0
    };
    let center = vec2(drop.pos.x, drop.pos.y + bob);
    let pulse = if drop.landed {
        1.0 + 0.12 * (time * 4.0).sin()
    } else {
        1.0
    };
    let glow = match drop.item {
        ItemKind::Coin => Color::new(1.0, 0.79, 0.32, 0.1),
        ItemKind::Torch => Color::new(1.0, 0.58, 0.22, 0.12),
        ItemKind::Poison => Color::new(0.42, 0.84, 0.36, 0.14),
    };
    draw_circle_world(camera, center, 15.0 * pulse, glow);

    match drop.item {
        ItemKind::Coin => {
            draw_circle_world(camera, center, 7.0, COIN_BODY);
            draw_circle_world(camera, center + vec2(-2.0, -2.0), 2.5, COIN_SHINE);
        }
        ItemKind::Torch => {
            fill_rect_world(
                camera,
                sky_sim::Vec2::new(center.x, center.y + 3.0),
                sky_sim::Vec2::new(4.0, 14.0),
                Color::new(0.361, 0.239, 0.145, 1.0),
            );
            fill_poly_world(
                camera,
                &[
                    center + vec2(-6.0, -4.0),
                    center + vec2(0.0, -16.0),
                    center + vec2(6.0, -4.0),
                ],
                Color::new(1.0, 0.58, 0.22, 1.0),
            );
            fill_poly_world(
                camera,
                &[
                    center + vec2(-3.0, -4.0),
                    center + vec2(0.0, -11.0),
                    center + vec2(3.0, -4.0),
                ],
                Color::new(1.0, 0.933, 0.6, 1.0),
            );
        }
        ItemKind::Poison => {
            let green = Color::new(0.42, 0.84, 0.36, 1.0);
            draw_circle_world(camera, center + vec2(0.0, 2.0), 7.0, green);
            fill_poly_world(
                camera,
                &[
                    center + vec2(-5.0, 0.0),
                    center + vec2(0.0, -10.0),
                    center + vec2(5.0, 0.0),
                ],
                green,
            );
            draw_circle_world(
                camera,
                center + vec2(-2.0, 0.0),
                2.0,
                Color::new(0.82, 1.0, 0.74, 0.9),
            );
        }
    }
}

fn draw_spider(camera: &Camera, spider: &sky_sim::Spider) {
    let body = vec2(spider.pos.x, spider.pos.y);
    // The silk stays anchored to the ceiling even after the spider drops.
    line_world(
        camera,
        vec2(spider.silk_anchor.x, spider.silk_anchor.y),
        body - vec2(0.0, 11.2),
        1.2,
        Color::new(0.78, 0.84, 0.95, 0.5),
    );

    for side in [-1.0_f32, 1.0] {
        for i in 0..4 {
            let lift = i as f32 * 1.5;
            let hip = body + vec2(side * 4.0, 2.0 + lift);
            let knee = body + vec2(side * (13.0 + i as f32 * 1.5), -2.0 + i as f32 * 4.0);
            let foot = body + vec2(side * (20.0 + i as f32 * 2.0), 12.0 - i as f32 * 2.5);
            line_world(camera, hip, knee, 2.0, Color::new(0.141, 0.11, 0.157, 1.0));
            line_world(camera, knee, foot, 2.0, Color::new(0.141, 0.11, 0.157, 1.0));
        }
    }

    draw_circle_world(camera, body + vec2(0.0, -2.0), 10.0, SPIDER_BODY);
    draw_circle_world(
        camera,
        body + vec2(0.0, 6.0),
        7.0,
        Color::new(0.2, 0.16, 0.22, 1.0),
    );
    draw_circle_world(
        camera,
        body + vec2(-3.0, 9.0),
        3.2,
        Color::new(SPIDER_EYE.r, SPIDER_EYE.g, SPIDER_EYE.b, 0.18),
    );
    draw_circle_world(
        camera,
        body + vec2(3.0, 9.0),
        3.2,
        Color::new(SPIDER_EYE.r, SPIDER_EYE.g, SPIDER_EYE.b, 0.18),
    );
    draw_circle_world(camera, body + vec2(-3.0, 9.0), 1.6, SPIDER_EYE);
    draw_circle_world(camera, body + vec2(3.0, 9.0), 1.6, SPIDER_EYE);
}

// ---------------------------------------------------------------------------
// Self halo

/// Radial glow approximated with concentric additive discs. Godot uses a
/// `GradientTexture2D`; stacking discs gives the same soft falloff without a
/// texture asset.
fn draw_radial_light(
    camera: &Camera,
    center: Vec2,
    radius: f32,
    color: Color,
    rings: usize,
    additive: bool,
) {
    let screen = camera.world_to_screen(center);
    let radius = radius * camera.zoom;
    let boost = if additive { 1.0 } else { 2.4 };
    let ring_alpha = (color.a * boost / rings as f32).max(0.003);

    for i in (1..=rings).rev() {
        let t = i as f32 / rings as f32;
        draw_circle(
            screen.x,
            screen.y,
            radius * t,
            Color::new(color.r, color.g, color.b, ring_alpha),
        );
    }
}

fn draw_self_halo(sim: &Sim, camera: &Camera, lighting: &Lighting) {
    let player = sim.player();
    if !player.alive {
        return;
    }

    lighting.begin_additive();
    draw_radial_light(
        camera,
        vec2(player.pos.x, player.pos.y),
        SELF_RADIUS * 1.3,
        with_alpha(TORCH_COLOR, 0.22),
        8,
        lighting.additive_active(),
    );
    lighting.end_additive();
}

fn with_alpha(color: Color, alpha: f32) -> Color {
    Color::new(color.r, color.g, color.b, alpha)
}

// ---------------------------------------------------------------------------
// Vision, memory and player

fn draw_memory(sim: &Sim, camera: &Camera) {
    let memory = sim.fog_memory();
    let (view_min, view_max) = camera.visible_world();
    let view = sky_sim::Rect::new(
        sky_sim::Vec2::new(view_min.x, view_min.y),
        sky_sim::Vec2::new(view_max.x, view_max.y),
    );
    let cell = memory.seen_cell_size() * camera.zoom;

    for (center, color) in memory_cells(memory, view) {
        let p = camera.world_to_screen(vec2(center.x, center.y));
        draw_rectangle(p.x - cell * 0.5, p.y - cell * 0.5, cell, cell, color);
    }
}

/// Remembered silhouettes cut to the cells the hero actually saw. Drawing the
/// whole `entry.bounds` would reveal an entire platform as soon as one edge
/// entered the cone, unlike the Godot memory-mask shader.
fn memory_cells<'a>(
    memory: &'a sky_sim::FogMemory,
    view: sky_sim::Rect,
) -> impl Iterator<Item = (sky_sim::Vec2, Color)> + 'a {
    memory.seen_cell_centers_in(view).filter_map(move |center| {
        memory
            .remembered_entry_at(center)
            .map(|entry| (center, memory_color(entry.kind)))
    })
}

fn memory_color(kind: &str) -> Color {
    match kind {
        "platform" | "wall" | "house" | "cave" => Color::new(0.55, 0.62, 0.72, 0.16),
        "coin" => Color::new(1.0, 0.792, 0.322, 0.22),
        "spike" => Color::new(1.0, 0.365, 0.451, 0.22),
        "goal" => Color::new(0.859, 0.914, 0.961, 0.22),
        "spider" => Color::new(0.8, 0.45, 0.55, 0.22),
        "goblin" => Color::new(0.55, 0.85, 0.45, 0.24),
        _ => Color::new(0.7, 0.75, 0.85, 0.18),
    }
}

fn draw_seen_grid(sim: &Sim, camera: &Camera) {
    let cell = sim.fog_memory().seen_cell_size();
    let size = cell * camera.zoom;
    if size < 1.5 {
        return;
    }
    let (view_min, view_max) = camera.visible_world();

    for center in sim.fog_memory().seen_cell_centers() {
        if center.x < view_min.x
            || center.x > view_max.x
            || center.y < view_min.y
            || center.y > view_max.y
        {
            continue;
        }
        let p = camera.world_to_screen(vec2(center.x, center.y));
        draw_rectangle(
            p.x - size * 0.5,
            p.y - size * 0.5,
            size,
            size,
            Color::new(0.45, 0.75, 1.0, 0.12),
        );
    }
}

fn draw_player(sim: &Sim, camera: &Camera, torch_on: bool) {
    let player = sim.player();
    if !player.alive {
        return;
    }

    let base = vec2(player.pos.x, player.pos.y);
    let flip = if player.facing.cos() >= 0.0 {
        1.0
    } else {
        -1.0
    };

    if player.grounded {
        let shadow = camera.world_to_screen(base + vec2(0.0, 18.0));
        draw_ellipse(
            shadow.x,
            shadow.y,
            17.0 * camera.zoom,
            5.0 * camera.zoom,
            0.0,
            Color::new(0.0, 0.0, 0.02, 0.18),
        );
    }

    let torch_glow = base + vec2(13.0 * flip, -2.0);
    if torch_on {
        for i in 0..5 {
            let t = i as f32 / 4.0;
            draw_circle(
                camera.world_to_screen(torch_glow).x,
                camera.world_to_screen(torch_glow).y,
                (26.0 - 4.0 * t) * camera.zoom,
                Color::new(1.0, 0.55, 0.18, 0.028),
            );
        }
    }

    fill_local(camera, base, -11.0, -15.0, 11.0, 15.0, PLAYER_BODY);
    fill_local(camera, base, -9.0, -9.0, 9.0, -1.0, PLAYER_VISOR);
    fill_local(camera, base, -6.0, -7.0, -2.0, -3.0, PLAYER_BODY);
    fill_local(camera, base, 2.0, -7.0, 6.0, -3.0, PLAYER_BODY);
    fill_local(camera, base, -11.0, 7.0, 11.0, 12.0, PLAYER_SCARF);
    fill_local(
        camera,
        base,
        -18.0 * flip,
        7.0,
        -9.0 * flip,
        11.0,
        PLAYER_SCARF_DARK,
    );

    let torch = base + vec2(13.0 * flip, -2.0);
    if torch_on {
        fill_rect_world(
            camera,
            sky_sim::Vec2::new(torch.x, torch.y + 5.0),
            sky_sim::Vec2::new(3.0, 14.0),
            Color::new(0.361, 0.239, 0.145, 1.0),
        );
        fill_poly_world(
            camera,
            &[
                torch + vec2(-6.0, 2.0),
                torch + vec2(-2.0, -8.0),
                torch + vec2(0.0, -17.0),
                torch + vec2(2.0, -8.0),
                torch + vec2(6.0, 2.0),
                torch + vec2(0.0, -1.0),
            ],
            Color::new(1.0, 0.58, 0.22, 1.0),
        );
        fill_poly_world(
            camera,
            &[
                torch + vec2(-3.0, 1.0),
                torch + vec2(0.0, -10.0),
                torch + vec2(3.0, 1.0),
            ],
            Color::new(1.0, 0.933, 0.6, 1.0),
        );
    }
}

fn draw_weapons(sim: &Sim, camera: &Camera) {
    let zoom = camera.zoom;
    let laser_color = Color::new(0.56, 0.965, 1.0, 1.0);

    for laser in sim.gameplay().lasers() {
        let alpha = laser.alpha();
        if alpha <= 0.0 {
            continue;
        }
        let start = camera.world_to_screen(vec2(laser.origin.x, laser.origin.y));
        let end_world = laser.origin + laser.direction * laser.length;
        let end = camera.world_to_screen(vec2(end_world.x, end_world.y));

        draw_line(
            start.x,
            start.y,
            end.x,
            end.y,
            24.0 * zoom,
            with_alpha(laser_color, 0.22 * alpha),
        );
        draw_line(
            start.x,
            start.y,
            end.x,
            end.y,
            8.0 * zoom,
            with_alpha(laser_color, 0.55 * alpha),
        );
        draw_line(
            start.x,
            start.y,
            end.x,
            end.y,
            2.5 * zoom,
            Color::new(1.0, 1.0, 1.0, alpha),
        );
        draw_circle(
            start.x,
            start.y,
            5.0 * zoom * alpha,
            with_alpha(laser_color, 0.9 * alpha),
        );
        draw_circle(
            end.x,
            end.y,
            10.0 * zoom * alpha,
            with_alpha(laser_color, 0.7 * alpha),
        );
        draw_circle(
            end.x,
            end.y,
            4.0 * zoom * alpha,
            Color::new(1.0, 1.0, 1.0, 0.9 * alpha),
        );
    }

    for fireball in sim.gameplay().fireballs() {
        let pos = camera.world_to_screen(vec2(fireball.pos.x, fireball.pos.y));
        if fireball.exploded {
            let fade = fireball.explosion_fade();
            let radius = FIREBALL_EXPLOSION_RADIUS * (1.0 - fade * 0.55) * zoom;
            draw_circle(
                pos.x,
                pos.y,
                radius,
                Color::new(1.0, 0.541, 0.239, 0.22 * fade),
            );
            draw_circle(
                pos.x,
                pos.y,
                radius * 0.55,
                Color::new(1.0, 0.86, 0.5, 0.4 * fade),
            );
            draw_circle(
                pos.x,
                pos.y,
                radius * 0.24,
                Color::new(1.0, 0.98, 0.9, 0.85 * fade),
            );
        } else {
            let tail_world = fireball.pos - fireball.direction * 30.0;
            let tail = camera.world_to_screen(vec2(tail_world.x, tail_world.y));
            draw_line(
                tail.x,
                tail.y,
                pos.x,
                pos.y,
                22.0 * zoom,
                Color::new(1.0, 0.541, 0.239, 0.14),
            );
            draw_line(
                tail.x,
                tail.y,
                pos.x,
                pos.y,
                12.0 * zoom,
                Color::new(1.0, 0.6, 0.2, 0.3),
            );
            let pulse = 1.0 + 0.08 * (fireball.time * 26.0).sin();
            draw_circle(
                pos.x,
                pos.y,
                10.0 * pulse * zoom,
                Color::new(1.0, 0.541, 0.239, 0.35),
            );
            draw_circle(
                pos.x,
                pos.y,
                6.5 * pulse * zoom,
                Color::new(1.0, 0.72, 0.28, 0.9),
            );
            draw_circle(
                pos.x,
                pos.y,
                3.4 * pulse * zoom,
                Color::new(1.0, 0.96, 0.78, 1.0),
            );
        }
    }
}

fn draw_steal_prompt(sim: &Sim, camera: &Camera) {
    let Some(prompt) = sim.steal_prompt() else {
        return;
    };
    let ui = camera.ui_scale();
    let action = if prompt.loot { "take" } else { "steal" };
    let label = format!("X: {action} {}", prompt.item.label());
    let size = (17.0 * ui).max(10.0);
    let width = measure_text(&label, None, size.round() as u16, 1.0).width + 26.0 * ui;
    let height = 30.0 * ui;
    let anchor = camera.world_to_screen(vec2(prompt.pos.x, prompt.pos.y));
    let x = (anchor.x - width * 0.5).clamp(8.0, (screen_width() - width - 8.0).max(8.0));
    let y =
        (anchor.y - height * 1.5 - 26.0 * ui).clamp(8.0, (screen_height() - height - 8.0).max(8.0));
    draw_rectangle(x, y, width, height, Color::new(0.02, 0.031, 0.059, 0.8));
    draw_rectangle_lines(
        x,
        y,
        width,
        height,
        1.0 * ui,
        Color::new(0.68, 0.9, 0.66, 0.5),
    );
    draw_text(
        &label,
        x + 13.0 * ui,
        y + 21.0 * ui,
        size,
        Color::new(0.82, 0.96, 0.8, 0.95),
    );
}

fn draw_goblin_dialogue(sim: &Sim, camera: &Camera) {
    let goblins = sim.goblins();
    if let Some(line) = goblins.active_line() {
        let ui = camera.ui_scale();
        let text_size = (19.0 * ui).max(10.0);
        let speaker_size = (15.0 * ui).max(9.0);
        let panel_width = 960.0 * ui;
        let padding = 14.0 * ui;
        let wrapped = wrap_dialogue_text(
            &line.text,
            text_size.round() as u16,
            panel_width - padding * 2.0,
        );
        let line_height = text_size * 1.35;
        let speaker_height = speaker_size * 1.55;
        let hint_height = 16.0 * ui;
        let panel_height = padding * 2.0
            + speaker_height
            + wrapped.len() as f32 * line_height
            + hint_height
            + 6.0 * ui;
        let x = (screen_width() - panel_width) * 0.5;
        let y = (screen_height() - panel_height - 46.0 * ui).max(0.0);

        draw_rectangle(
            x,
            y,
            panel_width,
            panel_height,
            Color::new(0.02, 0.031, 0.059, 0.88),
        );
        draw_rectangle_lines(
            x,
            y,
            panel_width,
            panel_height,
            1.0 * ui,
            Color::new(0.741, 0.851, 0.949, 0.28),
        );

        let mut text_y = y + padding + speaker_size;
        draw_centered(
            &format!("{}:", line.speaker.to_uppercase()),
            text_y,
            speaker_size,
            Color::new(1.0, 0.459, 0.4, 1.0),
        );
        text_y += speaker_height - speaker_size * 0.2;
        for row in &wrapped {
            draw_centered(
                row,
                text_y + text_size,
                text_size,
                Color::new(0.85, 0.92, 1.0, 0.96),
            );
            text_y += line_height;
        }
        let total = goblins
            .active_goblin()
            .map(|goblin| goblin.dialogue.len())
            .unwrap_or(1);
        let hint = if goblins.active_line_index() + 1 >= total {
            "Q: close"
        } else {
            "Q: next"
        };
        draw_centered(hint, text_y + hint_height * 0.75, 14.0 * ui, UI_DIM);
        return;
    }

    if let Some(goblin) = goblins.talkable() {
        let ui = camera.ui_scale();
        let label = "Q: Talk to goblin";
        let size = (18.0 * ui).max(10.0);
        let width = measure_text(label, None, size.round() as u16, 1.0).width + 28.0 * ui;
        let height = 32.0 * ui;
        let anchor = camera.world_to_screen(vec2(goblin.pos.x, goblin.pos.y - 72.0));
        let x = (anchor.x - width * 0.5).clamp(8.0, (screen_width() - width - 8.0).max(8.0));
        let y = (anchor.y - height * 0.5).clamp(8.0, (screen_height() - height - 8.0).max(8.0));
        draw_rectangle(x, y, width, height, Color::new(0.02, 0.031, 0.059, 0.8));
        draw_rectangle_lines(
            x,
            y,
            width,
            height,
            1.0 * ui,
            Color::new(1.0, 0.792, 0.6, 0.45),
        );
        draw_text(
            label,
            x + 14.0 * ui,
            y + 22.0 * ui,
            size,
            Color::new(1.0, 0.86, 0.65, 0.95),
        );
    }
}

fn wrap_dialogue_text(text: &str, font_size: u16, max_width: f32) -> Vec<String> {
    let mut lines = Vec::new();
    for paragraph in text.lines() {
        let mut current = String::new();
        for word in paragraph.split_whitespace() {
            let candidate = if current.is_empty() {
                word.to_string()
            } else {
                format!("{current} {word}")
            };
            let width = measure_text(&candidate, None, font_size, 1.0).width;
            if current.is_empty() || width <= max_width {
                current = candidate;
            } else {
                lines.push(current);
                current = word.to_string();
            }
        }
        if !current.is_empty() {
            lines.push(current);
        }
    }
    if lines.is_empty() {
        lines.push(String::new());
    }
    lines
}

fn draw_inventory_hud(sim: &Sim, camera: &Camera) {
    let inventory = &sim.player().inventory;
    let ui = camera.ui_scale();
    let width = 236.0 * ui;
    let padding = 12.0 * ui;
    let header = 26.0 * ui;
    let row_height = 28.0 * ui;
    let rows = inventory.items().len().max(1) as f32;
    let height = padding * 2.0 + header + rows * row_height;
    let x = screen_width() - width - 14.0 * ui;
    let y = 14.0 * ui;

    draw_rectangle(x, y, width, height, Color::new(0.02, 0.031, 0.059, 0.74));
    draw_rectangle_lines(
        x,
        y,
        width,
        height,
        1.0 * ui,
        Color::new(1.0, 0.792, 0.6, 0.32),
    );
    draw_text(
        "INVENTORY",
        x + padding,
        y + padding + 15.0 * ui,
        16.0 * ui,
        Color::new(1.0, 0.792, 0.6, 0.95),
    );

    let mut row_y = y + padding + header;
    if inventory.is_empty() {
        draw_text("empty", x + padding, row_y + 18.0 * ui, 16.0 * ui, UI_DIM);
        return;
    }

    for stack in inventory.items() {
        draw_item_icon(x + padding + 8.0 * ui, row_y + 12.0 * ui, stack.kind, ui);
        draw_text(
            format!("{}  x{}", item_label(stack.kind), stack.count),
            x + padding + 27.0 * ui,
            row_y + 19.0 * ui,
            17.0 * ui,
            UI_TEXT,
        );
        row_y += row_height;
    }
}

fn draw_item_icon(x: f32, y: f32, kind: ItemKind, ui: f32) {
    let r = 7.0 * ui;
    match kind {
        ItemKind::Coin => {
            draw_circle(x, y, r, COIN_BODY);
            draw_circle(x - r * 0.25, y - r * 0.25, r * 0.35, COIN_SHINE);
        }
        ItemKind::Torch => {
            draw_rectangle(
                x - r * 0.18,
                y - r * 0.15,
                r * 0.36,
                r * 1.15,
                Color::new(0.361, 0.239, 0.145, 1.0),
            );
            draw_triangle(
                vec2(x - r * 0.55, y - r * 0.15),
                vec2(x, y - r * 1.35),
                vec2(x + r * 0.55, y - r * 0.15),
                Color::new(1.0, 0.58, 0.22, 1.0),
            );
            draw_triangle(
                vec2(x - r * 0.28, y - r * 0.15),
                vec2(x, y - r * 0.95),
                vec2(x + r * 0.28, y - r * 0.15),
                Color::new(1.0, 0.933, 0.6, 1.0),
            );
        }
        ItemKind::Poison => {
            let green = Color::new(0.42, 0.84, 0.36, 1.0);
            draw_circle(x, y + r * 0.2, r * 0.85, green);
            draw_triangle(
                vec2(x - r * 0.55, y + r * 0.1),
                vec2(x, y - r * 1.1),
                vec2(x + r * 0.55, y + r * 0.1),
                green,
            );
            draw_circle(x - r * 0.25, y, r * 0.22, Color::new(0.82, 1.0, 0.74, 0.9));
        }
    }
}

fn item_label(kind: ItemKind) -> &'static str {
    match kind {
        ItemKind::Coin => "Coin",
        ItemKind::Torch => "Torch",
        ItemKind::Poison => "Poison",
    }
}

fn draw_hud(sim: &Sim, camera: &Camera, flags: &SceneFlags) {
    let player = sim.player();
    let stats = sim.memory_stats();
    let ui = camera.ui_scale();
    let x = 14.0 * ui;
    let mut y = 26.0 * ui;
    let line = 20.0 * ui;

    draw_text(
        format!("sky-view · {} · tick {}", sim.level_meta().name, sim.tick()),
        x,
        y,
        20.0 * ui,
        UI_TEXT,
    );
    y += line;
    draw_text(
        format!(
            "player {:.1},{:.1}  vel {:.1},{:.1}  {}",
            player.pos.x,
            player.pos.y,
            player.velocity.x,
            player.velocity.y,
            if player.grounded { "grounded" } else { "air" }
        ),
        x,
        y,
        18.0 * ui,
        UI_TEXT,
    );
    y += line;
    draw_text(
        format!(
            "memory entries {} visible {} remembered {} seen cells {}",
            stats.entries, stats.visible, stats.remembered, stats.seen_cells
        ),
        x,
        y,
        18.0 * ui,
        UI_TEXT,
    );
    y += line;
    let gameplay = sim.gameplay();
    let state = if gameplay.goal_reached {
        "won"
    } else if !player.alive {
        "dead"
    } else {
        "alive"
    };
    draw_text(
        format!(
            "coins {}/{}  deaths {}  spiders {}  weapon {}  state {}",
            gameplay.coins_taken,
            gameplay.coins_total,
            gameplay.deaths,
            gameplay.spiders_alive(),
            weapon_label(gameplay.active_weapon()),
            state
        ),
        x,
        y,
        18.0 * ui,
        UI_TEXT,
    );
    y += line;
    draw_text(
        format!(
            "zoom {:.2}  torch {}  vision {}  memory {}  grid {}   T/F/M/G toggle",
            camera.zoom / ui,
            on_off(flags.torch),
            on_off(flags.vision),
            on_off(flags.memory),
            on_off(flags.seen_grid)
        ),
        x,
        y,
        18.0 * ui,
        UI_DIM,
    );

    let help = "A/D move · Space jump · E/LMB shoot · Q talk · X steal/loot · 1/2 weapon · T torch · R restart · Esc menu";
    draw_text(help, x, screen_height() - 16.0 * ui, 18.0 * ui, UI_DIM);
}

fn weapon_label(weapon: sky_sim::Weapon) -> &'static str {
    match weapon {
        sky_sim::Weapon::None => "none",
        sky_sim::Weapon::Laser => "laser",
        sky_sim::Weapon::Fireball => "fireball",
    }
}

fn on_off(value: bool) -> &'static str {
    if value {
        "on"
    } else {
        "off"
    }
}

// ---------------------------------------------------------------------------
// Small drawing helpers

fn fill_rect_world(camera: &Camera, center: sky_sim::Vec2, size: sky_sim::Vec2, color: Color) {
    let half = size * 0.5;
    let min = camera.world_to_screen(vec2(center.x - half.x, center.y - half.y));
    let max = camera.world_to_screen(vec2(center.x + half.x, center.y + half.y));
    draw_rectangle(
        min.x,
        min.y,
        (max.x - min.x).max(1.0),
        (max.y - min.y).max(1.0),
        color,
    );
}

/// Fill a rectangle in coordinates local to `base` (both in world space).
fn fill_local(
    camera: &Camera,
    base: Vec2,
    left: f32,
    top: f32,
    right: f32,
    bottom: f32,
    color: Color,
) {
    let (left, right) = (left.min(right), left.max(right));
    let (top, bottom) = (top.min(bottom), top.max(bottom));
    let min = camera.world_to_screen(base + vec2(left, top));
    let max = camera.world_to_screen(base + vec2(right, bottom));
    draw_rectangle(
        min.x,
        min.y,
        (max.x - min.x).max(1.0),
        (max.y - min.y).max(1.0),
        color,
    );
}

#[allow(clippy::too_many_arguments)]
fn line_local(
    camera: &Camera,
    base: Vec2,
    x0: f32,
    y0: f32,
    x1: f32,
    y1: f32,
    thickness: f32,
    color: Color,
) {
    line_world(
        camera,
        base + vec2(x0, y0),
        base + vec2(x1, y1),
        thickness,
        color,
    );
}

fn line_world(camera: &Camera, a: Vec2, b: Vec2, thickness: f32, color: Color) {
    let pa = camera.world_to_screen(a);
    let pb = camera.world_to_screen(b);
    draw_line(
        pa.x,
        pa.y,
        pb.x,
        pb.y,
        (thickness * camera.zoom).max(1.0),
        color,
    );
}

fn draw_circle_world(camera: &Camera, center: Vec2, radius: f32, color: Color) {
    let p = camera.world_to_screen(center);
    draw_circle(p.x, p.y, radius * camera.zoom, color);
}

fn fill_poly_local(camera: &Camera, base: Vec2, points: &[(f32, f32)], color: Color) {
    let points: Vec<Vec2> = points
        .iter()
        .map(|&(x, y)| camera.world_to_screen(base + vec2(x, y)))
        .collect();
    fill_poly(&points, color);
}

fn fill_poly_world(camera: &Camera, points: &[Vec2], color: Color) {
    let points: Vec<Vec2> = points.iter().map(|&p| camera.world_to_screen(p)).collect();
    fill_poly(&points, color);
}

fn fill_poly(points: &[Vec2], color: Color) {
    if points.len() < 3 {
        return;
    }
    for i in 1..points.len() - 1 {
        draw_triangle(points[0], points[i], points[i + 1], color);
    }
}

fn lerp_color(a: Color, b: Color, t: f32) -> Color {
    Color::new(
        a.r + (b.r - a.r) * t,
        a.g + (b.g - a.g) * t,
        a.b + (b.b - a.b) * t,
        a.a + (b.a - a.a) * t,
    )
}

/// Small deterministic LCG so the sky decoration is stable between runs.
struct Lcg(u64);

impl Lcg {
    fn new(seed: u64) -> Self {
        Self(seed.wrapping_mul(6364136223846793005).wrapping_add(1))
    }

    fn next(&mut self) -> u32 {
        self.0 = self
            .0
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        (self.0 >> 33) as u32
    }

    fn range(&mut self, min: f32, max: f32) -> f32 {
        let unit = self.next() as f32 / u32::MAX as f32;
        min + (max - min) * unit
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sky_sim::{Bounds, Entity, LevelWorld, Point, DEFAULT_DT};
    use std::f32::consts::PI;

    fn long_platform_level() -> Level {
        Level {
            format: 1,
            name: "memory_clip_test".to_string(),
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
    fn remembered_silhouettes_are_clipped_to_seen_cells() {
        let mut sim = Sim::new(&long_platform_level(), DEFAULT_DT);
        sim.set_facing(0.0);
        for _ in 0..120 {
            sim.step();
        }
        sim.set_facing(-PI / 2.0);
        for _ in 0..30 {
            sim.step();
        }

        let memory = sim.fog_memory();
        let platform = memory
            .entries()
            .iter()
            .find(|entry| {
                entry.kind == "platform"
                    && entry.bounds.max.x > 3000.0
                    && entry.seen
                    && !entry.visible
            })
            .expect("the long floor is remembered after looking away");

        let cells: Vec<_> = memory_cells(memory, platform.bounds).collect();
        assert!(!cells.is_empty(), "the seen floor chunk should be drawn");

        let far_x = platform.bounds.max.x - 8.0;
        assert!(
            cells.iter().all(|(center, _)| center.x < far_x - 100.0),
            "the unseen far edge must not appear in memory"
        );
    }

    #[test]
    fn clouds_covering_the_moon_dim_the_ambient_light() {
        let moon = vec2(100.0, 100.0);
        let radius = MOON_RADIUS;

        let clear = [CloudPuff {
            center: moon + vec2(radius * 6.0, 0.0),
            radius: 48.0,
        }];
        assert_eq!(occlusion_at(moon, radius, &clear), 0.0);

        let covered = [CloudPuff {
            center: moon,
            radius: 60.0,
        }];
        let occlusion = occlusion_at(moon, radius, &covered);
        assert!(occlusion > 0.95, "coverage = {occlusion}");
        assert!(
            moon_light_factor(occlusion) < 0.1,
            "the scene should get very dark under a cloud"
        );

        let partial = [CloudPuff {
            center: moon + vec2(radius + 12.0, 0.0),
            radius: 50.0,
        }];
        let occlusion = occlusion_at(moon, radius, &partial);
        assert!(
            occlusion > 0.0 && occlusion < 0.95,
            "partial coverage = {occlusion}"
        );
    }

    #[test]
    fn clouds_drift_with_time() {
        let bounds = sky_sim::Bounds {
            min: sky_sim::Point::new(0.0, -300.0),
            max: sky_sim::Point::new(3800.0, 1000.0),
        };
        let camera = Camera::new(
            1.1,
            vec2(1280.0, 720.0),
            crate::camera::Limits::from_bounds(bounds),
        );
        let start = cloud_puffs(&camera, 1280.0, 0.0);
        let later = cloud_puffs(&camera, 1280.0, 4.0);
        assert!(!start.is_empty());
        assert!(
            (later[0].center.x - start[0].center.x).abs() > 1.0,
            "clouds should move across the sky"
        );
    }

    #[test]
    fn the_moon_in_the_sky_is_cold_not_a_warm_sun() {
        let color = moon_color();
        assert!(color.b > color.r, "moon should be cool: {color:?}");
        assert!(color.b >= color.g, "moon blue should dominate: {color:?}");
        assert!(color.r < 0.9, "moon should not be a warm white: {color:?}");
    }

    #[test]
    fn the_moon_is_not_visible_from_inside_the_cave() {
        let level = Level::from_path(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../../levels/level1.json"
        ))
        .expect("level1.json should load");

        assert!(in_cave(&level, vec2(1200.0, 825.0)));
        assert!(!in_cave(&level, vec2(120.0, 600.0)));
    }

    #[test]
    fn echo_cave_hides_the_moon_everywhere() {
        let level = Level::from_path(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../../levels/level7.json"
        ))
        .expect("level7.json should load");

        assert!(in_cave(&level, vec2(180.0, 825.0)));
        assert!(in_cave(&level, vec2(800.0, 825.0)));
        assert!(in_cave(&level, vec2(1500.0, 825.0)));
        assert!(!in_cave(&level, vec2(800.0, 100.0)));
    }

    #[test]
    fn weapon_range_is_a_cave_without_the_moon() {
        let level = Level::from_path(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../../levels/level10.json"
        ))
        .expect("level10.json should load");

        assert!(in_cave(&level, vec2(200.0, 625.0)));
        assert!(in_cave(&level, vec2(1900.0, 625.0)));
        assert!(!in_cave(&level, vec2(1100.0, -900.0)));
    }

    #[test]
    fn menu_window_keeps_a_long_level_list_scrollable() {
        assert_eq!(menu_window(0, 11, 6), (0, 6));
        assert_eq!(menu_window(3, 11, 6), (0, 6));
        assert_eq!(menu_window(5, 11, 6), (2, 8));
        assert_eq!(menu_window(7, 11, 6), (4, 10));
        assert_eq!(menu_window(10, 11, 6), (5, 11));
        assert_eq!(menu_window(1, 2, 6), (0, 2));
        assert_eq!(menu_window(0, 0, 6), (0, 0));

        for selected in 0..11 {
            let (start, end) = menu_window(selected, 11, 6);
            assert!(
                start <= selected && selected < end,
                "{selected} not in {start}..{end}"
            );
            assert!(end - start <= 6);
        }
    }

    #[test]
    fn menu_scrollbar_tracks_the_visible_window() {
        let (top_y, top_h) = menu_scroll_thumb(0, 6, 11, 100.0, 200.0);
        let (middle_y, middle_h) = menu_scroll_thumb(2, 6, 11, 100.0, 200.0);
        let (bottom_y, bottom_h) = menu_scroll_thumb(5, 6, 11, 100.0, 200.0);
        assert!(top_y <= middle_y && middle_y <= bottom_y);
        assert!(bottom_y + bottom_h <= 300.01);
        assert!((top_h - middle_h).abs() < 0.01 && (middle_h - bottom_h).abs() < 0.01);
        assert_eq!(menu_scroll_thumb(0, 2, 2, 100.0, 200.0), (100.0, 200.0));
    }
}
