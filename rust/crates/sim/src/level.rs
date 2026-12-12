//! Engine-agnostic level contract shared by the Godot and Rust versions.
//!
//! The JSON files in `levels/` are the single source of truth for level
//! content: the Godot importer and the Rust simulation both read the same
//! file, so the two versions can be compared on identical input.
//!
//! Coordinate system matches Godot: +x is right, +y is down, angles are
//! radians, distances are pixels. Platform `pos` is the center, while
//! house/cave `pos` is the floor point at the middle of the building
//! (the node origin in the Godot scenes).

use std::path::Path;

use serde::{Deserialize, Serialize};

pub type Result<T> = std::result::Result<T, Box<dyn std::error::Error + Send + Sync>>;

/// A point in world space. Kept deliberately separate from `glam::Vec2` so
/// the on-disk JSON stays explicit (`{"x": ..., "y": ...}`) and stable.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize, Serialize)]
pub struct Point {
    pub x: f32,
    pub y: f32,
}

impl Point {
    pub const fn new(x: f32, y: f32) -> Self {
        Self { x, y }
    }

    pub fn length(self) -> f32 {
        (self.x * self.x + self.y * self.y).sqrt()
    }
}

impl From<Point> for glam::Vec2 {
    fn from(p: Point) -> Self {
        glam::Vec2::new(p.x, p.y)
    }
}

impl From<glam::Vec2> for Point {
    fn from(v: glam::Vec2) -> Self {
        Self::new(v.x, v.y)
    }
}

#[derive(Debug, Clone, Copy, Deserialize, Serialize)]
pub struct Bounds {
    pub min: Point,
    pub max: Point,
}

impl Bounds {
    pub fn contains(&self, p: Point) -> bool {
        p.x >= self.min.x && p.x <= self.max.x && p.y >= self.min.y && p.y <= self.max.y
    }

    pub fn size(&self) -> Point {
        Point::new(self.max.x - self.min.x, self.max.y - self.min.y)
    }
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct LevelWorld {
    pub bounds: Bounds,
    /// Falling below this line kills the player (Godot `KillZone`).
    pub kill_plane_y: f32,
    /// Downward acceleration in px/s^2.
    pub gravity: f32,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Level {
    /// Contract version. Bumped when the schema changes incompatibly.
    pub format: u32,
    pub name: String,
    pub world: LevelWorld,
    pub player_spawn: Point,
    #[serde(default)]
    pub entities: Vec<Entity>,
}

impl Level {
    pub fn from_json_str(json: &str) -> Result<Self> {
        Ok(serde_json::from_str(json)?)
    }

    pub fn from_path(path: impl AsRef<Path>) -> Result<Self> {
        let json = std::fs::read_to_string(path)?;
        Self::from_json_str(&json)
    }

    pub fn entity_count(&self) -> usize {
        self.entities.len()
    }

    pub fn coin_count(&self) -> usize {
        self.entities
            .iter()
            .filter(|e| matches!(e, Entity::Coin { .. }))
            .count()
    }

    pub fn blocking_count(&self) -> usize {
        self.entities.iter().filter(|e| e.is_blocking()).count()
    }

    /// Minimal structural checks. Gameplay rules are validated by the
    /// simulation itself.
    pub fn validate(&self) -> Result<()> {
        if self.format != 1 {
            return Err(format!("unsupported level format {} (expected 1)", self.format).into());
        }
        let b = self.world.bounds;
        if b.min.x >= b.max.x || b.min.y >= b.max.y {
            return Err("world bounds must have positive size".into());
        }
        if !b.contains(self.player_spawn) {
            return Err("player spawn is outside world bounds".into());
        }
        if self.world.gravity <= 0.0 {
            return Err("world gravity must be positive".into());
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Entity {
    Platform {
        name: String,
        pos: Point,
        size: Point,
        #[serde(default = "default_true")]
        casts_shadow: bool,
    },
    Coin {
        name: String,
        pos: Point,
    },
    Spike {
        name: String,
        pos: Point,
    },
    Spider {
        name: String,
        pos: Point,
        #[serde(default = "default_trigger_radius")]
        trigger_radius: f32,
        #[serde(default = "default_drop_delay")]
        drop_delay: f32,
        #[serde(default = "default_spider_gravity")]
        fall_gravity: f32,
        #[serde(default = "default_spider_max_fall")]
        max_fall_speed: f32,
        #[serde(default = "default_recover_delay")]
        recover_delay: f32,
        #[serde(default = "default_climb_speed")]
        climb_speed: f32,
    },
    Goal {
        name: String,
        pos: Point,
    },
    House {
        name: String,
        pos: Point,
        #[serde(default = "default_house_width")]
        width: f32,
        #[serde(default = "default_house_height")]
        height: f32,
        #[serde(default = "default_house_wall")]
        wall_thickness: f32,
        #[serde(default = "default_house_door")]
        door_height: f32,
    },
    Cave {
        name: String,
        pos: Point,
        #[serde(default = "default_cave_width")]
        width: f32,
        #[serde(default = "default_cave_height")]
        height: f32,
        #[serde(default = "default_cave_wall")]
        wall_thickness: f32,
        #[serde(default = "default_cave_entrance")]
        entrance_height: f32,
    },
    /// Render-only marker for an underground cave chamber. The solids are
    /// separate platforms; this entity only tells the renderer where to draw
    /// the rock backdrop and where moonlight must not reach.
    CaveTunnel {
        name: String,
        pos: Point,
        width: f32,
        height: f32,
    },
    /// A periodic water drip. `pos` is the ceiling source and `fall` is the
    /// distance to the landing point below it.
    Drip {
        name: String,
        pos: Point,
        #[serde(default = "default_drip_fall")]
        fall: f32,
        #[serde(default = "default_drip_period")]
        period: f32,
        #[serde(default = "default_drip_radius")]
        radius: f32,
    },
    Wall {
        name: String,
        pos: Point,
        size: Point,
    },
    KillZone {
        name: String,
        pos: Point,
        size: Point,
    },
}

impl Entity {
    pub fn name(&self) -> &str {
        match self {
            Entity::Platform { name, .. }
            | Entity::Coin { name, .. }
            | Entity::Spike { name, .. }
            | Entity::Spider { name, .. }
            | Entity::Goal { name, .. }
            | Entity::House { name, .. }
            | Entity::Cave { name, .. }
            | Entity::CaveTunnel { name, .. }
            | Entity::Drip { name, .. }
            | Entity::Wall { name, .. }
            | Entity::KillZone { name, .. } => name,
        }
    }

    pub fn position(&self) -> Point {
        match self {
            Entity::Platform { pos, .. }
            | Entity::Coin { pos, .. }
            | Entity::Spike { pos, .. }
            | Entity::Spider { pos, .. }
            | Entity::Goal { pos, .. }
            | Entity::House { pos, .. }
            | Entity::Cave { pos, .. }
            | Entity::CaveTunnel { pos, .. }
            | Entity::Drip { pos, .. }
            | Entity::Wall { pos, .. }
            | Entity::KillZone { pos, .. } => *pos,
        }
    }

    /// Static geometry that blocks movement, light and vision rays.
    pub fn is_blocking(&self) -> bool {
        matches!(
            self,
            Entity::Platform { .. }
                | Entity::Wall { .. }
                | Entity::House { .. }
                | Entity::Cave { .. }
        )
    }
}

fn default_true() -> bool {
    true
}

fn default_trigger_radius() -> f32 {
    90.0
}

fn default_drop_delay() -> f32 {
    0.06
}

fn default_spider_gravity() -> f32 {
    4200.0
}

fn default_spider_max_fall() -> f32 {
    1600.0
}

fn default_recover_delay() -> f32 {
    1.4
}

fn default_climb_speed() -> f32 {
    160.0
}

fn default_house_width() -> f32 {
    560.0
}

fn default_house_height() -> f32 {
    260.0
}

fn default_house_wall() -> f32 {
    24.0
}

fn default_house_door() -> f32 {
    150.0
}

fn default_cave_width() -> f32 {
    380.0
}

fn default_cave_height() -> f32 {
    220.0
}

fn default_cave_wall() -> f32 {
    30.0
}

fn default_cave_entrance() -> f32 {
    160.0
}

fn default_drip_fall() -> f32 {
    150.0
}

fn default_drip_period() -> f32 {
    2.4
}

fn default_drip_radius() -> f32 {
    300.0
}
