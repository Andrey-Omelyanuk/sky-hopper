//! Deterministic synthetic objects for scalability scenarios.
//!
//! The generated level is a clone of the base level with extra coins (fog
//! memory load) and platforms (solid/vision load). Positions come from a
//! fixed LCG so the same `seed` produces the same scene in every run.

use crate::level::{Entity, Level, Point};

#[derive(Debug, Clone, Copy, Default)]
pub struct SyntheticOptions {
    pub memory: usize,
    pub solids: usize,
    pub seed: u64,
}

pub fn with_synthetic(base: &Level, options: SyntheticOptions) -> Level {
    if options.memory == 0 && options.solids == 0 {
        return base.clone();
    }

    let mut level = base.clone();
    let mut rng = Lcg::new(options.seed ^ 0x9e37_79b9_7f4a_7c15);

    let min_x = base.world.bounds.min.x + 64.0;
    let max_x = base.world.bounds.max.x - 64.0;
    let ground = base.world.kill_plane_y;

    // Coins sit in the playable band, where the vision cone sweeps.
    let coin_min_y = ground - 650.0;
    let coin_max_y = ground - 130.0;
    for index in 0..options.memory {
        let pos = Point::new(rng.range(min_x, max_x), rng.range(coin_min_y, coin_max_y));
        level.entities.push(Entity::Coin {
            name: format!("SyntheticCoin{index}"),
            pos,
        });
    }

    // Platforms sit mostly above the player; they cast shadows and block rays.
    let solid_min_y = ground - 950.0;
    let solid_max_y = ground - 550.0;
    for index in 0..options.solids {
        let pos = Point::new(rng.range(min_x, max_x), rng.range(solid_min_y, solid_max_y));
        level.entities.push(Entity::Platform {
            name: format!("SyntheticPlatform{index}"),
            pos,
            size: Point::new(48.0, 16.0),
            casts_shadow: true,
        });
    }

    level
}

struct Lcg(u64);

impl Lcg {
    fn new(seed: u64) -> Self {
        Self(seed.max(1))
    }

    fn next_u64(&mut self) -> u64 {
        self.0 = self
            .0
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        self.0
    }

    fn range(&mut self, min: f32, max: f32) -> f32 {
        let unit = (self.next_u64() >> 11) as f64 / ((1_u64 << 53) as f64);
        min + (max - min) * unit as f32
    }
}
