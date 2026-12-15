//! Static collision geometry built from the shared level JSON.
//!
//! Solids are indexed by a uniform grid so a query only touches nearby
//! rectangles. The same grid powers FOV raycasts and fog memory.

use glam::Vec2;

use crate::geometry::Rect;
use crate::level::{Entity, Level, Point};
use crate::spatial::{cell_coord, SpatialGrid, DEFAULT_CELL_SIZE};

#[derive(Debug)]
pub struct StaticWorld {
    solids: Vec<Rect>,
    grid: SpatialGrid,
}

impl StaticWorld {
    pub fn from_level(level: &Level) -> Self {
        let mut solids = Vec::new();

        for entity in &level.entities {
            match entity {
                Entity::Platform { pos, size, .. } => {
                    solids.push(Rect::from_center_size(point(*pos), point(*size)));
                }
                Entity::Wall { pos, size, .. } => {
                    solids.push(Rect::from_center_size(point(*pos), point(*size)));
                }
                Entity::House {
                    pos,
                    width,
                    height,
                    wall_thickness,
                    door_height,
                    ..
                } => push_building(
                    &mut solids,
                    *pos,
                    *width,
                    *height,
                    *wall_thickness,
                    door_height.min(height - 40.0),
                ),
                Entity::Cave {
                    pos,
                    width,
                    height,
                    wall_thickness,
                    entrance_height,
                    ..
                } => push_building(
                    &mut solids,
                    *pos,
                    *width,
                    *height,
                    *wall_thickness,
                    entrance_height.min(height - 50.0),
                ),
                Entity::Coin { .. }
                | Entity::Spike { .. }
                | Entity::Spider { .. }
                | Entity::Goal { .. }
                | Entity::CaveTunnel { .. }
                | Entity::Drip { .. }
                | Entity::Goblin { .. }
                | Entity::KillZone { .. } => {}
            }
        }

        let grid = SpatialGrid::build(&solids, DEFAULT_CELL_SIZE);
        Self { solids, grid }
    }

    pub fn solids(&self) -> &[Rect] {
        &self.solids
    }

    pub fn solid(&self, index: u32) -> Rect {
        self.solids[index as usize]
    }

    pub fn query_into(&self, area: Rect, out: &mut Vec<u32>) {
        self.grid.query_into(area, out);
    }

    /// Nearest solid hit along `dir` (normalized internally), up to `max_dist`.
    pub fn raycast(&self, origin: Vec2, dir: Vec2, max_dist: f32) -> Option<f32> {
        let length = dir.length();
        if max_dist <= 0.0 || length <= 1e-6 {
            return None;
        }
        let dir = dir / length;
        let cell = self.grid.cell_size();

        let (mut cx, mut cy) = cell_coord(origin, cell);

        let step_x = if dir.x > 0.0 {
            1
        } else if dir.x < 0.0 {
            -1
        } else {
            0
        };
        let step_y = if dir.y > 0.0 {
            1
        } else if dir.y < 0.0 {
            -1
        } else {
            0
        };

        let mut t_max_x = if step_x != 0 {
            let next_x = if step_x > 0 {
                (cx as f32 + 1.0) * cell
            } else {
                cx as f32 * cell
            };
            (next_x - origin.x) / dir.x
        } else {
            f32::INFINITY
        };
        let mut t_max_y = if step_y != 0 {
            let next_y = if step_y > 0 {
                (cy as f32 + 1.0) * cell
            } else {
                cy as f32 * cell
            };
            (next_y - origin.y) / dir.y
        } else {
            f32::INFINITY
        };

        let t_delta_x = if step_x != 0 {
            cell / dir.x.abs()
        } else {
            f32::INFINITY
        };
        let t_delta_y = if step_y != 0 {
            cell / dir.y.abs()
        } else {
            f32::INFINITY
        };

        let max_steps = ((max_dist / cell).ceil() as usize) * 4 + 16;
        let mut best: Option<f32> = None;

        for _ in 0..max_steps {
            if let Some(bucket) = self.grid.cell_items(cx, cy) {
                for &index in bucket {
                    let solid = self.solid(index);
                    if let Some(t) = crate::geometry::ray_rect_t(origin, dir, max_dist, solid) {
                        if t <= max_dist {
                            best = Some(best.map_or(t, |b| b.min(t)));
                        }
                    }
                }
                if best.is_some() {
                    return best;
                }
            }

            if t_max_x < t_max_y {
                if t_max_x > max_dist {
                    break;
                }
                cx += step_x;
                t_max_x += t_delta_x;
            } else {
                if t_max_y > max_dist {
                    break;
                }
                cy += step_y;
                t_max_y += t_delta_y;
            }
        }

        best
    }
}

/// Wall boxes of a house/cave, matching `_build_solid()` in GDScript:
/// two side walls above the opening plus a ceiling. `pos` is the floor
/// point at the middle of the building.
fn push_building(
    solids: &mut Vec<Rect>,
    pos: Point,
    width: f32,
    height: f32,
    wall_thickness: f32,
    opening_height: f32,
) {
    let t = wall_thickness;
    let wall_height = height - opening_height;
    let wall_center_y = -(height + opening_height) * 0.5;
    let base = point(pos);

    solids.push(Rect::from_center_size(
        base + Vec2::new(-width * 0.5 + t * 0.5, wall_center_y),
        Vec2::new(t, wall_height),
    ));
    solids.push(Rect::from_center_size(
        base + Vec2::new(width * 0.5 - t * 0.5, wall_center_y),
        Vec2::new(t, wall_height),
    ));
    solids.push(Rect::from_center_size(
        base + Vec2::new(0.0, -height - t * 0.5),
        Vec2::new(width + t * 2.0, t),
    ));
}

fn point(p: Point) -> Vec2 {
    Vec2::new(p.x, p.y)
}
