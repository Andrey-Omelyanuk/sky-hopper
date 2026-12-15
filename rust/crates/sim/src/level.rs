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

use std::path::{Path, PathBuf};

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

#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
pub struct DialogueLine {
    pub speaker: String,
    pub text: String,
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

    pub fn to_json_string(&self) -> Result<String> {
        let mut json = serde_json::to_string_pretty(self)?;
        json.push('\n');
        Ok(json)
    }

    /// Write the level back to the shared JSON contract. The editor uses this
    /// so a change made in one runtime is visible to the other on the next
    /// level load.
    pub fn save_to_path(&self, path: impl AsRef<Path>) -> Result<()> {
        let path = path.as_ref();
        if let Some(parent) = path.parent() {
            if !parent.as_os_str().is_empty() {
                std::fs::create_dir_all(parent)?;
            }
        }
        std::fs::write(path, self.to_json_string()?)?;
        Ok(())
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
    /// A talkable cave goblin. `pos` is the floor point the goblin stands on.
    Goblin {
        name: String,
        pos: Point,
        #[serde(default = "default_goblin_walk_radius")]
        walk_radius: f32,
        #[serde(default = "default_goblin_walk_speed")]
        walk_speed: f32,
        #[serde(default = "default_goblin_walk_duration")]
        walk_duration: f32,
        #[serde(default = "default_goblin_pause_duration")]
        pause_duration: f32,
        #[serde(default = "default_goblin_look_interval")]
        look_interval: f32,
        #[serde(default = "default_goblin_talk_radius")]
        talk_radius: f32,
        #[serde(default = "default_true")]
        has_torch: bool,
        #[serde(default)]
        dialogue: Vec<DialogueLine>,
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

/// Shared level list used by every runtime's menu.
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct LevelEntry {
    pub id: String,
    pub name: String,
    pub file: String,
    pub title: String,
    #[serde(default)]
    pub title_en: String,
    #[serde(default)]
    pub subtitle: String,
    #[serde(default)]
    pub subtitle_en: String,
    #[serde(default)]
    pub scene: String,
    #[serde(default)]
    pub template: String,
}

impl LevelEntry {
    pub fn path(&self, root: &Path) -> PathBuf {
        root.join(&self.file)
    }

    /// Macroquad's built-in font has no Cyrillic glyphs (and some punctuation
    /// can corrupt its atlas), so the Rust menu prefers an ASCII label and
    /// falls back to the ASCII `name`/`file` fields. Godot keeps the Russian
    /// `title`/`subtitle`.
    pub fn display_title(&self) -> &str {
        if self.title_en.is_empty() {
            &self.name
        } else {
            &self.title_en
        }
    }

    pub fn display_subtitle(&self) -> &str {
        if self.subtitle_en.is_empty() {
            &self.file
        } else {
            &self.subtitle_en
        }
    }
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct LevelManifest {
    pub format: u32,
    pub levels: Vec<LevelEntry>,
}

impl LevelManifest {
    pub fn from_json_str(json: &str) -> Result<Self> {
        Ok(serde_json::from_str(json)?)
    }

    pub fn from_path(path: impl AsRef<Path>) -> Result<Self> {
        let json = std::fs::read_to_string(path)?;
        Self::from_json_str(&json)
    }

    pub fn default_path() -> PathBuf {
        levels_dir().join("index.json")
    }

    pub fn from_default() -> Result<Self> {
        Self::from_path(Self::default_path())
    }

    pub fn validate(&self) -> Result<()> {
        if self.format != 1 {
            return Err(format!("unsupported manifest format {}", self.format).into());
        }
        if self.levels.is_empty() {
            return Err("level manifest is empty".into());
        }
        Ok(())
    }
}

/// Directory that contains `index.json`, `level1.json` and the replays.
pub fn levels_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../levels")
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
            | Entity::Goblin { name, .. }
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
            | Entity::Goblin { pos, .. }
            | Entity::Wall { pos, .. }
            | Entity::KillZone { pos, .. } => *pos,
        }
    }

    pub fn kind(&self) -> &'static str {
        match self {
            Entity::Platform { .. } => "platform",
            Entity::Coin { .. } => "coin",
            Entity::Spike { .. } => "spike",
            Entity::Spider { .. } => "spider",
            Entity::Goal { .. } => "goal",
            Entity::House { .. } => "house",
            Entity::Cave { .. } => "cave",
            Entity::CaveTunnel { .. } => "cave_tunnel",
            Entity::Drip { .. } => "drip",
            Entity::Goblin { .. } => "goblin",
            Entity::Wall { .. } => "wall",
            Entity::KillZone { .. } => "kill_zone",
        }
    }

    /// Buildings and drip sources are not editable in the first editor.
    pub fn editable(&self) -> bool {
        !matches!(
            self,
            Entity::House { .. }
                | Entity::Cave { .. }
                | Entity::CaveTunnel { .. }
                | Entity::Drip { .. }
        )
    }

    pub fn set_position(&mut self, new_pos: Point) {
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
            | Entity::Goblin { pos, .. }
            | Entity::Wall { pos, .. }
            | Entity::KillZone { pos, .. } => *pos = new_pos,
        }
    }

    pub fn size(&self) -> Option<Point> {
        match self {
            Entity::Platform { size, .. }
            | Entity::Wall { size, .. }
            | Entity::KillZone { size, .. } => Some(*size),
            _ => None,
        }
    }

    pub fn set_size(&mut self, new_size: Point) {
        let clamped = Point::new(new_size.x.max(8.0), new_size.y.max(8.0));
        match self {
            Entity::Platform { size, .. }
            | Entity::Wall { size, .. }
            | Entity::KillZone { size, .. } => *size = clamped,
            _ => {}
        }
    }

    /// Axis-aligned bounds used by the editor's mouse hit testing.
    pub fn aabb(&self) -> Option<(Point, Point)> {
        let c = self.position();
        Some(match self {
            Entity::Platform { size, .. }
            | Entity::Wall { size, .. }
            | Entity::KillZone { size, .. } => (
                Point::new(c.x - size.x * 0.5, c.y - size.y * 0.5),
                Point::new(c.x + size.x * 0.5, c.y + size.y * 0.5),
            ),
            Entity::House { width, height, .. }
            | Entity::Cave { width, height, .. }
            | Entity::CaveTunnel { width, height, .. } => (
                Point::new(c.x - *width * 0.5, c.y - *height),
                Point::new(c.x + *width * 0.5, c.y),
            ),
            Entity::Coin { .. } => (
                Point::new(c.x - 14.0, c.y - 14.0),
                Point::new(c.x + 14.0, c.y + 14.0),
            ),
            Entity::Spike { .. } => (
                Point::new(c.x - 22.0, c.y - 9.0),
                Point::new(c.x + 22.0, c.y + 9.0),
            ),
            Entity::Spider { .. } => (
                Point::new(c.x - 16.0, c.y - 16.0),
                Point::new(c.x + 16.0, c.y + 16.0),
            ),
            Entity::Goal { .. } => (
                Point::new(c.x - 36.0, c.y - 150.0),
                Point::new(c.x + 36.0, c.y),
            ),
            Entity::Drip { fall, .. } => (
                Point::new(c.x - 4.0, c.y),
                Point::new(c.x + 4.0, c.y + *fall),
            ),
            Entity::Goblin { .. } => (
                Point::new(c.x - 16.0, c.y - 48.0),
                Point::new(c.x + 16.0, c.y),
            ),
        })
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

fn default_goblin_walk_radius() -> f32 {
    140.0
}

fn default_goblin_walk_speed() -> f32 {
    45.0
}

fn default_goblin_walk_duration() -> f32 {
    2.4
}

fn default_goblin_pause_duration() -> f32 {
    2.4
}

fn default_goblin_look_interval() -> f32 {
    0.9
}

fn default_goblin_talk_radius() -> f32 {
    120.0
}
