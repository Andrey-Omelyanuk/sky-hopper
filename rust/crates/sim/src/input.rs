//! Replayable input.
//!
//! `aim` is a world-space point used to rotate the vision cone. When it is
//! absent, the player keeps the current facing (right by default), which is
//! enough for movement-only replays.

use serde::{Deserialize, Serialize};

use crate::level::Point;

/// Active weapon slot. `None` hides the weapon, matching `player.gd`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Weapon {
    #[default]
    None,
    Laser,
    Fireball,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Deserialize, Serialize)]
pub struct InputFrame {
    #[serde(default)]
    pub move_x: f32,
    #[serde(default)]
    pub jump: bool,
    #[serde(default)]
    pub aim: Option<Point>,
    #[serde(default)]
    pub shoot: bool,
    #[serde(default)]
    pub interact: bool,
    /// Steal from a nearby living creature or loot a nearby corpse.
    #[serde(default)]
    pub steal: bool,
    #[serde(default)]
    pub weapon: Weapon,
}
