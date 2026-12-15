//! Cave goblins: periodic patrol, looking around and proximity dialogue.
//!
//! The simulation owns the goblin state machine and dialogue progression so
//! replays and behavior tests stay deterministic. Drawing, torch lighting and
//! the dialogue panel live in `crates/view`.

use glam::Vec2;

use crate::fog::DynamicMemory;
use crate::geometry::Rect;
use crate::input::InputFrame;
use crate::inventory::{Inventory, ItemKind};
use crate::level::{DialogueLine, Entity, Level};
use crate::player::PlayerState;

/// Bounding box of a goblin, matching the renderer silhouette.
pub const GOBLIN_SIZE: Vec2 = Vec2::new(28.0, 46.0);

pub const DEFAULT_WALK_RADIUS: f32 = 140.0;
pub const DEFAULT_WALK_SPEED: f32 = 45.0;
pub const DEFAULT_WALK_DURATION: f32 = 2.4;
pub const DEFAULT_PAUSE_DURATION: f32 = 2.4;
pub const DEFAULT_LOOK_INTERVAL: f32 = 0.9;
pub const DEFAULT_TALK_RADIUS: f32 = 120.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GoblinMode {
    Walking,
    Standing,
}

#[derive(Debug, Clone)]
pub struct Goblin {
    /// Entity index in the level, also the fog-memory id.
    pub entity_id: u64,
    /// Floor point the goblin stands on.
    pub pos: Vec2,
    pub home: Vec2,
    /// Horizontal facing: `1.0` right, `-1.0` left.
    pub facing: f32,
    pub mode: GoblinMode,
    mode_timer: f32,
    look_timer: f32,
    pub walk_radius: f32,
    pub walk_speed: f32,
    pub walk_duration: f32,
    pub pause_duration: f32,
    pub look_interval: f32,
    pub talk_radius: f32,
    pub has_torch: bool,
    pub dialogue: Vec<DialogueLine>,
    /// Everything the goblin carries; stealing removes items from here.
    pub inventory: Inventory,
    /// The player is close enough to start or continue a conversation.
    pub can_talk: bool,
}

impl Goblin {
    fn step(&mut self, dt: f32) {
        match self.mode {
            GoblinMode::Walking => {
                self.pos.x += self.facing * self.walk_speed * dt;
                self.mode_timer += dt;

                let min_x = self.home.x - self.walk_radius;
                let max_x = self.home.x + self.walk_radius;
                let hit_edge = self.pos.x <= min_x || self.pos.x >= max_x;
                if hit_edge {
                    self.pos.x = self.pos.x.clamp(min_x, max_x);
                }
                if hit_edge || self.mode_timer >= self.walk_duration {
                    self.stop_and_look();
                }
            }
            GoblinMode::Standing => {
                self.mode_timer += dt;
                self.look_timer += dt;

                if self.look_interval > 0.0 {
                    while self.look_timer >= self.look_interval {
                        self.look_timer -= self.look_interval;
                        self.facing = -self.facing;
                    }
                }

                if self.mode_timer >= self.pause_duration {
                    let min_x = self.home.x - self.walk_radius;
                    let max_x = self.home.x + self.walk_radius;
                    if (self.pos.x <= min_x + 0.01 && self.facing < 0.0)
                        || (self.pos.x >= max_x - 0.01 && self.facing > 0.0)
                    {
                        self.facing = -self.facing;
                    }
                    self.mode = GoblinMode::Walking;
                    self.mode_timer = 0.0;
                    self.look_timer = 0.0;
                }
            }
        }
    }

    fn stop_and_look(&mut self) {
        self.mode = GoblinMode::Standing;
        self.mode_timer = 0.0;
        self.look_timer = 0.0;
    }

    pub fn is_walking(&self) -> bool {
        self.mode == GoblinMode::Walking
    }

    pub fn is_talking_to(&self, player: &PlayerState) -> bool {
        let dx = player.pos.x - self.pos.x;
        let dy = player.pos.y - self.pos.y;
        (dx * dx + dy * dy).sqrt() <= self.talk_radius
    }

    /// Take the first item from the goblin's inventory. Stealing the torch
    /// also removes it from the goblin's hand.
    pub fn steal_item(&mut self) -> Option<ItemKind> {
        let item = self.inventory.take_one()?;
        if item == ItemKind::Torch {
            self.has_torch = false;
        }
        Some(item)
    }
}

#[derive(Debug, Clone, Default)]
pub struct Goblins {
    goblins: Vec<Goblin>,
    active: Option<usize>,
    line: usize,
    prev_interact: bool,
}

impl Goblins {
    pub fn from_level(level: &Level) -> Self {
        let mut goblins = Vec::new();

        for (index, entity) in level.entities.iter().enumerate() {
            let Entity::Goblin {
                pos,
                walk_radius,
                walk_speed,
                walk_duration,
                pause_duration,
                look_interval,
                talk_radius,
                has_torch,
                dialogue,
                ..
            } = entity
            else {
                continue;
            };

            let home = Vec2::new(pos.x, pos.y);
            let mut inventory = Inventory::new();
            if *has_torch {
                inventory.add_one(ItemKind::Torch);
            }
            goblins.push(Goblin {
                entity_id: index as u64,
                pos: home,
                home,
                facing: 1.0,
                mode: GoblinMode::Walking,
                mode_timer: 0.0,
                look_timer: 0.0,
                walk_radius: walk_radius.max(0.0),
                walk_speed: walk_speed.max(0.0),
                walk_duration: *walk_duration,
                pause_duration: *pause_duration,
                look_interval: *look_interval,
                talk_radius: *talk_radius,
                has_torch: *has_torch,
                dialogue: dialogue.clone(),
                inventory,
                can_talk: false,
            });
        }

        Self {
            goblins,
            active: None,
            line: 0,
            prev_interact: false,
        }
    }

    pub fn all(&self) -> &[Goblin] {
        &self.goblins
    }

    pub fn active_index(&self) -> Option<usize> {
        self.active
    }

    pub fn active_goblin(&self) -> Option<&Goblin> {
        self.active.and_then(|index| self.goblins.get(index))
    }

    pub fn active_line(&self) -> Option<&DialogueLine> {
        let index = self.active?;
        self.goblins.get(index)?.dialogue.get(self.line)
    }

    pub fn active_line_index(&self) -> usize {
        self.line
    }

    pub fn is_talking(&self) -> bool {
        self.active.is_some()
    }

    /// Any goblin is close enough to start a conversation right now.
    pub fn can_talk(&self) -> bool {
        !self.is_talking() && self.goblins.iter().any(|goblin| goblin.can_talk)
    }

    /// A goblin that can be talked to right now, used for the HUD prompt.
    pub fn talkable(&self) -> Option<&Goblin> {
        self.goblins.iter().find(|goblin| goblin.can_talk)
    }

    /// Nearest goblin with something to steal within `radius`.
    pub fn nearest_with_items(&self, origin: Vec2, radius: f32) -> Option<(usize, f32)> {
        self.goblins
            .iter()
            .enumerate()
            .filter(|(_, goblin)| !goblin.inventory.is_empty())
            .map(|(index, goblin)| (index, distance(goblin.pos, origin)))
            .filter(|(_, distance)| *distance <= radius)
            .min_by(|(_, a), (_, b)| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal))
    }

    pub fn steal_from(&mut self, index: usize) -> Option<ItemKind> {
        self.goblins.get_mut(index)?.steal_item()
    }

    pub fn tick(&mut self, dt: f32, input: InputFrame, player: &PlayerState) {
        for goblin in &mut self.goblins {
            goblin.can_talk = player.alive && goblin.is_talking_to(player);
        }

        let pressed = input.interact && !self.prev_interact;
        self.prev_interact = input.interact;

        // Close the conversation when the player walks away.
        if let Some(index) = self.active {
            let goblin = &self.goblins[index];
            let away = distance(goblin.pos, player.pos) > goblin.talk_radius * 1.5;
            if !player.alive || away {
                self.active = None;
                self.line = 0;
            }
        }

        if pressed {
            if let Some(index) = self.active {
                let line_count = self.goblins[index].dialogue.len();
                if self.line + 1 < line_count {
                    self.line += 1;
                } else {
                    self.active = None;
                    self.line = 0;
                }
            } else if player.alive {
                // Start with the nearest goblin in range.
                let nearest = self
                    .goblins
                    .iter()
                    .enumerate()
                    .filter(|(_, goblin)| goblin.can_talk && !goblin.dialogue.is_empty())
                    .min_by(|(_, a), (_, b)| {
                        distance(a.pos, player.pos)
                            .partial_cmp(&distance(b.pos, player.pos))
                            .unwrap_or(std::cmp::Ordering::Equal)
                    })
                    .map(|(index, _)| index);
                if let Some(index) = nearest {
                    self.active = Some(index);
                    self.line = 0;
                }
            }
        }

        for (index, goblin) in self.goblins.iter_mut().enumerate() {
            if Some(index) == self.active {
                // Stand still and face the hero while the dialogue is open.
                goblin.stop_and_look();
                let dx = player.pos.x - goblin.pos.x;
                if dx.abs() > 1.0 {
                    goblin.facing = dx.signum();
                }
                continue;
            }
            goblin.step(dt);
        }
    }

    /// Moving goblins for fog-memory tracking.
    pub fn memory_dynamic(&self) -> impl Iterator<Item = DynamicMemory> + '_ {
        self.goblins.iter().map(|goblin| DynamicMemory {
            id: goblin.entity_id,
            anchor: goblin.pos + Vec2::new(0.0, -GOBLIN_SIZE.y * 0.5),
            bounds: Rect::from_center_size(
                goblin.pos + Vec2::new(0.0, -GOBLIN_SIZE.y * 0.5),
                GOBLIN_SIZE,
            ),
            present: true,
        })
    }
}

fn distance(a: Vec2, b: Vec2) -> f32 {
    let dx = a.x - b.x;
    let dy = a.y - b.y;
    (dx * dx + dy * dy).sqrt()
}
