//! Per-tick player trace and summary shared by the Rust and Godot harnesses.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq)]
pub struct PlayerFrame {
    pub tick: u64,
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub grounded: bool,
    pub alive: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct MovementSummary {
    pub start_x: f32,
    pub start_y: f32,
    pub final_x: f32,
    pub final_y: f32,
    pub jump_tick: Option<u64>,
    pub landed_tick: Option<u64>,
    pub apex_tick: Option<u64>,
    pub apex_y: Option<f32>,
    /// Apex height above the position where the jump started.
    pub apex_height: Option<f32>,
    pub air_time_ticks: Option<u64>,
    pub horizontal_distance: Option<f32>,
    pub max_speed: f32,
    pub died_tick: Option<u64>,
}

impl MovementSummary {
    pub fn from_frames(frames: &[PlayerFrame]) -> Option<Self> {
        let first = frames.first()?;
        let last = frames.last()?;

        let jump_tick = frames.iter().find(|f| f.vy < -1.0).map(|f| f.tick);
        let landed_tick = jump_tick.and_then(|jump| {
            frames
                .iter()
                .find(|f| f.tick > jump && f.grounded)
                .map(|f| f.tick)
        });

        let (apex_y, apex_tick) = match (jump_tick, landed_tick) {
            (Some(jump), Some(landed)) => {
                let range = &frames[jump as usize..=landed as usize];
                range
                    .iter()
                    .min_by(|a, b| a.y.total_cmp(&b.y))
                    .map(|f| (f.y, Some(f.tick)))
                    .unwrap_or((first.y, None))
            }
            (Some(jump), None) => {
                let range = &frames[jump as usize..];
                range
                    .iter()
                    .min_by(|a, b| a.y.total_cmp(&b.y))
                    .map(|f| (f.y, Some(f.tick)))
                    .unwrap_or((first.y, None))
            }
            _ => {
                let best = frames.iter().min_by(|a, b| a.y.total_cmp(&b.y));
                match best {
                    Some(f) => (f.y, Some(f.tick)),
                    None => (first.y, None),
                }
            }
        };

        let jump_frame = jump_tick.map(|tick| &frames[tick as usize]);
        let landed_frame = landed_tick.map(|tick| &frames[tick as usize]);

        let apex_height = jump_frame.map(|jump| jump.y - apex_y);
        let air_time_ticks = match (jump_tick, landed_tick) {
            (Some(jump), Some(landed)) => Some(landed - jump),
            _ => None,
        };
        let horizontal_distance = match (jump_frame, landed_frame) {
            (Some(jump), Some(landed)) => Some(landed.x - jump.x),
            _ => None,
        };

        let max_speed = frames
            .iter()
            .map(|f| (f.vx * f.vx + f.vy * f.vy).sqrt())
            .fold(0.0_f32, f32::max);

        Some(Self {
            start_x: first.x,
            start_y: first.y,
            final_x: last.x,
            final_y: last.y,
            jump_tick,
            landed_tick,
            apex_tick,
            apex_y: Some(apex_y),
            apex_height,
            air_time_ticks,
            horizontal_distance,
            max_speed,
            died_tick: frames.iter().find(|f| !f.alive).map(|f| f.tick),
        })
    }
}
