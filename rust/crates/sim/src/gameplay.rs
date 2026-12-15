//! Deterministic gameplay entities: coins, spikes, spiders and the goal.
//!
//! Ported from the Godot scripts (`coin.gd`, `spike.gd`, `spider.gd`,
//! `goal.gd`, `game.gd`). Everything runs inside the fixed simulation tick so
//! replays stay deterministic and the headless benchmark can exercise the
//! same rules as the renderer.
//!
//! The module deliberately keeps visuals out: it only owns contacts, the
//! spider state machine and death/respawn. Colours, bob animations and
//! fading live in `crates/view`.

use glam::Vec2;

use crate::fog::{DynamicMemory, FogMemory};
use crate::geometry::Rect;
use crate::input::{InputFrame, Weapon};
use crate::inventory::{Inventory, ItemKind};
use crate::level::{Entity, Level, Point};
use crate::player::PlayerState;
use crate::world::StaticWorld;

/// Collection radius of a coin (`CircleShape2D` in `scenes/coin.tscn`).
pub const COIN_RADIUS: f32 = 14.0;
/// Half-size of the spike hitbox (`RectangleShape2D` size 44×18).
pub const SPIKE_HALF: Vec2 = Vec2::new(22.0, 9.0);
/// Spider body radius (`CircleShape2D` in `scenes/spider.tscn`).
pub const SPIDER_BODY_RADIUS: f32 = 14.0;
/// The goal hitbox is a 72×150 box centred 75 px above the flag base.
pub const GOAL_HALF: Vec2 = Vec2::new(36.0, 75.0);
pub const GOAL_CENTER_OFFSET_Y: f32 = -75.0;
/// Pause after death before the player is placed back at the spawn point.
pub const RESPAWN_DELAY: f32 = 0.35;
/// Falling loot tuning.
pub const DROP_GRAVITY: f32 = 1400.0;
pub const DROP_MAX_FALL_SPEED: f32 = 900.0;
pub const DROP_RADIUS: f32 = 7.0;
/// Grace period after respawning, matching `spawn_invulnerability`.
pub const SPAWN_INVULNERABILITY: f32 = 0.8;

/// Laser tuning from `laser.gd` and `player.gd`.
pub const LASER_COOLDOWN: f32 = 0.22;
pub const LASER_MAX_RANGE: f32 = 900.0;
pub const LASER_LIFETIME: f32 = 0.18;
/// Fireball tuning from `fireball.gd` and `player.gd`.
pub const FIREBALL_COOLDOWN: f32 = 0.45;
pub const FIREBALL_SPEED: f32 = 760.0;
pub const FIREBALL_MAX_RANGE: f32 = 1200.0;
pub const FIREBALL_LIFETIME: f32 = 1.8;
pub const FIREBALL_EXPLOSION_RADIUS: f32 = 46.0;
pub const FIREBALL_EXPLOSION_DURATION: f32 = 0.28;
/// Muzzle offset inside the weapon/staff node (`Weapon/Muzzle` in player.tscn).
const MUZZLE_LOCAL: Vec2 = Vec2::new(48.0, 5.0);

#[derive(Debug, Clone, Copy)]
pub struct LaserBeam {
    pub origin: Vec2,
    pub direction: Vec2,
    pub length: f32,
    pub age: f32,
}

impl LaserBeam {
    /// 1 at the moment of firing, 0 when the beam expires.
    pub fn alpha(&self) -> f32 {
        (1.0 - self.age / LASER_LIFETIME).clamp(0.0, 1.0)
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Fireball {
    pub pos: Vec2,
    pub direction: Vec2,
    pub traveled: f32,
    pub time: f32,
    pub exploded: bool,
    pub explosion_time: f32,
}

impl Fireball {
    /// Fade factor of the explosion, 1 right after the hit and 0 at the end.
    pub fn explosion_fade(&self) -> f32 {
        (1.0 - self.explosion_time / FIREBALL_EXPLOSION_DURATION).clamp(0.0, 1.0)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SpiderState {
    Hanging,
    Dropping,
    Falling,
    Landed,
    Returning,
    Dead,
}

#[derive(Debug, Clone)]
pub struct CoinState {
    /// Entity index in the level, also the fog-memory id.
    pub entity_id: u64,
    pub pos: Vec2,
    pub taken: bool,
    /// Simulation tick when the coin was collected, for the fade-out.
    pub collected_tick: Option<u64>,
}

/// Loot that fell out of a dead creature and is falling to the floor.
#[derive(Debug, Clone)]
pub struct DroppedItem {
    pub item: ItemKind,
    pub pos: Vec2,
    pub velocity: Vec2,
    pub landed: bool,
}

impl DroppedItem {
    pub fn new(item: ItemKind, pos: Vec2) -> Self {
        Self {
            item,
            pos,
            velocity: Vec2::ZERO,
            landed: false,
        }
    }
}

#[derive(Debug, Clone)]
pub struct Spider {
    pub entity_id: u64,
    pub pos: Vec2,
    pub rest: Vec2,
    pub silk_anchor: Vec2,
    pub velocity: Vec2,
    pub state: SpiderState,
    state_time: f32,
    trigger_radius: f32,
    drop_delay: f32,
    fall_gravity: f32,
    max_fall_speed: f32,
    recover_delay: f32,
    pub climb_speed: f32,
    /// Loot carried by the spider; falls out as a drop when it dies.
    pub inventory: Inventory,
}

impl Spider {
    fn set_state(&mut self, state: SpiderState) {
        self.state = state;
        self.state_time = 0.0;
    }

    pub fn loot_item(&mut self) -> Option<ItemKind> {
        self.inventory.take_one()
    }

    pub fn is_dead(&self) -> bool {
        self.state == SpiderState::Dead
    }
}

#[derive(Debug, Clone)]
pub struct Gameplay {
    spawn: Vec2,
    coins: Vec<CoinState>,
    spikes: Vec<Rect>,
    spiders: Vec<Spider>,
    goals: Vec<Rect>,
    drops: Vec<DroppedItem>,
    kill_plane_y: f32,
    pub coins_taken: usize,
    pub coins_total: usize,
    pub deaths: usize,
    pub goal_reached: bool,
    respawn_timer: f32,
    invulnerability: f32,
    was_alive: bool,
    active_weapon: Weapon,
    shoot_cooldown: f32,
    lasers: Vec<LaserBeam>,
    fireballs: Vec<Fireball>,
}

impl Gameplay {
    pub fn from_level(level: &Level) -> Self {
        let mut coins = Vec::new();
        let mut spikes = Vec::new();
        let mut spiders = Vec::new();
        let mut goals = Vec::new();

        for (index, entity) in level.entities.iter().enumerate() {
            let entity_id = index as u64;
            match entity {
                Entity::Coin { pos, .. } => coins.push(CoinState {
                    entity_id,
                    pos: point(*pos),
                    taken: false,
                    collected_tick: None,
                }),
                Entity::Spike { pos, .. } => {
                    spikes.push(Rect::from_center_size(point(*pos), SPIKE_HALF * 2.0));
                }
                Entity::Goal { pos, .. } => {
                    goals.push(Rect::from_center_size(
                        point(*pos) + Vec2::new(0.0, GOAL_CENTER_OFFSET_Y),
                        GOAL_HALF * 2.0,
                    ));
                }
                Entity::Spider {
                    pos,
                    trigger_radius,
                    drop_delay,
                    fall_gravity,
                    max_fall_speed,
                    recover_delay,
                    climb_speed,
                    ..
                } => {
                    let rest = point(*pos);
                    spiders.push(Spider {
                        entity_id,
                        pos: rest,
                        rest,
                        silk_anchor: rest - Vec2::new(0.0, SPIDER_BODY_RADIUS + 4.0),
                        velocity: Vec2::ZERO,
                        state: SpiderState::Hanging,
                        state_time: 0.0,
                        trigger_radius: *trigger_radius,
                        drop_delay: *drop_delay,
                        fall_gravity: *fall_gravity,
                        max_fall_speed: *max_fall_speed,
                        recover_delay: *recover_delay,
                        climb_speed: *climb_speed,
                        inventory: Inventory::with_item(ItemKind::Poison, 1),
                    });
                }
                _ => {}
            }
        }

        let coins_total = coins.len();
        Self {
            spawn: point(level.player_spawn),
            coins,
            spikes,
            spiders,
            goals,
            drops: Vec::new(),
            kill_plane_y: level.world.kill_plane_y,
            coins_taken: 0,
            coins_total,
            deaths: 0,
            goal_reached: false,
            respawn_timer: 0.0,
            invulnerability: 0.0,
            was_alive: true,
            active_weapon: Weapon::None,
            shoot_cooldown: 0.0,
            lasers: Vec::new(),
            fireballs: Vec::new(),
        }
    }

    pub fn coins(&self) -> &[CoinState] {
        &self.coins
    }

    pub fn spiders(&self) -> &[Spider] {
        &self.spiders
    }

    /// Current positions of moving objects for fog-memory tracking.
    pub fn memory_dynamic(&self) -> impl Iterator<Item = DynamicMemory> + '_ {
        self.spiders.iter().map(|spider| DynamicMemory {
            id: spider.entity_id,
            anchor: spider.pos,
            bounds: Rect::from_center_size(spider.pos, Vec2::splat(SPIDER_BODY_RADIUS * 2.0)),
            present: spider.state != SpiderState::Dead,
        })
    }

    pub fn active_weapon(&self) -> Weapon {
        self.active_weapon
    }

    pub fn lasers(&self) -> &[LaserBeam] {
        &self.lasers
    }

    pub fn fireballs(&self) -> &[Fireball] {
        &self.fireballs
    }

    pub fn spiders_alive(&self) -> usize {
        self.spiders
            .iter()
            .filter(|spider| spider.state != SpiderState::Dead)
            .count()
    }

    /// Nearest spider with items to steal or loot within `radius`.
    pub fn nearest_spider_with_items(&self, origin: Vec2, radius: f32) -> Option<(usize, f32)> {
        self.spiders
            .iter()
            .enumerate()
            .filter(|(_, spider)| !spider.inventory.is_empty())
            .map(|(index, spider)| (index, (spider.pos - origin).length()))
            .filter(|(_, distance)| *distance <= radius)
            .min_by(|(_, a), (_, b)| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal))
    }

    pub fn loot_spider(&mut self, index: usize) -> Option<ItemKind> {
        self.spiders.get_mut(index)?.loot_item()
    }

    pub fn dropped_items(&self) -> &[DroppedItem] {
        &self.drops
    }

    /// Nearest fallen item within `radius`.
    pub fn nearest_dropped_item(&self, origin: Vec2, radius: f32) -> Option<(usize, f32)> {
        self.drops
            .iter()
            .enumerate()
            .map(|(index, drop)| (index, (drop.pos - origin).length()))
            .filter(|(_, distance)| *distance <= radius)
            .min_by(|(_, a), (_, b)| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal))
    }

    pub fn take_dropped_item(&mut self, index: usize) -> Option<ItemKind> {
        if index >= self.drops.len() {
            return None;
        }
        Some(self.drops.remove(index).item)
    }

    /// Advance hazards and contacts by one fixed tick.
    ///
    /// Must run after the player has moved and before vision/fog, so a coin
    /// collected this tick is erased from memory in the same tick.
    pub fn tick(
        &mut self,
        dt: f32,
        tick: u64,
        input: InputFrame,
        player: &mut PlayerState,
        world: &StaticWorld,
        fog: &mut FogMemory,
    ) {
        // Poison from a spider bite counts down while the player is alive and
        // becomes the cause of death when it runs out.
        if player.alive && player.poison > 0.0 {
            player.poison = (player.poison - dt).max(0.0);
            if player.poison <= 0.0 {
                player.kill();
            }
        }

        // The fall-through-the-kill-plane death happens inside the player
        // step; detect the alive -> dead transition exactly once.
        if self.was_alive && !player.alive {
            self.deaths += 1;
            self.respawn_timer = RESPAWN_DELAY;
        }

        self.update_spiders(dt, player, world);
        self.update_weapons(dt, input, player, world, fog);
        self.update_drops(dt, world);

        if !player.alive {
            self.was_alive = false;
            self.respawn_timer -= dt;
            if self.respawn_timer <= 0.0 {
                player.respawn(self.spawn);
                self.invulnerability = SPAWN_INVULNERABILITY;
                self.respawn_timer = 0.0;
                self.was_alive = true;
            }
            return;
        }

        self.invulnerability = (self.invulnerability - dt).max(0.0);

        let player_rect = player.rect();

        for coin in &mut self.coins {
            if coin.taken {
                continue;
            }
            if circle_rect_overlap(coin.pos, COIN_RADIUS, &player_rect) {
                coin.taken = true;
                coin.collected_tick = Some(tick);
                fog.set_present(coin.entity_id, false);
                self.coins_taken += 1;
                player.inventory.add_one(ItemKind::Coin);
            }
        }

        if self.invulnerability <= 0.0 {
            let spike_hit = self
                .spikes
                .iter()
                .any(|spike| player_rect.intersects(spike));
            let spider_hit = self.spiders.iter().any(|spider| {
                spider.state != SpiderState::Dead
                    && circle_rect_overlap(spider.pos, SPIDER_BODY_RADIUS, &player_rect)
            });
            if spike_hit {
                player.kill();
                self.deaths += 1;
                self.respawn_timer = RESPAWN_DELAY;
                self.was_alive = false;
                return;
            }
            // A spider bite injects venom once; the poison timer then runs
            // out even if the spider is still touching the player.
            if spider_hit && !player.is_poisoned() {
                player.apply_poison();
            }
        }

        if !self.goal_reached && self.goals.iter().any(|goal| player_rect.intersects(goal)) {
            self.goal_reached = true;
        }

        self.was_alive = true;
    }

    fn update_weapons(
        &mut self,
        dt: f32,
        input: InputFrame,
        player: &PlayerState,
        world: &StaticWorld,
        fog: &mut FogMemory,
    ) {
        self.shoot_cooldown = (self.shoot_cooldown - dt).max(0.0);

        if player.alive {
            self.active_weapon = input.weapon;
            if input.shoot && self.active_weapon != Weapon::None && self.shoot_cooldown <= 0.0 {
                match self.active_weapon {
                    Weapon::Laser => {
                        self.fire_laser(player, world, fog);
                        self.shoot_cooldown = LASER_COOLDOWN;
                    }
                    Weapon::Fireball => {
                        self.fire_fireball(player);
                        self.shoot_cooldown = FIREBALL_COOLDOWN;
                    }
                    Weapon::None => {}
                }
            }
        }

        self.update_fireballs(dt, world, fog);
        self.update_lasers(dt);
    }

    fn fire_laser(&mut self, player: &PlayerState, world: &StaticWorld, fog: &mut FogMemory) {
        let origin = muzzle_pos(player);
        let direction = aim_direction(player);
        let mut length = world
            .raycast(origin, direction, LASER_MAX_RANGE)
            .unwrap_or(LASER_MAX_RANGE);

        if let Some((index, hit)) =
            nearest_spider(&self.spiders, origin, direction, LASER_MAX_RANGE)
        {
            if hit <= length {
                length = hit;
                self.kill_spider(index, fog);
            }
        }

        self.lasers.push(LaserBeam {
            origin,
            direction,
            length: length.max(2.0),
            age: 0.0,
        });
    }

    fn fire_fireball(&mut self, player: &PlayerState) {
        self.fireballs.push(Fireball {
            pos: muzzle_pos(player),
            direction: aim_direction(player),
            traveled: 0.0,
            time: 0.0,
            exploded: false,
            explosion_time: 0.0,
        });
    }

    fn update_fireballs(&mut self, dt: f32, world: &StaticWorld, fog: &mut FogMemory) {
        let mut index = 0;
        while index < self.fireballs.len() {
            let mut remove = false;
            let mut hit_spider = None;

            {
                let fireball = &mut self.fireballs[index];
                if fireball.exploded {
                    fireball.explosion_time += dt;
                    remove = fireball.explosion_time >= FIREBALL_EXPLOSION_DURATION;
                } else {
                    fireball.time += dt;
                    let step = FIREBALL_SPEED * dt;
                    let next = fireball.pos + fireball.direction * step;

                    let world_hit = world.raycast(fireball.pos, fireball.direction, step);
                    let spider_hit =
                        nearest_spider(&self.spiders, fireball.pos, fireball.direction, step);
                    let (distance, spider) = match (world_hit, spider_hit) {
                        (Some(world_t), Some((spider, spider_t))) if spider_t <= world_t => {
                            (spider_t, Some(spider))
                        }
                        (Some(world_t), _) => (world_t, None),
                        (None, Some((spider, spider_t))) => (spider_t, Some(spider)),
                        (None, None) => (f32::INFINITY, None),
                    };

                    if distance.is_finite() {
                        fireball.pos += fireball.direction * distance;
                        fireball.exploded = true;
                        fireball.explosion_time = 0.0;
                        hit_spider = spider;
                    } else {
                        fireball.pos = next;
                        fireball.traveled += step;
                        if fireball.traveled >= FIREBALL_MAX_RANGE
                            || fireball.time >= FIREBALL_LIFETIME
                        {
                            fireball.exploded = true;
                            fireball.explosion_time = 0.0;
                        }
                    }
                }
            }

            if let Some(spider) = hit_spider {
                self.kill_spider(spider, fog);
            }
            if remove {
                self.fireballs.remove(index);
            } else {
                index += 1;
            }
        }
    }

    fn update_lasers(&mut self, dt: f32) {
        for laser in &mut self.lasers {
            laser.age += dt;
        }
        self.lasers.retain(|laser| laser.age < LASER_LIFETIME);
    }

    fn kill_spider(&mut self, index: usize, fog: &mut FogMemory) {
        let (entity_id, pos, items) = {
            let spider = &mut self.spiders[index];
            if spider.state == SpiderState::Dead {
                return;
            }
            spider.state = SpiderState::Dead;
            spider.velocity = Vec2::ZERO;
            let mut items = Vec::new();
            while let Some(item) = spider.inventory.take_one() {
                items.push(item);
            }
            (spider.entity_id, spider.pos, items)
        };
        fog.set_present(entity_id, false);
        let count = items.len();
        for (offset, item) in items.into_iter().enumerate() {
            let spread = if count > 1 {
                (offset as f32 - (count - 1) as f32 * 0.5) * 16.0
            } else {
                0.0
            };
            self.drops
                .push(DroppedItem::new(item, pos + Vec2::new(spread, 0.0)));
        }
    }

    fn update_drops(&mut self, dt: f32, world: &StaticWorld) {
        for drop in &mut self.drops {
            if drop.landed {
                continue;
            }
            drop.velocity.y = (drop.velocity.y + DROP_GRAVITY * dt).min(DROP_MAX_FALL_SPEED);
            let step = drop.velocity.y * dt;
            let probe = step + DROP_RADIUS;
            if let Some(t) = world.raycast(drop.pos, Vec2::Y, probe) {
                drop.pos.y += (t - DROP_RADIUS).max(0.0);
                drop.velocity = Vec2::ZERO;
                drop.landed = true;
            } else {
                drop.pos.y += step;
            }
        }
        let kill_plane_y = self.kill_plane_y;
        self.drops.retain(|drop| drop.pos.y <= kill_plane_y);
    }

    fn update_spiders(&mut self, dt: f32, player: &PlayerState, world: &StaticWorld) {
        for spider in &mut self.spiders {
            spider.state_time += dt;

            match spider.state {
                SpiderState::Hanging => {
                    if !player.alive {
                        continue;
                    }
                    let dx = (player.pos.x - spider.pos.x).abs();
                    let below = player.pos.y > spider.pos.y + SPIDER_BODY_RADIUS;
                    if dx <= spider.trigger_radius && below {
                        spider.set_state(SpiderState::Dropping);
                    }
                }
                SpiderState::Dropping => {
                    if spider.state_time >= spider.drop_delay {
                        spider.set_state(SpiderState::Falling);
                    }
                }
                SpiderState::Falling => {
                    spider.velocity.y =
                        (spider.velocity.y + spider.fall_gravity * dt).min(spider.max_fall_speed);
                    let next = spider.pos + spider.velocity * dt;
                    // Area2D cannot collide on its own, so look for the floor
                    // with a downward ray, exactly like `spider.gd`.
                    let distance = (next.y + SPIDER_BODY_RADIUS) - spider.pos.y;
                    if let Some(t) = world.raycast(spider.pos, Vec2::Y, distance.max(0.0)) {
                        spider.pos = Vec2::new(next.x, spider.pos.y + t - SPIDER_BODY_RADIUS);
                        spider.velocity = Vec2::ZERO;
                        spider.set_state(SpiderState::Landed);
                    } else {
                        spider.pos = next;
                    }
                }
                SpiderState::Landed => {
                    if spider.state_time >= spider.recover_delay {
                        spider.set_state(SpiderState::Returning);
                    }
                }
                SpiderState::Returning => {
                    let delta = spider.rest - spider.pos;
                    let distance = delta.length();
                    let step = spider.climb_speed * dt;
                    if distance <= step || distance * distance < 0.25 {
                        spider.pos = spider.rest;
                        spider.set_state(SpiderState::Hanging);
                    } else {
                        spider.pos += delta / distance * step;
                    }
                }
                SpiderState::Dead => {}
            }
        }
    }
}

fn circle_rect_overlap(center: Vec2, radius: f32, rect: &Rect) -> bool {
    let closest = center.clamp(rect.min, rect.max);
    (center - closest).length_squared() <= radius * radius
}

fn aim_direction(player: &PlayerState) -> Vec2 {
    Vec2::new(player.facing.cos(), player.facing.sin())
}

/// World position of the weapon muzzle, mirroring the node hierarchy
/// `Visual/Facing/Weapon/Muzzle` (and the fireball staff) in `player.tscn`.
fn muzzle_pos(player: &PlayerState) -> Vec2 {
    let flip = if player.facing.cos() >= 0.0 {
        1.0
    } else {
        -1.0
    };
    let local_angle = if flip > 0.0 {
        player.facing
    } else {
        std::f32::consts::PI - player.facing
    };
    let rotated = Vec2::new(
        MUZZLE_LOCAL.x * local_angle.cos() - MUZZLE_LOCAL.y * local_angle.sin(),
        MUZZLE_LOCAL.x * local_angle.sin() + MUZZLE_LOCAL.y * local_angle.cos(),
    );
    player.pos + Vec2::new(flip * rotated.x, rotated.y)
}

fn nearest_spider(
    spiders: &[Spider],
    origin: Vec2,
    direction: Vec2,
    max_dist: f32,
) -> Option<(usize, f32)> {
    spiders
        .iter()
        .enumerate()
        .filter(|(_, spider)| spider.state != SpiderState::Dead)
        .filter_map(|(index, spider)| {
            ray_circle_t(origin, direction, max_dist, spider.pos, SPIDER_BODY_RADIUS)
                .map(|t| (index, t))
        })
        .min_by(|a, b| a.1.total_cmp(&b.1))
}

/// Nearest non-negative intersection distance with a circle. `direction` must
/// be normalized.
fn ray_circle_t(
    origin: Vec2,
    direction: Vec2,
    max_dist: f32,
    center: Vec2,
    radius: f32,
) -> Option<f32> {
    let offset = origin - center;
    let c = offset.length_squared() - radius * radius;
    if c <= 0.0 {
        return Some(0.0);
    }
    let b = offset.dot(direction);
    let discriminant = b * b - c;
    if discriminant < 0.0 {
        return None;
    }
    let t = -b - discriminant.sqrt();
    if t >= 0.0 && t <= max_dist {
        Some(t)
    } else {
        None
    }
}

fn point(p: Point) -> Vec2 {
    Vec2::new(p.x, p.y)
}
