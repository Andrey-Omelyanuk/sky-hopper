//! Deterministic fixed-tick simulation built on `bevy_ecs`.
//!
//! Order per tick: player movement, vision rays, fog memory, clock.
//! Rendering is intentionally absent so the same schedule can be replayed
//! headless and benchmarked.

use bevy_ecs::prelude::*;
use glam::Vec2;

use crate::drips::Drips;
use crate::fog::{FogMemory, MemoryStats};
use crate::gameplay::Gameplay;
use crate::goblins::Goblins;
use crate::input::InputFrame;
use crate::inventory::{ItemKind, STEAL_RADIUS};
use crate::level::Level;
use crate::player::{MovementConfig, PlayerState};
use crate::vision::Vision;
use crate::world::StaticWorld;

#[derive(Resource, Debug, Clone)]
pub struct SimClock {
    pub tick: u64,
    pub elapsed: f64,
    /// Fixed timestep in seconds.
    pub dt: f64,
}

impl Default for SimClock {
    fn default() -> Self {
        Self {
            tick: 0,
            elapsed: 0.0,
            dt: crate::DEFAULT_DT,
        }
    }
}

/// Read-only level facts available to simulation systems.
#[derive(Resource, Debug, Clone)]
pub struct LevelMeta {
    pub name: String,
    pub entity_count: usize,
    pub coins_total: usize,
    pub blocking_count: usize,
    pub gravity: f32,
    pub kill_plane_y: f32,
}

#[derive(Resource)]
struct StaticWorldRes(StaticWorld);

#[derive(Resource)]
struct PlayerRes(PlayerState);

#[derive(Resource)]
struct MovementRes(MovementConfig);

#[derive(Resource)]
struct InputRes(InputFrame);

#[derive(Resource)]
struct VisionRes(Vision);

#[derive(Resource)]
struct FogRes(FogMemory);

#[derive(Resource)]
struct GameplayRes(Gameplay);

#[derive(Resource)]
struct DripsRes(Drips);

#[derive(Resource)]
struct GoblinsRes(Goblins);

#[derive(Resource, Default)]
struct ScratchRes(Vec<u32>);

#[derive(Resource, Default)]
struct StealRes {
    prev: bool,
}

/// What the player can steal or loot right now, used for the HUD prompt.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StealPrompt {
    pub pos: Vec2,
    pub item: ItemKind,
    pub loot: bool,
}

#[derive(Debug, Clone, Copy)]
enum StealTarget {
    Goblin(usize),
    Spider(usize),
    Drop(usize),
}

fn nearest_steal_target(
    player_pos: Vec2,
    goblins: &Goblins,
    gameplay: &Gameplay,
) -> Option<(StealTarget, f32)> {
    let mut best: Option<(StealTarget, f32)> = None;
    let mut consider = |target: StealTarget, distance: f32| {
        if best.is_none_or(|(_, closest)| distance < closest) {
            best = Some((target, distance));
        }
    };

    if let Some((index, distance)) = goblins.nearest_with_items(player_pos, STEAL_RADIUS) {
        consider(StealTarget::Goblin(index), distance);
    }
    if let Some((index, distance)) = gameplay.nearest_spider_with_items(player_pos, STEAL_RADIUS) {
        consider(StealTarget::Spider(index), distance);
    }
    if let Some((index, distance)) = gameplay.nearest_dropped_item(player_pos, STEAL_RADIUS) {
        consider(StealTarget::Drop(index), distance);
    }
    best
}

fn advance_clock(mut clock: ResMut<SimClock>) {
    let dt = clock.dt;
    clock.tick += 1;
    clock.elapsed += dt;
}

fn player_tick(
    clock: Res<SimClock>,
    mut player: ResMut<PlayerRes>,
    world: Res<StaticWorldRes>,
    movement: Res<MovementRes>,
    input: Res<InputRes>,
    mut scratch: ResMut<ScratchRes>,
) {
    let dt = clock.dt as f32;
    player
        .0
        .step(input.0, dt, &movement.0, &world.0, &mut scratch.0);
}

fn gameplay_tick(
    clock: Res<SimClock>,
    input: Res<InputRes>,
    mut player: ResMut<PlayerRes>,
    world: Res<StaticWorldRes>,
    mut gameplay: ResMut<GameplayRes>,
    mut fog: ResMut<FogRes>,
) {
    gameplay.0.tick(
        clock.dt as f32,
        clock.tick,
        input.0,
        &mut player.0,
        &world.0,
        &mut fog.0,
    );
}

fn drips_tick(clock: Res<SimClock>, mut drips: ResMut<DripsRes>) {
    // The clock is advanced after the systems, so use the post-step tick to
    // keep `landed_tick` comparable with `Sim::tick()` and audio events.
    drips.0.tick(clock.dt as f32, clock.tick + 1);
}

fn goblins_tick(
    clock: Res<SimClock>,
    input: Res<InputRes>,
    player: Res<PlayerRes>,
    mut goblins: ResMut<GoblinsRes>,
) {
    goblins.0.tick(clock.dt as f32, input.0, &player.0);
}

fn steal_tick(
    input: Res<InputRes>,
    mut player: ResMut<PlayerRes>,
    mut gameplay: ResMut<GameplayRes>,
    mut goblins: ResMut<GoblinsRes>,
    mut steal: ResMut<StealRes>,
) {
    let pressed = input.0.steal && !steal.prev;
    steal.prev = input.0.steal;
    if !pressed || !player.0.alive {
        return;
    }

    let Some((target, _)) = nearest_steal_target(player.0.pos, &goblins.0, &gameplay.0) else {
        return;
    };
    let item = match target {
        StealTarget::Goblin(index) => goblins.0.steal_from(index),
        StealTarget::Spider(index) => gameplay.0.loot_spider(index),
        StealTarget::Drop(index) => gameplay.0.take_dropped_item(index),
    };

    if let Some(item) = item {
        player.0.inventory.add_one(item);
    }
}

fn vision_tick(player: Res<PlayerRes>, world: Res<StaticWorldRes>, mut vision: ResMut<VisionRes>) {
    if !player.0.alive {
        vision.0.clear();
        return;
    }
    vision.0.cast(&world.0, player.0.pos, player.0.facing);
}

fn fog_tick(
    player: Res<PlayerRes>,
    vision: Res<VisionRes>,
    gameplay: Res<GameplayRes>,
    goblins: Res<GoblinsRes>,
    mut fog: ResMut<FogRes>,
) {
    if !player.0.alive {
        return;
    }
    let mut dynamic: Vec<_> = gameplay.0.memory_dynamic().collect();
    dynamic.extend(goblins.0.memory_dynamic());
    fog.0.update(player.0.pos, &vision.0, &dynamic);
}

/// Owns the ECS world and the fixed-tick schedule.
pub struct Sim {
    world: World,
    schedule: Schedule,
    dt: f64,
}

impl Sim {
    pub fn new(level: &Level, dt: f64) -> Self {
        assert!(dt > 0.0, "tick length must be positive");

        let mut world = World::new();
        world.insert_resource(SimClock {
            tick: 0,
            elapsed: 0.0,
            dt,
        });
        world.insert_resource(LevelMeta {
            name: level.name.clone(),
            entity_count: level.entity_count(),
            coins_total: level.coin_count(),
            blocking_count: level.blocking_count(),
            gravity: level.world.gravity,
            kill_plane_y: level.world.kill_plane_y,
        });
        world.insert_resource(StaticWorldRes(StaticWorld::from_level(level)));
        world.insert_resource(MovementRes(MovementConfig::from_level(level)));
        world.insert_resource(PlayerRes(PlayerState::at_spawn(level.player_spawn.into())));
        world.insert_resource(VisionRes(Vision::new()));
        world.insert_resource(FogRes(FogMemory::from_level(level)));
        world.insert_resource(GameplayRes(Gameplay::from_level(level)));
        world.insert_resource(DripsRes(Drips::from_level(level)));
        world.insert_resource(GoblinsRes(Goblins::from_level(level)));
        world.insert_resource(InputRes(InputFrame::default()));
        world.insert_resource(ScratchRes::default());
        world.insert_resource(StealRes::default());

        let mut schedule = Schedule::default();
        schedule.add_systems(
            (
                player_tick,
                gameplay_tick,
                goblins_tick,
                steal_tick,
                drips_tick,
                vision_tick,
                fog_tick,
                advance_clock,
            )
                .chain(),
        );

        Self {
            world,
            schedule,
            dt,
        }
    }

    /// Advance one tick with no input.
    pub fn step(&mut self) {
        self.step_with_input(InputFrame::default());
    }

    /// Advance one tick with the given input.
    pub fn step_with_input(&mut self, input: InputFrame) {
        *self.world.resource_mut::<InputRes>() = InputRes(input);
        self.schedule.run(&mut self.world);
    }

    pub fn tick(&self) -> u64 {
        self.world.resource::<SimClock>().tick
    }

    pub fn elapsed(&self) -> f64 {
        self.world.resource::<SimClock>().elapsed
    }

    pub fn dt(&self) -> f64 {
        self.dt
    }

    pub fn level_meta(&self) -> &LevelMeta {
        self.world.resource::<LevelMeta>()
    }

    pub fn player(&self) -> &PlayerState {
        &self.world.resource::<PlayerRes>().0
    }

    pub fn set_facing(&mut self, facing: f32) {
        self.world.resource_mut::<PlayerRes>().0.set_facing(facing);
    }

    pub fn static_world(&self) -> &StaticWorld {
        &self.world.resource::<StaticWorldRes>().0
    }

    pub fn vision_distances(&self) -> &[f32] {
        &self.world.resource::<VisionRes>().0.distances
    }

    pub fn nearest_hit(&self) -> f32 {
        self.world.resource::<VisionRes>().0.nearest_hit()
    }

    pub fn memory_stats(&self) -> MemoryStats {
        self.world.resource::<FogRes>().0.stats()
    }

    pub fn seen_cells(&self) -> usize {
        self.world.resource::<FogRes>().0.seen_cells()
    }

    pub fn fog_memory(&self) -> &FogMemory {
        &self.world.resource::<FogRes>().0
    }

    pub fn gameplay(&self) -> &Gameplay {
        &self.world.resource::<GameplayRes>().0
    }

    pub fn drips(&self) -> &Drips {
        &self.world.resource::<DripsRes>().0
    }

    pub fn goblins(&self) -> &Goblins {
        &self.world.resource::<GoblinsRes>().0
    }

    /// Nearest creature the player can steal from or loot within reach.
    pub fn steal_prompt(&self) -> Option<StealPrompt> {
        let player = self.player();
        if !player.alive {
            return None;
        }
        let (target, _) = nearest_steal_target(player.pos, self.goblins(), self.gameplay())?;
        let prompt = match target {
            StealTarget::Goblin(index) => {
                let goblin = &self.goblins().all()[index];
                StealPrompt {
                    pos: goblin.pos,
                    item: goblin.inventory.first_kind()?,
                    loot: false,
                }
            }
            StealTarget::Spider(index) => {
                let spider = &self.gameplay().spiders()[index];
                StealPrompt {
                    pos: spider.pos,
                    item: spider.inventory.first_kind()?,
                    loot: false,
                }
            }
            StealTarget::Drop(index) => {
                let drop = &self.gameplay().dropped_items()[index];
                StealPrompt {
                    pos: drop.pos,
                    item: drop.item,
                    loot: true,
                }
            }
        };
        Some(prompt)
    }

    /// Test/debug helper: place the player in a specific spot without a replay.
    pub fn set_player_position(&mut self, pos: Vec2) {
        let mut player = self.world.resource_mut::<PlayerRes>();
        player.0.pos = pos;
        player.0.velocity = Vec2::ZERO;
        player.0.grounded = false;
        player.0.alive = true;
        player.0.coyote = 0.0;
        player.0.jump_buffer = 0.0;
        player.0.poison = 0.0;
    }

    pub fn set_memory_present(&mut self, id: u64, present: bool) {
        self.world
            .get_resource_mut::<FogRes>()
            .expect("fog memory resource")
            .0
            .set_present(id, present);
    }

    pub fn world(&self) -> &World {
        &self.world
    }

    pub fn world_mut(&mut self) -> &mut World {
        &mut self.world
    }
}
