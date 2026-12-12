//! Sparse input replays shared with the Godot headless harness.
//!
//! A frame only needs to be present when input changes; the last frame is
//! held until the next one. `tick` is a 0-based simulation tick.

use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::input::InputFrame;
use crate::level::Result;

pub const REPLAY_FORMAT: u32 = 1;
pub const REPLAY_TICK_RATE: u32 = 60;

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Replay {
    pub format: u32,
    pub level: String,
    #[serde(default = "default_tick_rate")]
    pub tick_rate: u32,
    #[serde(default)]
    pub seed: u64,
    /// Total run length. When zero, the last frame tick + 1 is used.
    #[serde(default)]
    pub ticks: u64,
    pub frames: Vec<ReplayFrame>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct ReplayFrame {
    pub tick: u64,
    #[serde(flatten)]
    pub input: InputFrame,
}

impl Replay {
    pub fn from_json_str(json: &str) -> Result<Self> {
        Ok(serde_json::from_str(json)?)
    }

    pub fn from_path(path: impl AsRef<Path>) -> Result<Self> {
        let json = std::fs::read_to_string(path)?;
        Self::from_json_str(&json)
    }

    pub fn validate(&self, level_name: Option<&str>) -> Result<()> {
        if self.format != REPLAY_FORMAT {
            return Err(format!(
                "unsupported replay format {} (expected {REPLAY_FORMAT})",
                self.format
            )
            .into());
        }
        if self.tick_rate != REPLAY_TICK_RATE {
            return Err(format!(
                "replay tick rate {} does not match the fixed {REPLAY_TICK_RATE} Hz simulation",
                self.tick_rate
            )
            .into());
        }
        if self.frames.is_empty() {
            return Err("replay has no frames".into());
        }
        if let Some(name) = level_name {
            if self.level != name {
                return Err(format!(
                    "replay is for level '{}' but '{}' was loaded",
                    self.level, name
                )
                .into());
            }
        }

        let mut previous = None;
        for frame in &self.frames {
            if let Some(prev) = previous {
                if frame.tick < prev {
                    return Err("replay frames must be sorted by tick".into());
                }
            }
            previous = Some(frame.tick);
        }
        Ok(())
    }

    pub fn total_ticks(&self) -> u64 {
        if self.ticks > 0 {
            self.ticks
        } else {
            self.frames.last().map(|f| f.tick + 1).unwrap_or(0)
        }
    }
}

/// Applies sparse frames sequentially. Call `advance(tick)` once per tick.
pub struct ReplayCursor<'a> {
    replay: &'a Replay,
    cursor: usize,
    current: InputFrame,
}

impl<'a> ReplayCursor<'a> {
    pub fn new(replay: &'a Replay) -> Self {
        Self {
            replay,
            cursor: 0,
            current: InputFrame::default(),
        }
    }

    pub fn advance(&mut self, tick: u64) -> InputFrame {
        while let Some(frame) = self.replay.frames.get(self.cursor) {
            if frame.tick > tick {
                break;
            }
            self.current = frame.input;
            self.cursor += 1;
        }
        self.current
    }
}

fn default_tick_rate() -> u32 {
    REPLAY_TICK_RATE
}
