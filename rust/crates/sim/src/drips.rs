//! Periodic water drips in the cave.
//!
//! The simulation owns the timing so drops are deterministic for replays and
//! audio tests. Rendering and proximity audio read the same state from
//! `crates/view`; they do not invent their own clocks.

use glam::Vec2;

use crate::level::{Entity, Level};

pub const DEFAULT_DRIP_FALL: f32 = 150.0;
pub const DEFAULT_DRIP_PERIOD: f32 = 2.4;
pub const DEFAULT_DRIP_RADIUS: f32 = 300.0;

#[derive(Debug, Clone)]
pub struct Drip {
    /// Entity index in the level, kept for stable tests and presentation.
    pub entity_id: u64,
    /// Ceiling point where the drop starts.
    pub pos: Vec2,
    /// Distance from the ceiling point to the landing point.
    pub fall: f32,
    /// Seconds between drops.
    pub period: f32,
    /// Maximum distance at which the drop can be heard.
    pub radius: f32,
    /// Current position in the drop cycle, in seconds.
    pub phase: f32,
    /// Tick when the current drop landed, if it has landed at least once.
    pub landed_tick: Option<u64>,
}

impl Drip {
    /// 0 at the ceiling, 1 at the landing point.
    pub fn progress(&self) -> f32 {
        (self.phase / self.period).clamp(0.0, 1.0)
    }

    pub fn drop_pos(&self) -> Vec2 {
        self.pos + Vec2::new(0.0, self.progress() * self.fall)
    }

    pub fn landing_pos(&self) -> Vec2 {
        self.pos + Vec2::new(0.0, self.fall)
    }
}

#[derive(Debug, Clone, Default)]
pub struct Drips {
    drips: Vec<Drip>,
}

impl Drips {
    pub fn from_level(level: &Level) -> Self {
        let mut drips = Vec::new();

        for (index, entity) in level.entities.iter().enumerate() {
            let Entity::Drip {
                pos,
                fall,
                period,
                radius,
                ..
            } = entity
            else {
                continue;
            };

            let period = *period;
            let period = if period > 0.0 {
                period
            } else {
                DEFAULT_DRIP_PERIOD
            };
            // Stagger the phases so several drips in one cave do not all
            // land on the same tick.
            let phase = (index as f32 * 0.37) % period;

            drips.push(Drip {
                entity_id: index as u64,
                pos: Vec2::new(pos.x, pos.y),
                fall: fall.max(0.0),
                period,
                radius: radius.max(0.0),
                phase,
                landed_tick: None,
            });
        }

        Self { drips }
    }

    pub fn tick(&mut self, dt: f32, tick: u64) {
        for drip in &mut self.drips {
            drip.phase += dt;
            while drip.phase >= drip.period {
                drip.phase -= drip.period;
                drip.landed_tick = Some(tick);
            }
        }
    }

    pub fn all(&self) -> &[Drip] {
        &self.drips
    }

    /// Drops that landed in `(after, through]`. Audio uses this so several
    /// simulation steps in one rendered frame do not lose an event.
    pub fn landed_between(&self, after: u64, through: u64) -> impl Iterator<Item = &Drip> {
        self.drips.iter().filter(move |drip| {
            drip.landed_tick
                .map(|tick| tick > after && tick <= through)
                .unwrap_or(false)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::level::{Bounds, LevelWorld, Point};

    fn level_with_drip(period: f32) -> Level {
        Level {
            format: 1,
            name: "drip_test".to_string(),
            world: LevelWorld {
                bounds: Bounds {
                    min: Point::new(-100.0, -100.0),
                    max: Point::new(100.0, 100.0),
                },
                kill_plane_y: 1000.0,
                gravity: 1500.0,
            },
            player_spawn: Point::new(0.0, 0.0),
            entities: vec![Entity::Drip {
                name: "Drip".to_string(),
                pos: Point::new(0.0, -50.0),
                fall: 50.0,
                period,
                radius: 300.0,
            }],
        }
    }

    #[test]
    fn a_drip_lands_once_per_period() {
        let mut drips = Drips::from_level(&level_with_drip(1.0));
        // 1/64 is exact in binary, so the period boundary is deterministic.
        let dt = 1.0 / 64.0;

        for tick in 1..=32 {
            drips.tick(dt, tick);
        }
        assert_eq!(drips.all()[0].landed_tick, None);

        for tick in 33..=65 {
            drips.tick(dt, tick);
        }
        assert_eq!(drips.all()[0].landed_tick, Some(64));
        assert_eq!(drips.landed_between(63, 65).count(), 1);
        assert_eq!(drips.landed_between(64, 65).count(), 0);
    }

    #[test]
    fn a_drop_moves_from_the_ceiling_to_the_landing_point() {
        let mut drips = Drips::from_level(&level_with_drip(1.0));
        let dt = 1.0 / 60.0;

        drips.tick(dt, 1);
        let start = drips.all()[0].drop_pos();
        for tick in 2..=30 {
            drips.tick(dt, tick);
        }
        let middle = drips.all()[0].drop_pos();

        assert!(start.y < middle.y);
        assert_eq!(drips.all()[0].landing_pos(), Vec2::new(0.0, 0.0));
    }
}
