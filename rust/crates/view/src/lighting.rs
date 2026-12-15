//! GPU lighting and fog mask for the macroquad renderer.
//!
//! Godot uses `CanvasModulate`, `PointLight2D` and `LightOccluder2D`. Macroquad
//! has no 2D light nodes, so earlier revisions built a small 320×180 light map
//! on the CPU and multiplied geometry by it. This module moves the same model
//! into full-resolution fragment shaders:
//!
//! * the world shader computes ambient, the torch cone and the house/cave
//!   point lights per fragment, using the simulation's 128 vision rays;
//! * the fog shader is a full-screen pass that darkens everything outside the
//!   cone, mirroring `resources/vision_mask.gdshader`;
//! * ray distances are packed into a 16-bit RGBA data texture, so the shaders
//!   can index them dynamically without relying on GLSL ES 1.00 uniform-array
//!   restrictions;
//! * static point lights have their 360° shadow fans cast once at startup.

use macroquad::miniquad::{
    BlendFactor, BlendState, BlendValue, Equation, PipelineParams, UniformDesc, UniformType,
};
use macroquad::prelude::*;
use macroquad::window::screen_dpi_scale;
use sky_sim::level::Entity;
use sky_sim::vision::{HALF_ANGLE, VISION_RANGE};
use sky_sim::{Level, Sim, StaticWorld};

use crate::camera::Camera;

const MAX_LIGHTS: usize = 4;
const MAX_CAVES: usize = 4;
/// Render-only rays for the torch cone and the FOV mask. The simulation keeps
/// its 128 gameplay rays; the view uses a denser set for smooth shadows.
const RENDER_RAYS: usize = 256;
const POINT_LIGHT_RAYS: usize = 512;
/// Torch/vision rays followed by `MAX_LIGHTS` shadow fans of `POINT_LIGHT_RAYS`.
const LIGHT_DATA_WIDTH: usize = RENDER_RAYS + MAX_LIGHTS * POINT_LIGHT_RAYS;
/// Torch range from `scripts/vision.gd` (`range_px = 520`).
const TORCH_RANGE: f32 = 520.0;
/// Visibility halo radius from `Vision.get_self_radius()`: range * 0.06.
const SELF_RADIUS: f32 = TORCH_RANGE * 0.06;
const TORCH_ENERGY: f32 = 1.5;
const TORCH_RGB: Vec3 = Vec3::new(1.0, 0.78, 0.52);
const TORCH_EDGE_RGB: Vec3 = Vec3::new(1.0, 0.45, 0.18);
/// Weak cold moonlight outside the cave. A vertical gradient keeps the sky a
/// little brighter than the ground without a directional light pass.
const AMBIENT_SKY: Vec3 = Vec3::new(0.13, 0.17, 0.26);
const AMBIENT_GROUND: Vec3 = Vec3::new(0.07, 0.10, 0.16);
/// Moonlight does not reach the underground cave; the torch and crystals are
/// the only lights there.
const CAVE_AMBIENT: Vec3 = Vec3::ZERO;
const LANTERN_RGB: Vec3 = Vec3::new(1.0, 0.74, 0.42);
const CRYSTAL_RGB: Vec3 = Vec3::new(0.498, 0.91, 1.0);
const EDGE_SOFTNESS: f32 = 0.45;
/// Base world-space softness of shadow edges; grows with distance in the shader.
const TORCH_SOFTNESS: f32 = 4.0;
const POINT_SOFTNESS: f32 = 6.0;
/// The flying fireball is a moving light source that should reveal the ground
/// around it; the flash is wider and brighter still.
const FIREBALL_LIGHT_RADIUS: f32 = 230.0;
const FIREBALL_LIGHT_ENERGY: f32 = 1.35;
const FIREBALL_FLASH_RADIUS: f32 = 320.0;
const FIREBALL_FLASH_ENERGY: f32 = 2.4;
/// Warm handheld torch carried by a cave goblin.
const GOBLIN_TORCH_RADIUS: f32 = 250.0;
const GOBLIN_TORCH_ENERGY: f32 = 1.15;
const GOBLIN_TORCH_RGB: Vec3 = Vec3::new(1.0, 0.62, 0.3);
/// World-space fade-out at the max view distance, so the cone does not end
/// with a hard circular cut when no wall stops the rays.
const VISION_FEATHER: f32 = 80.0;
/// Fraction of `VISION_RANGE` where the cone starts fading with distance.
/// Visibility degrades smoothly toward the far edge instead of staying flat.
const VISION_FADE_START: f32 = 0.65;
const VIGNETTE_STRENGTH: f32 = 0.42;

const VERTEX: &str = r#"#version 100
attribute vec3 position;
attribute vec2 texcoord;
attribute vec4 color0;

varying lowp vec4 color;
varying lowp vec2 uv;

uniform mat4 Model;
uniform mat4 Projection;

void main() {
    gl_Position = Projection * Model * vec4(position, 1);
    color = color0 / 255.0;
    uv = texcoord;
}"#;

const WORLD_FRAGMENT: &str = r#"#version 100
precision highp float;

varying lowp vec4 color;
varying lowp vec2 uv;

uniform sampler2D Texture;
uniform sampler2D light_data;
uniform vec2 screen_size;
uniform vec2 viewport;
uniform vec2 camera_center;
uniform float camera_zoom;
uniform vec3 ambient_sky;
uniform vec3 ambient_ground;
uniform float level_min_y;
uniform float level_max_y;
uniform vec3 cave_ambient;
uniform int cave_count;
uniform vec4 cave_rects[4];
uniform float torch_active;
uniform vec2 torch_origin;
uniform float torch_facing;
uniform float torch_range;
uniform float torch_energy;
uniform vec3 torch_rgb;
uniform vec3 torch_edge_rgb;
uniform float torch_softness;
uniform float point_softness;
uniform float self_radius;
uniform int light_count;
uniform vec2 light_pos[4];
uniform float light_radius[4];
uniform vec3 light_color[4];
uniform float light_energy[4];

#define PI 3.141592653589793
#define TAU 6.283185307179586
#define HALF_ANGLE __HALF_ANGLE__
#define EDGE_SOFTNESS 0.45
#define VISION_RANGE __VISION_RANGE__
#define RAYS 256.0
#define POINT_RAYS 512.0
#define LIGHT_DATA_WIDTH 2304.0

float hash(vec2 p) {
    return fract(sin(dot(p, vec2(12.9898, 78.233))) * 43758.5453);
}

float light_data_at(float index) {
    vec4 texel = texture2D(light_data, vec2((index + 0.5) / LIGHT_DATA_WIDTH, 0.5));
    float hi = floor(texel.r * 255.0 + 0.5);
    float lo = floor(texel.g * 255.0 + 0.5);
    return (hi * 256.0 + lo) / 65535.0 * VISION_RANGE;
}

float ray_distance(float rel, float half_angle) {
    float t = clamp((rel + half_angle) / (2.0 * half_angle) * (RAYS - 1.0), 0.0, RAYS - 1.0);
    float i0 = floor(t);
    float i1 = min(i0 + 1.0, RAYS - 1.0);
    return mix(light_data_at(i0), light_data_at(i1), t - i0);
}

float circle_distance(float light_index, float angle) {
    float wrapped = mod(angle + PI, TAU) - PI;
    float t = (wrapped + PI) / TAU * POINT_RAYS;
    float idx0 = floor(t);
    float idx1 = mod(idx0 + 1.0, POINT_RAYS);
    float frac = t - idx0;
    float base = RAYS + light_index * POINT_RAYS;
    return mix(light_data_at(base + idx0), light_data_at(base + idx1), frac);
}

float torch_falloff(float t) {
    float fade = t <= 0.65 ? 1.0 : clamp((1.0 - t) / 0.35, 0.0, 1.0);
    float core = 0.45 + 0.55 * (1.0 - t);
    return fade * core;
}

float radial_falloff(float t) {
    t = clamp(t, 0.0, 1.0);
    if (t <= 0.42) {
        return 1.0 - 0.45 * (t / 0.42);
    }
    return 0.55 * (1.0 - (t - 0.42) / 0.58);
}

vec3 torch_light(vec2 world) {
    vec2 delta = world - torch_origin;
    float dist = length(delta);
    float amount = 0.0;
    if (torch_active > 0.5) {
        float rel = mod(atan(delta.y, delta.x) - torch_facing + PI, TAU) - PI;
        if (abs(rel) <= HALF_ANGLE) {
            float wall = ray_distance(rel, HALF_ANGLE);
            float softness = torch_softness + dist * 0.03;
            float occlusion = 1.0 - smoothstep(wall, wall + softness, dist);
            float edge = 1.0 - smoothstep(HALF_ANGLE * (1.0 - EDGE_SOFTNESS), HALF_ANGLE, abs(rel));
            float radial = torch_falloff(dist / torch_range);
            amount = radial * edge * occlusion;
        }
        float near = 1.0 - smoothstep(self_radius * 0.8, self_radius, dist);
        amount = max(amount, near * 0.55);
    }
    vec3 torch_color = mix(torch_rgb, torch_edge_rgb, clamp(dist / torch_range, 0.0, 1.0));
    return torch_color * (amount * torch_energy);
}

void main() {
    vec2 screen_uv = gl_FragCoord.xy / screen_size;
    vec2 screen = vec2(screen_uv.x, 1.0 - screen_uv.y) * viewport;
    vec2 world = (screen - viewport * 0.5) / max(camera_zoom, 0.0001) + camera_center;

    vec3 light = mix(ambient_sky, ambient_ground,
        clamp((world.y - level_min_y) / max(level_max_y - level_min_y, 1.0), 0.0, 1.0));
    for (int i = 0; i < 4; i++) {
        if (i >= cave_count) {
            break;
        }
        vec4 rect = cave_rects[i];
        if (world.x >= rect.x && world.x <= rect.z && world.y >= rect.y && world.y <= rect.w) {
            light = cave_ambient;
            break;
        }
    }

    light += torch_light(world);

    for (int i = 0; i < 4; i++) {
        if (i >= light_count) {
            break;
        }
        vec2 delta = world - light_pos[i];
        float dist = length(delta);
        if (dist >= light_radius[i]) {
            continue;
        }
        float wall = circle_distance(float(i), atan(delta.y, delta.x));
        float softness = point_softness + dist * 0.06;
        float occlusion = 1.0 - smoothstep(wall, wall + softness, dist);
        float amount = radial_falloff(dist / light_radius[i]) * occlusion;
        light += light_color[i] * (amount * light_energy[i]);
    }

    light += (hash(gl_FragCoord.xy) - 0.5) / 255.0;
    vec4 texel = texture2D(Texture, uv);
    gl_FragColor = vec4(color.rgb * texel.rgb * light, color.a);
}"#;

const MASK_FRAGMENT: &str = r#"#version 100
precision highp float;

uniform sampler2D light_data;
uniform vec2 screen_size;
uniform vec2 viewport;
uniform vec2 player_screen;
uniform float camera_zoom;
uniform float facing_angle;
uniform float active;
uniform float show_self;
uniform float self_radius;
uniform float half_angle;
uniform float edge_softness;

#define PI 3.141592653589793
#define TAU 6.283185307179586
#define VISION_RANGE __VISION_RANGE__
#define VISION_FEATHER __VISION_FEATHER__
#define VISION_FADE_START __VISION_FADE_START__
#define RAYS 256.0
#define LIGHT_DATA_WIDTH 2304.0

float light_data_at(float index) {
    vec4 texel = texture2D(light_data, vec2((index + 0.5) / LIGHT_DATA_WIDTH, 0.5));
    float hi = floor(texel.r * 255.0 + 0.5);
    float lo = floor(texel.g * 255.0 + 0.5);
    return (hi * 256.0 + lo) / 65535.0 * VISION_RANGE;
}

float ray_distance(float rel, float half_angle) {
    float t = clamp((rel + half_angle) / (2.0 * half_angle) * (RAYS - 1.0), 0.0, RAYS - 1.0);
    float i0 = floor(t);
    float i1 = min(i0 + 1.0, RAYS - 1.0);
    return mix(light_data_at(i0), light_data_at(i1), t - i0);
}

void main() {
    vec2 screen_uv = gl_FragCoord.xy / screen_size;
    vec2 screen = vec2(screen_uv.x, 1.0 - screen_uv.y) * viewport;
    vec2 relative = (screen - player_screen) / max(camera_zoom, 0.0001);
    float dist = length(relative);
    float angle = atan(relative.y, relative.x + 0.0001);
    float rel = mod(angle - facing_angle + PI, TAU) - PI;

    float visibility = 0.0;
    if (show_self > 0.5) {
        visibility = max(visibility, 1.0 - smoothstep(self_radius * 0.8, self_radius, dist));
    }
    if (active > 0.5 && abs(rel) <= half_angle) {
        float wall = ray_distance(rel, half_angle);
        float edge = 1.0 - smoothstep(half_angle * (1.0 - edge_softness), half_angle, abs(rel));
        // A ray that reached the view cap fades out gently; a real wall keeps
        // the tight shadow edge so platform silhouettes stay crisp.
        float feather = wall >= VISION_RANGE - 0.5 ? VISION_FEATHER : 6.0;
        float radial = 1.0 - smoothstep(wall, wall + feather, dist);
        // Farther objects are harder to see: fade softly toward the far edge
        // even when no wall stops the ray.
        float distance_fade = 1.0 - smoothstep(
            VISION_RANGE * VISION_FADE_START, VISION_RANGE, dist);
        visibility = max(visibility, min(edge, radial) * distance_fade);
    }

    gl_FragColor = vec4(0.01, 0.015, 0.03, 1.0 - visibility);
}"#;

const ADDITIVE_FRAGMENT: &str = r#"#version 100
precision mediump float;

varying lowp vec4 color;
 varying lowp vec2 uv;

uniform sampler2D Texture;

void main() {
    gl_FragColor = color * texture2D(Texture, uv);
}"#;

const VIGNETTE_FRAGMENT: &str = r#"#version 100
precision highp float;

uniform vec2 screen_size;
uniform float strength;

void main() {
    vec2 p = gl_FragCoord.xy / screen_size - 0.5;
    float d = length(p * vec2(1.05, 1.15));
    float alpha = smoothstep(0.32, 0.78, d) * strength;
    gl_FragColor = vec4(0.0, 0.0, 0.03, alpha);
}"#;

struct PointLight {
    pos: Vec2,
    radius: f32,
    color: Vec3,
    energy: f32,
    /// Distance to the first solid for each ray around the circle.
    distances: Vec<f32>,
}

/// A point light that does not move in the level. Its shadow fan is cast once
/// at startup; only the `light_seen` check runs per frame.
struct StaticLight {
    light: PointLight,
    seen_kind: &'static str,
    seen_point: Vec2,
}

/// Additive halo drawn around a light source. This is a cheap bloom-lite that
/// does not need a render-target pass.
struct Glow {
    pos: Vec2,
    radius: f32,
    color: Vec3,
    energy: f32,
}

pub struct Lighting {
    world: Option<Material>,
    additive: Option<Material>,
    mask: Option<Material>,
    vignette: Option<Material>,
    /// RGBA8 data texture: torch rays followed by up to four point-light fans.
    light_data: Image,
    light_data_texture: Texture2D,
    point_lights: Vec<StaticLight>,
    cave_rects: Vec<Vec4>,
    cave_count: usize,
    light_count: i32,
    light_pos: Vec<Vec2>,
    light_radius: Vec<f32>,
    light_color: Vec<Vec3>,
    light_energy: Vec<f32>,
    glows: Vec<Glow>,
    goal_points: Vec<Vec2>,
    ambient_min_y: f32,
    ambient_max_y: f32,
}

impl Lighting {
    pub fn new(level: &Level, static_world: &StaticWorld) -> Self {
        // Shader constants mirror the simulation vision; inject them so the
        // packed ray distances decode with the same range the CPU used.
        let world_fragment = WORLD_FRAGMENT
            .replace("__HALF_ANGLE__", &glsl_float(HALF_ANGLE))
            .replace("__VISION_RANGE__", &glsl_float(VISION_RANGE));
        let mask_fragment = mask_fragment_source();
        let world = load_material(
            ShaderSource::Glsl {
                vertex: VERTEX,
                fragment: &world_fragment,
            },
            MaterialParams {
                pipeline_params: PipelineParams {
                    color_blend: Some(BlendState::new(
                        Equation::Add,
                        BlendFactor::Value(BlendValue::SourceAlpha),
                        BlendFactor::OneMinusValue(BlendValue::SourceAlpha),
                    )),
                    alpha_blend: Some(BlendState::new(
                        Equation::Add,
                        BlendFactor::One,
                        BlendFactor::OneMinusValue(BlendValue::SourceAlpha),
                    )),
                    ..Default::default()
                },
                uniforms: world_uniforms(),
                textures: vec![String::from("light_data")],
            },
        )
        .map_err(|error| eprintln!("sky-view: world lighting material failed: {error:?}"))
        .ok();

        let mask = load_material(
            ShaderSource::Glsl {
                vertex: VERTEX,
                fragment: &mask_fragment,
            },
            MaterialParams {
                pipeline_params: PipelineParams {
                    color_blend: Some(BlendState::new(
                        Equation::Add,
                        BlendFactor::Value(BlendValue::SourceAlpha),
                        BlendFactor::OneMinusValue(BlendValue::SourceAlpha),
                    )),
                    alpha_blend: Some(BlendState::new(
                        Equation::Add,
                        BlendFactor::One,
                        BlendFactor::OneMinusValue(BlendValue::SourceAlpha),
                    )),
                    ..Default::default()
                },
                uniforms: mask_uniforms(),
                textures: vec![String::from("light_data")],
            },
        )
        .map_err(|error| eprintln!("sky-view: fog mask material failed: {error:?}"))
        .ok();

        let additive = load_material(
            ShaderSource::Glsl {
                vertex: VERTEX,
                fragment: ADDITIVE_FRAGMENT,
            },
            MaterialParams {
                pipeline_params: PipelineParams {
                    color_blend: Some(BlendState::new(
                        Equation::Add,
                        BlendFactor::Value(BlendValue::SourceAlpha),
                        BlendFactor::One,
                    )),
                    alpha_blend: Some(BlendState::new(
                        Equation::Add,
                        BlendFactor::Zero,
                        BlendFactor::One,
                    )),
                    ..Default::default()
                },
                uniforms: vec![],
                ..Default::default()
            },
        )
        .map_err(|error| eprintln!("sky-view: additive light material failed: {error:?}"))
        .ok();

        let vignette = load_material(
            ShaderSource::Glsl {
                vertex: VERTEX,
                fragment: VIGNETTE_FRAGMENT,
            },
            MaterialParams {
                pipeline_params: PipelineParams {
                    color_blend: Some(BlendState::new(
                        Equation::Add,
                        BlendFactor::Value(BlendValue::SourceAlpha),
                        BlendFactor::OneMinusValue(BlendValue::SourceAlpha),
                    )),
                    alpha_blend: Some(BlendState::new(
                        Equation::Add,
                        BlendFactor::One,
                        BlendFactor::OneMinusValue(BlendValue::SourceAlpha),
                    )),
                    ..Default::default()
                },
                uniforms: vec![
                    UniformDesc::new("screen_size", UniformType::Float2),
                    UniformDesc::new("strength", UniformType::Float1),
                ],
                ..Default::default()
            },
        )
        .map_err(|error| eprintln!("sky-view: vignette material failed: {error:?}"))
        .ok();

        let light_data =
            Image::gen_image_color(LIGHT_DATA_WIDTH as u16, 1, Color::new(0.0, 0.0, 0.0, 1.0));
        let light_data_texture = Texture2D::from_image(&light_data);
        light_data_texture.set_filter(FilterMode::Nearest);

        // The house lantern and cave crystal never move; cast their shadow
        // fans once instead of every frame.
        let mut point_lights = collect_static_lights(level);
        for entry in &mut point_lights {
            cast_point_light(static_world, &mut entry.light);
        }

        let cave_bounds = collect_cave_bounds(level);
        let cave_count = cave_bounds.len().min(MAX_CAVES);
        let mut cave_rects = Vec::with_capacity(MAX_CAVES);
        for &(min, max) in cave_bounds.iter().take(MAX_CAVES) {
            cave_rects.push(Vec4::new(min.x, min.y, max.x, max.y));
        }
        while cave_rects.len() < MAX_CAVES {
            cave_rects.push(Vec4::new(0.0, 0.0, 0.0, 0.0));
        }

        let goal_points: Vec<Vec2> = level
            .entities
            .iter()
            .filter_map(|entity| match entity {
                Entity::Goal { pos, .. } => Some(vec2(pos.x, pos.y)),
                _ => None,
            })
            .collect();

        Self {
            world,
            additive,
            mask,
            vignette,
            light_data,
            light_data_texture,
            point_lights,
            cave_rects,
            cave_count,
            light_count: 0,
            light_pos: vec![Vec2::new(0.0, 0.0); MAX_LIGHTS],
            light_radius: vec![0.0; MAX_LIGHTS],
            light_color: vec![Vec3::new(0.0, 0.0, 0.0); MAX_LIGHTS],
            light_energy: vec![0.0; MAX_LIGHTS],
            glows: Vec::new(),
            goal_points,
            ambient_min_y: level.world.bounds.min.y,
            ambient_max_y: level.world.bounds.max.y,
        }
    }

    /// Rebuild the data texture and activate the world material.
    pub fn begin_world(
        &mut self,
        sim: &Sim,
        camera: &Camera,
        dynamic_lights: bool,
        torch_on: bool,
        moon_light: f32,
    ) {
        self.prepare(sim, dynamic_lights);

        let Some(material) = &self.world else {
            return;
        };
        let physical = physical_screen_size();
        material.set_uniform("screen_size", physical);
        material.set_uniform("viewport", camera.viewport);
        material.set_uniform("camera_center", camera.center);
        material.set_uniform("camera_zoom", camera.zoom);
        material.set_uniform("ambient_sky", AMBIENT_SKY * moon_light);
        material.set_uniform("ambient_ground", AMBIENT_GROUND * moon_light);
        material.set_uniform("level_min_y", self.ambient_min_y);
        material.set_uniform("level_max_y", self.ambient_max_y);
        material.set_uniform("cave_ambient", CAVE_AMBIENT);
        material.set_uniform("cave_count", self.cave_count as i32);
        material.set_uniform_array("cave_rects", &self.cave_rects);

        let player = sim.player();
        let torch_on = torch_on && player.alive;
        let time = sim.tick() as f32 / 60.0;
        let flicker = 1.0
            + 0.055 * (time * 9.0).sin()
            + 0.030 * (time * 17.0 + 1.3).sin()
            + 0.018 * (time * 33.0 + 0.7).sin();
        material.set_uniform("torch_active", if torch_on { 1.0f32 } else { 0.0f32 });
        material.set_uniform("torch_origin", vec2(player.pos.x, player.pos.y));
        material.set_uniform("torch_facing", player.facing);
        material.set_uniform(
            "torch_range",
            TORCH_RANGE * (1.0 + 0.015 * (time * 5.0).sin()),
        );
        material.set_uniform("torch_energy", TORCH_ENERGY * flicker);
        material.set_uniform("torch_rgb", TORCH_RGB);
        material.set_uniform("torch_edge_rgb", TORCH_EDGE_RGB);
        material.set_uniform("torch_softness", TORCH_SOFTNESS);
        material.set_uniform("point_softness", POINT_SOFTNESS);
        material.set_uniform("self_radius", SELF_RADIUS);

        material.set_uniform("light_count", self.light_count);
        material.set_uniform_array("light_pos", &self.light_pos);
        material.set_uniform_array("light_radius", &self.light_radius);
        material.set_uniform_array("light_color", &self.light_color);
        material.set_uniform_array("light_energy", &self.light_energy);
        material.set_texture("light_data", self.light_data_texture.clone());
        gl_use_material(material);
    }

    pub fn end_world(&self) {
        if self.world.is_some() {
            gl_use_default_material();
        }
    }

    /// Darken everything outside the player's vision cone with a full-screen
    /// pass. Uses the torch-ray block of the same data texture.
    pub fn draw_fog(&self, sim: &Sim, camera: &Camera) {
        let Some(material) = &self.mask else {
            return;
        };
        let player = sim.player();
        let physical = physical_screen_size();
        material.set_uniform("screen_size", physical);
        material.set_uniform("viewport", camera.viewport);
        material.set_uniform(
            "player_screen",
            camera.world_to_screen(vec2(player.pos.x, player.pos.y)),
        );
        material.set_uniform("camera_zoom", camera.zoom);
        material.set_uniform("facing_angle", player.facing);
        material.set_uniform("active", if player.alive { 1.0f32 } else { 0.0f32 });
        material.set_uniform("show_self", if player.alive { 1.0f32 } else { 0.0f32 });
        material.set_uniform("self_radius", SELF_RADIUS);
        material.set_uniform("half_angle", HALF_ANGLE);
        material.set_uniform("edge_softness", EDGE_SOFTNESS);
        material.set_texture("light_data", self.light_data_texture.clone());
        gl_use_material(material);
        draw_rectangle(0.0, 0.0, screen_width(), screen_height(), WHITE);
        gl_use_default_material();
    }

    pub fn begin_additive(&self) {
        if let Some(material) = &self.additive {
            gl_use_material(material);
        }
    }

    pub fn end_additive(&self) {
        if self.additive.is_some() {
            gl_use_default_material();
        }
    }

    pub fn additive_active(&self) -> bool {
        self.additive.is_some()
    }

    /// Additive halos around active lights and emissive objects. Cheap
    /// bloom-lite without a render-target pass.
    pub fn draw_glows(&self, camera: &Camera) {
        if self.glows.is_empty() || self.additive.is_none() {
            return;
        }

        self.begin_additive();
        for glow in &self.glows {
            let center = camera.world_to_screen(glow.pos);
            let radius = glow.radius * camera.zoom;
            for band in 0..6 {
                let t = band as f32 / 5.0;
                let alpha = 0.030 * glow.energy * (1.0 - t * 0.5);
                draw_circle(
                    center.x,
                    center.y,
                    radius * (1.0 - t * 0.7),
                    Color::new(glow.color.x, glow.color.y, glow.color.z, alpha),
                );
            }
        }
        self.end_additive();
    }

    /// Subtle blue-black vignette over the game view (not the HUD).
    pub fn draw_vignette(&self) {
        let Some(material) = &self.vignette else {
            return;
        };
        material.set_uniform("screen_size", physical_screen_size());
        material.set_uniform("strength", VIGNETTE_STRENGTH);
        gl_use_material(material);
        draw_rectangle(0.0, 0.0, screen_width(), screen_height(), WHITE);
        gl_use_default_material();
    }

    fn prepare(&mut self, sim: &Sim, dynamic_lights: bool) {
        let player = sim.player();
        let time = sim.tick() as f32 / 60.0;

        // Dense render-only torch rays. Gameplay still uses the simulation's
        // 128 rays, but the visual cone and shadows get a smoother fan.
        if player.alive {
            let origin = sky_sim::Vec2::new(player.pos.x, player.pos.y);
            let step = (2.0 * HALF_ANGLE) / (RENDER_RAYS - 1) as f32;
            let start = player.facing - HALF_ANGLE;
            let world = sim.static_world();
            for index in 0..RENDER_RAYS {
                let angle = start + step * index as f32;
                let direction = sky_sim::Vec2::new(angle.cos(), angle.sin());
                let distance = world
                    .raycast(origin, direction, VISION_RANGE)
                    .unwrap_or(VISION_RANGE);
                pack_distance(&mut self.light_data, index, distance);
            }
        }

        self.glows.clear();
        let mut active = 0usize;

        for entry in &self.point_lights {
            if active >= MAX_LIGHTS || !light_seen(sim, entry.seen_kind, entry.seen_point) {
                continue;
            }

            let light = &entry.light;
            let animation = match entry.seen_kind {
                "house" => 0.94 + 0.06 * (time * 7.3).sin(),
                "cave" => 0.90 + 0.10 * (time * 2.1 + 0.7).sin(),
                _ => 1.0,
            };
            self.light_pos[active] = light.pos;
            self.light_radius[active] = light.radius;
            self.light_color[active] = light.color;
            self.light_energy[active] = light.energy * animation;
            for (ray, &distance) in light.distances.iter().enumerate().take(POINT_LIGHT_RAYS) {
                let index = RENDER_RAYS + active * POINT_LIGHT_RAYS + ray;
                pack_distance(&mut self.light_data, index, distance);
            }
            self.glows.push(Glow {
                pos: light.pos,
                radius: light.radius * 0.75,
                color: light.color,
                energy: light.energy * animation,
            });
            active += 1;
        }

        // Dynamic weapon lights: a flying fireball, its explosion, and the
        // laser muzzle glow. These share the same slots as static lights.
        if dynamic_lights {
            let world = sim.static_world();
            let mut dynamic: Vec<PointLight> = Vec::new();
            for goblin in sim.goblins().all() {
                if !goblin.has_torch {
                    continue;
                }
                let flicker = 1.0
                    + 0.05 * (time * 9.0 + goblin.entity_id as f32).sin()
                    + 0.025 * (time * 19.0 + goblin.entity_id as f32).sin();
                dynamic.push(PointLight {
                    pos: vec2(goblin.pos.x + 16.0 * goblin.facing, goblin.pos.y - 36.0),
                    radius: GOBLIN_TORCH_RADIUS,
                    color: GOBLIN_TORCH_RGB,
                    energy: GOBLIN_TORCH_ENERGY * flicker,
                    distances: Vec::new(),
                });
            }
            for fireball in sim.gameplay().fireballs() {
                let fade = if fireball.exploded {
                    fireball.explosion_fade()
                } else {
                    1.0
                };
                let (radius, energy, color) = fireball_light(fireball.exploded, fade);
                if energy > 0.01 {
                    dynamic.push(PointLight {
                        pos: vec2(fireball.pos.x, fireball.pos.y),
                        radius,
                        color,
                        energy,
                        distances: Vec::new(),
                    });
                }
            }
            for laser in sim.gameplay().lasers() {
                let energy = 0.55 * laser.alpha();
                if energy > 0.01 {
                    dynamic.push(PointLight {
                        pos: vec2(laser.origin.x, laser.origin.y),
                        radius: 96.0,
                        color: Vec3::new(0.56, 0.965, 1.0),
                        energy,
                        distances: Vec::new(),
                    });
                }
            }
            for light in &mut dynamic {
                if active >= MAX_LIGHTS {
                    break;
                }
                cast_point_light(world, light);
                self.light_pos[active] = light.pos;
                self.light_radius[active] = light.radius;
                self.light_color[active] = light.color;
                self.light_energy[active] = light.energy;
                for (ray, &distance) in light.distances.iter().enumerate().take(POINT_LIGHT_RAYS) {
                    let index = RENDER_RAYS + active * POINT_LIGHT_RAYS + ray;
                    pack_distance(&mut self.light_data, index, distance);
                }
                self.glows.push(Glow {
                    pos: light.pos,
                    radius: light.radius * 0.55,
                    color: light.color,
                    energy: light.energy,
                });
                active += 1;
            }
        }

        for slot in active..MAX_LIGHTS {
            self.light_radius[slot] = 0.0;
            self.light_energy[slot] = 0.0;
        }
        self.light_count = active as i32;

        for coin in sim.gameplay().coins() {
            if !coin.taken {
                self.glows.push(Glow {
                    pos: vec2(coin.pos.x, coin.pos.y),
                    radius: 12.0,
                    color: Vec3::new(1.0, 0.792, 0.322),
                    energy: 0.55,
                });
            }
        }
        for &pos in &self.goal_points {
            self.glows.push(Glow {
                pos,
                radius: 22.0,
                color: Vec3::new(1.0, 0.459, 0.4),
                energy: 0.5,
            });
        }

        self.light_data_texture.update(&self.light_data);
    }
}

fn mask_fragment_source() -> String {
    MASK_FRAGMENT
        .replace("__VISION_RANGE__", &glsl_float(VISION_RANGE))
        .replace("__VISION_FEATHER__", &glsl_float(VISION_FEATHER))
        .replace("__VISION_FADE_START__", &glsl_float(VISION_FADE_START))
}

fn physical_screen_size() -> Vec2 {
    let dpi = screen_dpi_scale();
    vec2(screen_width() * dpi, screen_height() * dpi)
}

fn world_uniforms() -> Vec<UniformDesc> {
    vec![
        UniformDesc::new("screen_size", UniformType::Float2),
        UniformDesc::new("viewport", UniformType::Float2),
        UniformDesc::new("camera_center", UniformType::Float2),
        UniformDesc::new("camera_zoom", UniformType::Float1),
        UniformDesc::new("ambient_sky", UniformType::Float3),
        UniformDesc::new("ambient_ground", UniformType::Float3),
        UniformDesc::new("level_min_y", UniformType::Float1),
        UniformDesc::new("level_max_y", UniformType::Float1),
        UniformDesc::new("cave_ambient", UniformType::Float3),
        UniformDesc::new("cave_count", UniformType::Int1),
        UniformDesc::new("cave_rects", UniformType::Float4).array(MAX_CAVES),
        UniformDesc::new("torch_active", UniformType::Float1),
        UniformDesc::new("torch_origin", UniformType::Float2),
        UniformDesc::new("torch_facing", UniformType::Float1),
        UniformDesc::new("torch_range", UniformType::Float1),
        UniformDesc::new("torch_energy", UniformType::Float1),
        UniformDesc::new("torch_rgb", UniformType::Float3),
        UniformDesc::new("torch_edge_rgb", UniformType::Float3),
        UniformDesc::new("torch_softness", UniformType::Float1),
        UniformDesc::new("point_softness", UniformType::Float1),
        UniformDesc::new("self_radius", UniformType::Float1),
        UniformDesc::new("light_count", UniformType::Int1),
        UniformDesc::new("light_pos", UniformType::Float2).array(MAX_LIGHTS),
        UniformDesc::new("light_radius", UniformType::Float1).array(MAX_LIGHTS),
        UniformDesc::new("light_color", UniformType::Float3).array(MAX_LIGHTS),
        UniformDesc::new("light_energy", UniformType::Float1).array(MAX_LIGHTS),
    ]
}

fn mask_uniforms() -> Vec<UniformDesc> {
    vec![
        UniformDesc::new("screen_size", UniformType::Float2),
        UniformDesc::new("viewport", UniformType::Float2),
        UniformDesc::new("player_screen", UniformType::Float2),
        UniformDesc::new("camera_zoom", UniformType::Float1),
        UniformDesc::new("facing_angle", UniformType::Float1),
        UniformDesc::new("active", UniformType::Float1),
        UniformDesc::new("show_self", UniformType::Float1),
        UniformDesc::new("self_radius", UniformType::Float1),
        UniformDesc::new("half_angle", UniformType::Float1),
        UniformDesc::new("edge_softness", UniformType::Float1),
    ]
}

/// Store a distance as a normalised 16-bit value across two RGBA8 channels.
/// GLSL floats need a decimal point; Rust's `Debug` keeps the shortest
/// round-tripping form and prints `1200.0` rather than the integer `1200`.
fn glsl_float(value: f32) -> String {
    format!("{value:?}")
}

/// Radius, energy and colour of the fireball's dynamic light.
fn fireball_light(exploded: bool, fade: f32) -> (f32, f32, Vec3) {
    if exploded {
        (
            FIREBALL_FLASH_RADIUS,
            FIREBALL_FLASH_ENERGY * fade,
            Vec3::new(1.0, 0.55, 0.25),
        )
    } else {
        (
            FIREBALL_LIGHT_RADIUS,
            FIREBALL_LIGHT_ENERGY,
            Vec3::new(1.0, 0.62, 0.30),
        )
    }
}

fn pack_distance(image: &mut Image, index: usize, distance: f32) {
    let normalized = (distance / VISION_RANGE).clamp(0.0, 1.0);
    let value = (normalized * 65535.0).round() as u32;
    let offset = index * 4;
    if offset + 3 < image.bytes.len() {
        image.bytes[offset] = (value >> 8) as u8;
        image.bytes[offset + 1] = (value & 0xff) as u8;
        image.bytes[offset + 2] = 0;
        image.bytes[offset + 3] = 255;
    }
}

/// Static point lights in the level. Their shadow fans do not depend on sim
/// state, so `Lighting::new` casts them once.
fn collect_static_lights(level: &Level) -> Vec<StaticLight> {
    let mut lights = Vec::new();
    for entity in &level.entities {
        match entity {
            Entity::House { pos, height, .. } => {
                let base = vec2(pos.x, pos.y);
                lights.push(StaticLight {
                    light: PointLight {
                        pos: base + vec2(0.0, -height + 70.0),
                        radius: 256.0,
                        color: LANTERN_RGB,
                        energy: 0.82,
                        distances: Vec::new(),
                    },
                    seen_kind: "house",
                    seen_point: base,
                });
            }
            Entity::Cave { pos, width, .. } => {
                let base = vec2(pos.x, pos.y);
                lights.push(StaticLight {
                    light: PointLight {
                        pos: base + vec2(width * 0.18, -20.0),
                        radius: 115.0,
                        color: CRYSTAL_RGB,
                        energy: 0.5,
                        distances: Vec::new(),
                    },
                    seen_kind: "cave",
                    seen_point: base,
                });
            }
            _ => {}
        }
    }
    lights
}

/// Cave tunnel footprint in world space. The shader checks only these
/// rectangles instead of walking every level entity per fragment.
fn collect_cave_bounds(level: &Level) -> Vec<(Vec2, Vec2)> {
    let mut bounds = Vec::new();
    for entity in &level.entities {
        if let Entity::CaveTunnel {
            pos, width, height, ..
        } = entity
        {
            bounds.push((
                vec2(pos.x - width * 0.5, pos.y - height),
                vec2(pos.x + width * 0.5, pos.y),
            ));
        }
    }
    bounds
}

/// Cast a full ring of rays so the light can be clipped by geometry.
fn cast_point_light(world: &StaticWorld, light: &mut PointLight) {
    light.distances.clear();
    light.distances.reserve(POINT_LIGHT_RAYS);
    let origin = sky_sim::Vec2::new(light.pos.x, light.pos.y);
    for index in 0..POINT_LIGHT_RAYS {
        let angle =
            -std::f32::consts::PI + std::f32::consts::TAU * index as f32 / POINT_LIGHT_RAYS as f32;
        let direction = sky_sim::Vec2::new(angle.cos(), angle.sin());
        let distance = world
            .raycast(origin, direction, light.radius)
            .unwrap_or(light.radius);
        light.distances.push(distance);
    }
}

fn light_seen(sim: &Sim, kind: &str, base: Vec2) -> bool {
    let point = sky_sim::Vec2::new(base.x, base.y - 1.0);
    sim.fog_memory()
        .entries()
        .iter()
        .any(|entry| entry.kind == kind && entry.seen && entry.bounds.contains_point(point))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn packed_distances_round_trip_with_subpixel_error() {
        let mut image =
            Image::gen_image_color(LIGHT_DATA_WIDTH as u16, 1, Color::new(0.0, 0.0, 0.0, 1.0));
        for (index, distance) in [0.0, 1.0, 260.0, 520.0, VISION_RANGE].iter().enumerate() {
            pack_distance(&mut image, index, *distance);
            let hi = image.bytes[index * 4] as u32;
            let lo = image.bytes[index * 4 + 1] as u32;
            let decoded = (hi * 256 + lo) as f32 / 65535.0 * VISION_RANGE;
            assert!(
                (decoded - distance).abs() < 0.1,
                "packed {distance} became {decoded}"
            );
        }
    }

    #[test]
    fn mask_shader_injects_the_distance_fade() {
        let source = mask_fragment_source();
        assert!(
            !source.contains("__VISION_"),
            "mask shader still has an unreplaced constant"
        );
        assert!(
            source.contains(
                "smoothstep(\n            VISION_RANGE * VISION_FADE_START, VISION_RANGE, dist)"
            ),
            "mask shader should fade visibility with distance"
        );
        const { assert!(VISION_FADE_START > 0.0 && VISION_FADE_START < 1.0) };
    }

    #[test]
    fn fireball_lights_the_ground_around_it() {
        let (flight_radius, flight_energy, _) = fireball_light(false, 1.0);
        assert!(
            flight_radius >= 200.0,
            "flying fireball light should reach the ground: {flight_radius}"
        );
        assert!(
            flight_energy >= 1.2,
            "flying fireball should be brighter than before: {flight_energy}"
        );

        let (flash_radius, flash_energy, _) = fireball_light(true, 1.0);
        assert!(flash_radius > flight_radius);
        assert!(flash_energy > flight_energy);

        let (_, faded_energy, _) = fireball_light(true, 0.25);
        assert!(faded_energy < flash_energy);
    }

    #[test]
    fn moonlight_is_weak_and_cold_and_does_not_light_the_cave() {
        for ambient in [AMBIENT_GROUND, AMBIENT_SKY] {
            assert!(
                ambient.z > ambient.x,
                "moonlight should be cool: {ambient:?}"
            );
            assert!(
                ambient.length() < 0.4,
                "moonlight should be weak: {ambient:?}"
            );
        }

        let level = Level::from_path(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../../levels/level1.json"
        ))
        .expect("level1.json should load");

        let bounds = collect_cave_bounds(&level);
        assert!(!bounds.is_empty(), "level1 should have a cave tunnel");
        let (min, max) = bounds[0];
        assert!(min.y < max.y && min.x < max.x);
        assert_eq!(CAVE_AMBIENT, Vec3::ZERO);
    }

    #[test]
    fn static_lights_are_collected_from_level1() {
        let level = Level::from_path(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../../levels/level1.json"
        ))
        .expect("level1.json should load");
        let lights = collect_static_lights(&level);
        assert_eq!(lights.len(), 2, "level1 has a lantern and a crystal");
        assert!(lights.iter().any(|light| light.seen_kind == "house"));
        assert!(lights.iter().any(|light| light.seen_kind == "cave"));
    }
}
