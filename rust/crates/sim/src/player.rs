//! Player movement, ported from `scripts/player.gd`.
//!
//! The numbers match the Godot exports so both versions can replay the same
//! input and be compared. Collision is a deterministic AABB solver; there is
//! no rigid-body simulation yet because every solid in the level is a box.

use glam::Vec2;

use crate::geometry::Rect;
use crate::input::InputFrame;
use crate::inventory::Inventory;
use crate::level::Level;
use crate::world::StaticWorld;

pub const PLAYER_SIZE: Vec2 = Vec2::new(20.0, 30.0);
/// Time from a spider bite until the poison kills the player.
pub const POISON_DURATION: f32 = 1.0;

/// Small gap left after a horizontal push so the player does not stick to walls.
const CONTACT_EPS: f32 = 0.01;

#[derive(Debug, Clone)]
pub struct MovementConfig {
    pub move_speed: f32,
    pub acceleration: f32,
    pub friction: f32,
    pub jump_velocity: f32,
    pub gravity: f32,
    pub fall_gravity_multiplier: f32,
    pub max_fall_speed: f32,
    pub coyote_time: f32,
    pub jump_buffer_time: f32,
    pub floor_snap_length: f32,
    pub kill_plane_y: f32,
}

impl Default for MovementConfig {
    fn default() -> Self {
        Self {
            move_speed: 280.0,
            acceleration: 2400.0,
            friction: 2800.0,
            jump_velocity: -650.0,
            gravity: 1500.0,
            fall_gravity_multiplier: 1.35,
            max_fall_speed: 950.0,
            coyote_time: 0.1,
            jump_buffer_time: 0.12,
            floor_snap_length: 6.0,
            kill_plane_y: 750.0,
        }
    }
}

impl MovementConfig {
    pub fn from_level(level: &Level) -> Self {
        Self {
            gravity: level.world.gravity,
            kill_plane_y: level.world.kill_plane_y,
            ..Self::default()
        }
    }
}

#[derive(Debug, Clone)]
pub struct PlayerState {
    /// Center of the AABB, matching the `CharacterBody2D` origin.
    pub pos: Vec2,
    pub half: Vec2,
    pub velocity: Vec2,
    pub grounded: bool,
    pub alive: bool,
    pub facing: f32,
    pub coyote: f32,
    pub jump_buffer: f32,
    pub inventory: Inventory,
    /// Remaining poison time after a spider bite; zero when healthy.
    pub poison: f32,
    prev_jump: bool,
}

impl PlayerState {
    pub fn at_spawn(spawn: Vec2) -> Self {
        Self {
            pos: spawn,
            half: PLAYER_SIZE * 0.5,
            velocity: Vec2::ZERO,
            grounded: false,
            alive: true,
            facing: 0.0,
            coyote: 0.0,
            jump_buffer: 0.0,
            inventory: Inventory::new(),
            poison: 0.0,
            prev_jump: false,
        }
    }

    pub fn rect(&self) -> Rect {
        Rect::from_center_half(self.pos, self.half)
    }

    pub fn set_facing(&mut self, facing: f32) {
        self.facing = facing;
    }

    /// Kill the player through a hazard. Idempotent so several contacts in one
    /// tick cannot count twice.
    pub fn kill(&mut self) {
        if !self.alive {
            return;
        }
        self.alive = false;
        self.velocity = Vec2::ZERO;
    }

    /// Place the player back at `spawn` with a clean movement state.
    pub fn respawn(&mut self, spawn: Vec2) {
        self.pos = spawn;
        self.velocity = Vec2::ZERO;
        self.grounded = false;
        self.alive = true;
        self.facing = 0.0;
        self.coyote = 0.0;
        self.jump_buffer = 0.0;
        self.poison = 0.0;
        self.prev_jump = false;
    }

    pub fn is_poisoned(&self) -> bool {
        self.poison > 0.0
    }

    pub fn apply_poison(&mut self) {
        self.poison = POISON_DURATION;
    }

    pub fn step(
        &mut self,
        input: InputFrame,
        dt: f32,
        cfg: &MovementConfig,
        world: &StaticWorld,
        scratch: &mut Vec<u32>,
    ) {
        if !self.alive {
            self.velocity = Vec2::ZERO;
            return;
        }

        if self.grounded {
            self.coyote = cfg.coyote_time;
        } else {
            self.coyote -= dt;
        }

        if input.move_x.abs() > 0.01 {
            self.velocity.x = move_toward(
                self.velocity.x,
                input.move_x * cfg.move_speed,
                cfg.acceleration * dt,
            );
        } else {
            self.velocity.x = move_toward(self.velocity.x, 0.0, cfg.friction * dt);
        }

        if let Some(aim) = input.aim {
            let direction = Vec2::new(aim.x, aim.y) - self.pos;
            if direction.length_squared() > 0.0001 {
                self.facing = direction.y.atan2(direction.x);
            }
        }

        let jump_pressed = input.jump && !self.prev_jump;
        let jump_released = !input.jump && self.prev_jump;

        if jump_pressed {
            self.jump_buffer = cfg.jump_buffer_time;
        } else {
            self.jump_buffer -= dt;
        }

        if self.jump_buffer > 0.0 && self.coyote > 0.0 {
            self.velocity.y = cfg.jump_velocity;
            self.jump_buffer = 0.0;
            self.coyote = 0.0;
        }

        // Releasing jump early cuts the ascent short, like `player.gd`.
        if jump_released && self.velocity.y < 0.0 {
            self.velocity.y *= 0.45;
        }
        self.prev_jump = input.jump;

        let mut gravity = cfg.gravity;
        if self.velocity.y > 0.0 {
            gravity *= cfg.fall_gravity_multiplier;
        }
        self.velocity.y = (self.velocity.y + gravity * dt).min(cfg.max_fall_speed);

        let dx = self.velocity.x * dt;
        if dx != 0.0 && self.move_x(dx, world, scratch) {
            self.velocity.x = 0.0;
        }

        let dy = self.velocity.y * dt;
        let mut grounded = false;
        if dy != 0.0 {
            if let Some(direction) = self.move_y(dy, world, scratch) {
                if direction > 0.0 {
                    grounded = true;
                }
                self.velocity.y = 0.0;
            }
        }

        if !grounded && self.velocity.y >= 0.0 {
            grounded = self.snap_to_floor(cfg.floor_snap_length, world, scratch);
            if grounded {
                self.velocity.y = 0.0;
            }
        }
        self.grounded = grounded;

        if self.pos.y + self.half.y > cfg.kill_plane_y {
            self.alive = false;
            self.velocity = Vec2::ZERO;
        }
    }

    /// Move horizontally and push out of any solids hit along the way.
    fn move_x(&mut self, delta: f32, world: &StaticWorld, scratch: &mut Vec<u32>) -> bool {
        let start = self.rect();
        let end = start.translated(Vec2::new(delta, 0.0));
        world.query_into(start.union(&end).expanded(1.0), scratch);

        self.pos.x += delta;

        let mut hit = false;
        for &index in scratch.iter() {
            let solid = world.solid(index);
            if !self.rect().intersects(&solid) {
                continue;
            }
            if delta > 0.0 {
                self.pos.x = solid.min.x - self.half.x - CONTACT_EPS;
            } else {
                self.pos.x = solid.max.x + self.half.x + CONTACT_EPS;
            }
            hit = true;
        }
        hit
    }

    /// Move vertically and resolve. Returns `Some(1.0)` for a floor hit and
    /// `Some(-1.0)` for a ceiling hit.
    fn move_y(&mut self, delta: f32, world: &StaticWorld, scratch: &mut Vec<u32>) -> Option<f32> {
        let start = self.rect();
        let end = start.translated(Vec2::new(0.0, delta));
        world.query_into(start.union(&end).expanded(1.0), scratch);

        self.pos.y += delta;

        let mut hit = None;
        for &index in scratch.iter() {
            let solid = world.solid(index);
            if !self.rect().intersects(&solid) {
                continue;
            }
            if delta > 0.0 {
                self.pos.y = solid.min.y - self.half.y;
                hit = Some(1.0);
            } else {
                self.pos.y = solid.max.y + self.half.y;
                hit = Some(-1.0);
            }
        }
        hit
    }

    /// Keep the body on the floor across tiny ledges, mirroring
    /// `floor_snap_length = 6.0` on the Godot `CharacterBody2D`.
    fn snap_to_floor(&mut self, snap: f32, world: &StaticWorld, scratch: &mut Vec<u32>) -> bool {
        let bottom = self.pos.y + self.half.y;
        let area = Rect::new(
            Vec2::new(self.pos.x - self.half.x, bottom - 0.5),
            Vec2::new(self.pos.x + self.half.x, bottom + snap),
        );
        world.query_into(area, scratch);

        let mut nearest: Option<f32> = None;
        for &index in scratch.iter() {
            let solid = world.solid(index);
            let horizontal_overlap =
                self.pos.x + self.half.x > solid.min.x && self.pos.x - self.half.x < solid.max.x;
            if !horizontal_overlap {
                continue;
            }
            if solid.min.y >= bottom - 0.5 && solid.min.y <= bottom + snap {
                nearest = Some(nearest.map_or(solid.min.y, |top| top.min(solid.min.y)));
            }
        }

        match nearest {
            Some(top) => {
                self.pos.y = top - self.half.y;
                true
            }
            None => false,
        }
    }
}

fn move_toward(current: f32, target: f32, max_delta: f32) -> f32 {
    let diff = target - current;
    if diff.abs() <= max_delta {
        target
    } else {
        current + diff.signum() * max_delta
    }
}
