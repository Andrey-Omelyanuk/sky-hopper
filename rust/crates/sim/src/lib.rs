//! Sky Hopper Rust simulation.
//!
//! Engine-agnostic, headless core intended to scale to thousands of entities.
//! Rendering and input live outside this crate so the simulation can be
//! replayed and benchmarked without a window.

pub mod drips;
pub mod editor;
pub mod fog;
pub mod gameplay;
pub mod geometry;
pub mod goblins;
pub mod input;
pub mod inventory;
pub mod level;
pub mod player;
pub mod replay;
pub mod scenario;
pub mod sim;
pub mod spatial;
pub mod trace;
pub mod vision;
pub mod world;

pub use drips::{Drip, Drips};
pub use editor::{LevelEditor, PaletteKind};
pub use fog::{FogMemory, MemoryStats};
pub use gameplay::{
    CoinState, DroppedItem, Fireball, Gameplay, LaserBeam, Spider, SpiderState, DROP_RADIUS,
    FIREBALL_EXPLOSION_DURATION, FIREBALL_EXPLOSION_RADIUS, LASER_LIFETIME,
};
pub use geometry::{ray_rect_t, Rect};
pub use glam::Vec2;
pub use goblins::{Goblin, GoblinMode, Goblins};
pub use input::{InputFrame, Weapon};
pub use inventory::{Inventory, ItemKind, ItemStack, STEAL_RADIUS};
pub use level::{
    levels_dir, Bounds, DialogueLine, Entity, Level, LevelEntry, LevelManifest, LevelWorld, Point,
    Result,
};
pub use player::{MovementConfig, PlayerState, PLAYER_SIZE};
pub use replay::{Replay, ReplayCursor, ReplayFrame};
pub use scenario::{with_synthetic, SyntheticOptions};
pub use sim::{LevelMeta, Sim, SimClock, StealPrompt};
pub use spatial::SpatialGrid;
pub use trace::{MovementSummary, PlayerFrame};
pub use vision::Vision;
pub use world::StaticWorld;

/// Simulation tick rate, matching `project.godot`'s default physics rate.
pub const DEFAULT_TICK_RATE: f64 = 60.0;
pub const DEFAULT_DT: f64 = 1.0 / DEFAULT_TICK_RATE;
