//! Axis-aligned geometry shared by collision, vision and fog memory.
//!
//! The current Godot level is built entirely from rectangles (platforms,
//! walls, house/cave boxes), so a deterministic AABB solver is both simpler
//! and easier to compare against `CharacterBody2D` than a full rigid-body
//! engine. Rapier can replace this layer later if shapes stop being AABBs.

use glam::Vec2;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rect {
    pub min: Vec2,
    pub max: Vec2,
}

impl Rect {
    pub fn new(min: Vec2, max: Vec2) -> Self {
        Self { min, max }
    }

    pub fn from_center_size(center: Vec2, size: Vec2) -> Self {
        let half = size * 0.5;
        Self {
            min: center - half,
            max: center + half,
        }
    }

    pub fn from_center_half(center: Vec2, half: Vec2) -> Self {
        Self {
            min: center - half,
            max: center + half,
        }
    }

    pub fn center(&self) -> Vec2 {
        (self.min + self.max) * 0.5
    }

    pub fn size(&self) -> Vec2 {
        self.max - self.min
    }

    pub fn half(&self) -> Vec2 {
        self.size() * 0.5
    }

    /// Strict overlap: touching edges do not count.
    pub fn intersects(&self, other: &Rect) -> bool {
        self.min.x < other.max.x
            && self.max.x > other.min.x
            && self.min.y < other.max.y
            && self.max.y > other.min.y
    }

    pub fn contains_point(&self, p: Vec2) -> bool {
        p.x >= self.min.x && p.x <= self.max.x && p.y >= self.min.y && p.y <= self.max.y
    }

    pub fn translated(&self, offset: Vec2) -> Rect {
        Rect {
            min: self.min + offset,
            max: self.max + offset,
        }
    }

    pub fn expanded(&self, margin: f32) -> Rect {
        Rect {
            min: self.min - Vec2::splat(margin),
            max: self.max + Vec2::splat(margin),
        }
    }

    pub fn union(&self, other: &Rect) -> Rect {
        Rect {
            min: self.min.min(other.min),
            max: self.max.max(other.max),
        }
    }
}

/// Nearest intersection of a ray with an AABB, expressed as a distance along
/// `dir`, provided it is within `max_dist`.
///
/// Uses the slab method. Touching the boundary counts as a hit.
pub fn ray_rect_t(origin: Vec2, dir: Vec2, max_dist: f32, rect: Rect) -> Option<f32> {
    let o = [origin.x, origin.y];
    let d = [dir.x, dir.y];
    let min = [rect.min.x, rect.min.y];
    let max = [rect.max.x, rect.max.y];

    let mut t_min = 0.0_f32;
    let mut t_max = max_dist;

    for axis in 0..2 {
        if d[axis].abs() < 1e-8 {
            if o[axis] < min[axis] || o[axis] > max[axis] {
                return None;
            }
        } else {
            let inv = 1.0 / d[axis];
            let mut t1 = (min[axis] - o[axis]) * inv;
            let mut t2 = (max[axis] - o[axis]) * inv;
            if t1 > t2 {
                std::mem::swap(&mut t1, &mut t2);
            }
            t_min = t_min.max(t1);
            t_max = t_max.min(t2);
            if t_min > t_max {
                return None;
            }
        }
    }

    Some(t_min)
}
