//! Vision cone: 128 rays cast against static solids.
//!
//! Mirrors `scripts/vision_mask.gd` and `scripts/vision.gd`: the cone is
//! clipped by walls and platforms, not by its nominal range, so the visible
//! window follows the level geometry.

use glam::Vec2;

use crate::world::StaticWorld;

pub const RAY_COUNT: usize = 128;
/// 150-degree cone: 75 degrees to each side of the facing direction.
pub const HALF_ANGLE: f32 = 1.308_996_9;
/// Visibility stops at this distance even when no wall blocks the ray. It is
/// shorter than the visible screen diagonal, so the cone has a visible edge.
pub const VISION_RANGE: f32 = 600.0;
/// Fog memory only checks objects within the visible range.
pub const MEMORY_RANGE: f32 = VISION_RANGE;

#[derive(Debug, Clone)]
pub struct Vision {
    pub distances: Vec<f32>,
    pub ray_count: usize,
    pub half_angle: f32,
    pub range: f32,
    pub memory_range: f32,
    pub facing: f32,
    pub origin: Vec2,
}

impl Default for Vision {
    fn default() -> Self {
        Self::new()
    }
}

impl Vision {
    pub fn new() -> Self {
        Self {
            distances: vec![VISION_RANGE; RAY_COUNT],
            ray_count: RAY_COUNT,
            half_angle: HALF_ANGLE,
            range: VISION_RANGE,
            memory_range: MEMORY_RANGE,
            facing: 0.0,
            origin: Vec2::ZERO,
        }
    }

    pub fn clear(&mut self) {
        self.distances.fill(self.range);
    }

    /// Cast the cone from `origin` in `facing` direction.
    pub fn cast(&mut self, world: &StaticWorld, origin: Vec2, facing: f32) {
        self.origin = origin;
        self.facing = facing;

        if self.ray_count <= 1 {
            self.distances.fill(self.range);
            return;
        }

        let step = (2.0 * self.half_angle) / (self.ray_count - 1) as f32;
        let start = facing - self.half_angle;

        for (index, distance) in self.distances.iter_mut().enumerate() {
            let angle = start + step * index as f32;
            let dir = Vec2::new(angle.cos(), angle.sin());
            *distance = world.raycast(origin, dir, self.range).unwrap_or(self.range);
        }
    }

    pub fn nearest_hit(&self) -> f32 {
        self.distances.iter().copied().fold(self.range, f32::min)
    }

    /// Wall distance for a direction relative to the cone centre, linearly
    /// interpolated between the stored rays (same idea as the mask shader).
    pub fn distance_at(&self, relative_angle: f32) -> f32 {
        if self.ray_count <= 1 {
            return self.range;
        }
        let last = (self.ray_count - 1) as f32;
        let t =
            ((relative_angle + self.half_angle) / (2.0 * self.half_angle) * last).clamp(0.0, last);
        let i0 = t.floor() as usize;
        let i1 = (i0 + 1).min(self.ray_count - 1);
        let frac = t - i0 as f32;
        self.distances[i0] * (1.0 - frac) + self.distances[i1] * frac
    }
}
