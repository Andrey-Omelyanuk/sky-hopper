//! Approximated 2D lighting for the M3.5 pass.
//!
//! Godot uses `CanvasModulate` for the night tint, `PointLight2D` for the
//! player torch / house lantern / cave crystal, and `LightOccluder2D` for
//! shadows. Macroquad has no 2D light nodes, so we build a small screen-space
//! light map on the CPU and multiply world geometry by it in a shader:
//!
//! * the sky/backdrop is drawn normally and is never brightened by lights;
//! * ambient moonlight keeps unlit geometry dim but readable;
//! * the torch cone reuses the simulation's vision distances, so walls and
//!   platforms clip the light like the FOV overlay;
//! * the house lantern and cave crystal are radial lights, enabled only after
//!   their object has been seen by the player;
//! * each point light casts a full 360° ring of shadow rays, so walls, the
//!   house/cave shell and the ceiling block it instead of letting it shine
//!   through geometry.

use macroquad::miniquad::{
    BlendFactor, BlendState, BlendValue, Equation, PipelineParams, UniformDesc, UniformType,
};
use macroquad::prelude::*;
use macroquad::window::screen_dpi_scale;
use sky_sim::level::Entity;
use sky_sim::vision::HALF_ANGLE;
use sky_sim::{Level, Sim, StaticWorld};

use crate::camera::Camera;
use crate::overlay::{distance_at, edge_visibility, wrap_angle};

const LIGHT_VERTEX: &str = r#"#version 100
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
uniform sampler2D light_map;
uniform vec2 screen_size;

void main() {
    vec2 screen_uv = gl_FragCoord.xy / screen_size;
    screen_uv.y = 1.0 - screen_uv.y;
    vec3 light = texture2D(light_map, screen_uv).rgb;
    gl_FragColor = vec4(color.rgb * texture2D(Texture, uv).rgb * light, color.a);
}"#;

const ADDITIVE_FRAGMENT: &str = r#"#version 100
precision mediump float;

varying lowp vec4 color;
varying lowp vec2 uv;

uniform sampler2D Texture;

void main() {
    gl_FragColor = color * texture2D(Texture, uv);
}"#;

const LIGHT_MAP_WIDTH: usize = 320;
const LIGHT_MAP_HEIGHT: usize = 180;
/// Torch range from `scripts/vision.gd` (`range_px = 520`).
const TORCH_RANGE: f32 = 520.0;
/// Visibility halo radius from `Vision.get_self_radius()`: range * 0.06.
const SELF_RADIUS: f32 = TORCH_RANGE * 0.06;
const TORCH_ENERGY: f32 = 1.5;
const TORCH_RGB: Vec3 = Vec3::new(1.0, 0.78, 0.52);
/// Weak cold moonlight outside the cave.
const AMBIENT: Vec3 = Vec3::new(0.10, 0.14, 0.22);
/// Moonlight does not reach the underground cave; the torch and crystals are
/// the only lights there.
const CAVE_AMBIENT: Vec3 = Vec3::ZERO;
const LANTERN_RGB: Vec3 = Vec3::new(1.0, 0.74, 0.42);
const CRYSTAL_RGB: Vec3 = Vec3::new(0.498, 0.91, 1.0);
/// Angular resolution of the point-light shadow fans.
const POINT_LIGHT_RAYS: usize = 256;
/// World-space softness of a point-light shadow edge.
const SHADOW_SOFTNESS: f32 = 6.0;

struct PointLight {
    pos: Vec2,
    radius: f32,
    color: Vec3,
    energy: f32,
    /// Distance to the first solid for each ray around the circle.
    distances: Vec<f32>,
}

struct Torch {
    origin: Vec2,
    facing: f32,
    /** Copy of the simulation ray distances for this frame. */
    distances: Vec<f32>,
}

pub struct Lighting {
    world: Option<Material>,
    additive: Option<Material>,
    light_map: Texture2D,
    image: Image,
    physical: Vec2,
    point_lights: Vec<PointLight>,
}

impl Lighting {
    pub fn new() -> Self {
        let world = load_material(
            ShaderSource::Glsl {
                vertex: LIGHT_VERTEX,
                fragment: WORLD_FRAGMENT,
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
                uniforms: vec![UniformDesc::new("screen_size", UniformType::Float2)],
                textures: vec![String::from("light_map")],
            },
        )
        .map_err(|error| eprintln!("sky-view: world lighting material failed: {error:?}"))
        .ok();

        let additive = load_material(
            ShaderSource::Glsl {
                vertex: LIGHT_VERTEX,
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

        let image = Image::gen_image_color(
            LIGHT_MAP_WIDTH as u16,
            LIGHT_MAP_HEIGHT as u16,
            Color::new(AMBIENT.x, AMBIENT.y, AMBIENT.z, 1.0),
        );
        let light_map = Texture2D::from_image(&image);
        light_map.set_filter(FilterMode::Linear);

        Self {
            world,
            additive,
            light_map,
            image,
            physical: vec2(1.0, 1.0),
            point_lights: Vec::new(),
        }
    }

    /// Rebuild the light map for the current camera/player/level state and
    /// activate the world material.
    pub fn begin_world(&mut self, level: &Level, sim: &Sim, camera: &Camera) {
        self.rebuild(level, sim, camera);

        if let Some(material) = &self.world {
            let dpi = screen_dpi_scale();
            self.physical = vec2(screen_width() * dpi, screen_height() * dpi);
            material.set_uniform("screen_size", self.physical);
            material.set_texture("light_map", self.light_map.clone());
            gl_use_material(material);
        }
    }

    pub fn end_world(&self) {
        if self.world.is_some() {
            gl_use_default_material();
        }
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

    fn rebuild(&mut self, level: &Level, sim: &Sim, camera: &Camera) {
        self.collect_point_lights(level, sim);
        let torch = torch_state(sim);

        let viewport = camera.viewport;
        let width = LIGHT_MAP_WIDTH;
        let height = LIGHT_MAP_HEIGHT;
        let data = self.image.get_image_data_mut();

        for y in 0..height {
            for x in 0..width {
                let u = (x as f32 + 0.5) / width as f32;
                let v = (y as f32 + 0.5) / height as f32;
                let world = camera.screen_to_world(vec2(u * viewport.x, v * viewport.y));

                let mut light = Self::ambient_at(level, world);
                if let Some(torch) = &torch {
                    light += torch_light(torch, world);
                }
                for point in &self.point_lights {
                    let amount = point_light_amount(point, world);
                    if amount > 0.0 {
                        light += point.color * (amount * point.energy);
                    }
                }

                let color = Color::new(light.x.min(1.6), light.y.min(1.6), light.z.min(1.6), 1.0);
                data[y * width + x] = color.into();
            }
        }

        self.light_map.update(&self.image);
    }

    fn ambient_at(level: &Level, world: Vec2) -> Vec3 {
        for entity in &level.entities {
            let Entity::CaveTunnel {
                pos, width, height, ..
            } = entity
            else {
                continue;
            };
            let left = pos.x - width * 0.5;
            let right = pos.x + width * 0.5;
            let top = pos.y - height;
            let bottom = pos.y;
            if world.x >= left && world.x <= right && world.y >= top && world.y <= bottom {
                return CAVE_AMBIENT;
            }
        }
        AMBIENT
    }

    fn collect_point_lights(&mut self, level: &Level, sim: &Sim) {
        self.point_lights.clear();

        for entity in &level.entities {
            match entity {
                Entity::House { pos, height, .. } => {
                    let base = vec2(pos.x, pos.y);
                    if light_seen(sim, "house", base) {
                        self.point_lights.push(PointLight {
                            pos: base + vec2(0.0, -height + 70.0),
                            radius: 256.0,
                            color: LANTERN_RGB,
                            energy: 0.82,
                            distances: Vec::new(),
                        });
                    }
                }
                Entity::Cave { pos, width, .. } => {
                    let base = vec2(pos.x, pos.y);
                    if light_seen(sim, "cave", base) {
                        self.point_lights.push(PointLight {
                            pos: base + vec2(width * 0.18, -20.0),
                            radius: 115.0,
                            color: CRYSTAL_RGB,
                            energy: 0.5,
                            distances: Vec::new(),
                        });
                    }
                }
                _ => {}
            }
        }

        let world = sim.static_world();
        for light in &mut self.point_lights {
            cast_point_light(world, light);
        }
    }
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

/// Radially attenuated light with soft shadow occlusion at the first wall.
fn point_light_amount(point: &PointLight, world: Vec2) -> f32 {
    let delta = world - point.pos;
    let distance = delta.length();
    if distance >= point.radius {
        return 0.0;
    }
    let wall = circle_distance_at(&point.distances, delta.y.atan2(delta.x));
    let occlusion = 1.0 - smoothstep(wall, wall + SHADOW_SOFTNESS, distance);
    radial_falloff(distance / point.radius) * occlusion
}

/// Interpolate a 360° ray fan. Ray `i` points at `-PI + TAU * i / n`.
fn circle_distance_at(distances: &[f32], angle: f32) -> f32 {
    let count = distances.len();
    if count == 0 {
        return 0.0;
    }
    if count == 1 {
        return distances[0];
    }

    let wrapped = wrap_angle(angle);
    let t = (wrapped + std::f32::consts::PI) / std::f32::consts::TAU * count as f32;
    let base = t.floor();
    let index0 = (base as isize).rem_euclid(count as isize) as usize;
    let index1 = (index0 + 1) % count;
    let frac = t - base;
    distances[index0] * (1.0 - frac) + distances[index1] * frac
}

fn torch_light(torch: &Torch, world: Vec2) -> Vec3 {
    let delta = world - torch.origin;
    let distance = delta.length();
    if distance >= TORCH_RANGE {
        return Vec3::ZERO;
    }

    let mut amount = 0.0;
    let rel = wrap_angle(delta.y.atan2(delta.x) - torch.facing);
    if rel.abs() <= HALF_ANGLE {
        let wall = distance_at(&torch.distances, HALF_ANGLE, rel);
        let occlusion = 1.0 - smoothstep(wall, wall + 6.0, distance);
        let edge = edge_visibility(rel, HALF_ANGLE, 0.45);
        let radial = torch_falloff(distance / TORCH_RANGE);
        amount = radial * edge * occlusion;
    }

    // Small halo around the player, matching the near-glow in the torch texture.
    let near = 1.0 - smoothstep(SELF_RADIUS * 0.8, SELF_RADIUS, distance);
    amount = amount.max(near * 0.55);

    TORCH_RGB * (amount * TORCH_ENERGY)
}

fn torch_state(sim: &Sim) -> Option<Torch> {
    let player = sim.player();
    if !player.alive {
        return None;
    }
    Some(Torch {
        origin: vec2(player.pos.x, player.pos.y),
        facing: player.facing,
        distances: sim.vision_distances().to_vec(),
    })
}

fn light_seen(sim: &Sim, kind: &str, base: Vec2) -> bool {
    let point = sky_sim::Vec2::new(base.x, base.y - 1.0);
    sim.fog_memory()
        .entries()
        .iter()
        .any(|entry| entry.kind == kind && entry.seen && entry.bounds.contains_point(point))
}

/// Torch texture falloff: full brightness to 65% of the range, then a linear
/// fade to zero. Mirrors `_build_cone_texture()` in `scripts/vision.gd`.
fn torch_falloff(t: f32) -> f32 {
    let fade = if t <= 0.65 {
        1.0
    } else {
        ((1.0 - t) / 0.35).clamp(0.0, 1.0)
    };
    let core = 0.45 + 0.55 * (1.0 - t);
    fade * core
}

/// Godot's `light_radial.tres`: 1.0 at the centre, 0.55 at 42%, 0 at the edge.
fn radial_falloff(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    if t <= 0.42 {
        1.0 - (1.0 - 0.55) * (t / 0.42)
    } else {
        0.55 * (1.0 - (t - 0.42) / 0.58)
    }
}

fn smoothstep(edge0: f32, edge1: f32, x: f32) -> f32 {
    if edge1 <= edge0 {
        return if x < edge0 { 0.0 } else { 1.0 };
    }
    let t = ((x - edge0) / (edge1 - edge0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn radial_falloff_matches_the_godot_gradient() {
        assert!((radial_falloff(0.0) - 1.0).abs() < 0.001);
        assert!((radial_falloff(0.42) - 0.55).abs() < 0.001);
        assert!(radial_falloff(1.0).abs() < 0.001);
    }

    #[test]
    fn torch_fades_out_at_its_range() {
        assert!((torch_falloff(0.0) - 1.0).abs() < 0.001);
        assert!(torch_falloff(1.0).abs() < 0.001);
        assert!(torch_falloff(0.8) < torch_falloff(0.4));
    }

    #[test]
    fn circle_distance_at_wraps_and_interpolates() {
        // Rays at -PI, -PI/2, 0, PI/2.
        let distances = [10.0, 20.0, 30.0, 40.0];
        assert!((circle_distance_at(&distances, 0.0) - 30.0).abs() < 1e-3);
        assert!((circle_distance_at(&distances, -std::f32::consts::PI) - 10.0).abs() < 1e-3);
        assert!((circle_distance_at(&distances, std::f32::consts::PI) - 10.0).abs() < 1e-3);
        assert!((circle_distance_at(&distances, std::f32::consts::FRAC_PI_2) - 40.0).abs() < 1e-3);
    }

    #[test]
    fn moonlight_is_cold_and_weak() {
        let ambient = AMBIENT;
        assert!(
            ambient.z > ambient.x,
            "moonlight should be cool: {ambient:?}"
        );
        assert!(
            ambient.length() < 0.4,
            "moonlight should be weak: {ambient:?}"
        );
    }

    #[test]
    fn moonlight_does_not_light_the_cave() {
        let level = Level::from_path(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../../levels/level1.json"
        ))
        .expect("level1.json should load");

        assert_eq!(
            Lighting::ambient_at(&level, vec2(1200.0, 800.0)),
            CAVE_AMBIENT
        );
        assert_eq!(Lighting::ambient_at(&level, vec2(1200.0, 600.0)), AMBIENT);
    }

    #[test]
    fn point_light_is_blocked_by_a_wall() {
        use sky_sim::{Bounds, Entity, LevelWorld, Point};

        let level = Level {
            format: 1,
            name: "light_test".to_string(),
            world: LevelWorld {
                bounds: Bounds {
                    min: Point::new(-500.0, -500.0),
                    max: Point::new(500.0, 500.0),
                },
                kill_plane_y: 1000.0,
                gravity: 1500.0,
            },
            player_spawn: Point::new(0.0, 0.0),
            entities: vec![Entity::Platform {
                name: "Wall".to_string(),
                pos: Point::new(100.0, 0.0),
                size: Point::new(20.0, 200.0),
                casts_shadow: true,
            }],
        };
        let world = StaticWorld::from_level(&level);
        let mut light = PointLight {
            pos: vec2(0.0, 0.0),
            radius: 200.0,
            color: Vec3::ONE,
            energy: 1.0,
            distances: Vec::new(),
        };
        cast_point_light(&world, &mut light);

        assert!(
            point_light_amount(&light, vec2(50.0, 0.0)) > 0.1,
            "the point in front of the wall should be lit"
        );
        assert!(
            point_light_amount(&light, vec2(150.0, 0.0)) < 0.001,
            "the point behind the wall should be dark"
        );
        assert!(
            point_light_amount(&light, vec2(0.0, 150.0)) > 0.1,
            "the clear direction should stay lit"
        );
    }
}
