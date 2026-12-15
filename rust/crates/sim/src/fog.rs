//! Fog of war / character memory.
//!
//! A data-oriented take on `scripts/fog_memory.gd`. Blocking objects
//! (platforms, walls, house, cave) stay in memory forever once seen; other
//! objects keep their last seen state. The accumulated seen grid only stores
//! cells that fall inside the current cone, so a large platform is remembered
//! only where it was actually visible.
//!
//! Visibility reuses the 128 FOV rays instead of casting a separate ray per
//! object: a point is visible when it lies inside the cone and is not farther
//! than the wall distance for its angle. This keeps the per-tick cost close to
//! O(candidates) and scales to thousands of objects.

use std::mem;

use glam::Vec2;
use serde::Serialize;

use crate::geometry::{ray_rect_t, Rect};
use crate::level::{Entity, Level};
use crate::spatial::{SpatialGrid, DEFAULT_CELL_SIZE};
use crate::vision::Vision;

pub const SEEN_CELL_SIZE: f32 = 4.0;
pub const SEEN_MARGIN: f32 = 128.0;
pub const REVEAL_BUDGET: usize = 1500;
/// Tolerance so a surface that the ray itself hit still counts as visible.
const VISIBILITY_MARGIN: f32 = 6.0;

/// A moving object whose last seen position should update while it is
/// visible. Coins and static geometry are baked into the level instead.
#[derive(Debug, Clone, Copy)]
pub struct DynamicMemory {
    pub id: u64,
    pub anchor: Vec2,
    pub bounds: Rect,
    pub present: bool,
}

#[derive(Debug, Clone, Copy, Default, Serialize)]
pub struct MemoryStats {
    pub entries: usize,
    pub candidates: usize,
    pub visible: usize,
    pub remembered: usize,
    pub seen_cells: usize,
    pub revealed_last_tick: usize,
}

#[derive(Debug, Clone)]
pub struct MemoryEntry {
    pub id: u64,
    pub kind: &'static str,
    pub anchor: Vec2,
    pub bounds: Rect,
    pub samples: Vec<Vec2>,
    pub blocking: bool,
    pub unique: bool,
    pub permanent: bool,
    pub present: bool,
    pub seen: bool,
    pub visible: bool,
    pub last_seen_bounds: Option<Rect>,
    /// Moving entries leave their original spatial-grid cell, so the renderer
    /// cannot find them through the static grid alone.
    pub dynamic: bool,
}

impl MemoryEntry {
    /// The object was seen before and is outside the current cone, so the
    /// renderer should draw it as a pale memory silhouette.
    pub fn remembered(&self) -> bool {
        self.present && self.seen && !self.visible
    }

    fn from_entity(id: u64, entity: &Entity) -> Option<Self> {
        let (kind, anchor, bounds, samples, blocking, unique, permanent) = match entity {
            Entity::Platform { pos, size, .. } => {
                let bounds = Rect::from_center_size(point(*pos), point(*size));
                let samples = top_samples(&bounds);
                (
                    "platform",
                    Vec2::new(bounds.center().x, bounds.min.y),
                    bounds,
                    samples,
                    true,
                    true,
                    true,
                )
            }
            Entity::Wall { pos, size, .. } => {
                let bounds = Rect::from_center_size(point(*pos), point(*size));
                let samples = corner_samples(&bounds);
                ("wall", bounds.center(), bounds, samples, true, true, true)
            }
            Entity::House {
                pos,
                width,
                height,
                wall_thickness,
                ..
            } => building_entry(*pos, *width, *height, *wall_thickness, "house"),
            Entity::Cave {
                pos,
                width,
                height,
                wall_thickness,
                ..
            } => building_entry(*pos, *width, *height, *wall_thickness, "cave"),
            Entity::Coin { pos, .. } => {
                let center = point(*pos);
                let bounds = Rect::from_center_size(center, Vec2::splat(16.0));
                ("coin", center, bounds, vec![center], false, true, false)
            }
            Entity::Spike { pos, .. } => {
                let base = point(*pos);
                let bounds = Rect::new(base + Vec2::new(-20.0, -16.0), base + Vec2::new(20.0, 0.0));
                let samples = vec![
                    Vec2::new(bounds.min.x, bounds.min.y),
                    Vec2::new(bounds.center().x, bounds.min.y),
                    Vec2::new(bounds.max.x, bounds.min.y),
                ];
                (
                    "spike",
                    bounds.center(),
                    bounds,
                    samples,
                    false,
                    true,
                    false,
                )
            }
            Entity::Goal { pos, .. } => {
                let base = point(*pos);
                let bounds = Rect::new(base + Vec2::new(0.0, -112.0), base + Vec2::new(60.0, 0.0));
                let samples = corner_samples(&bounds);
                ("goal", bounds.center(), bounds, samples, false, true, false)
            }
            Entity::Spider { pos, .. } => {
                let center = point(*pos);
                let bounds = Rect::from_center_size(center, Vec2::splat(28.0));
                ("spider", center, bounds, vec![center], false, true, false)
            }
            Entity::Goblin { pos, .. } => {
                let base = point(*pos);
                let center = base - Vec2::new(0.0, 23.0);
                let bounds = Rect::from_center_size(center, Vec2::new(28.0, 46.0));
                ("goblin", center, bounds, vec![center], false, true, false)
            }
            Entity::CaveTunnel { .. } | Entity::Drip { .. } | Entity::KillZone { .. } => {
                return None
            }
        };

        Some(Self {
            id,
            kind,
            anchor,
            bounds,
            samples,
            blocking,
            unique,
            permanent,
            present: true,
            seen: false,
            visible: false,
            last_seen_bounds: None,
            dynamic: matches!(entity, Entity::Spider { .. } | Entity::Goblin { .. }),
        })
    }
}

fn building_entry(
    pos: crate::level::Point,
    width: f32,
    height: f32,
    wall_thickness: f32,
    kind: &'static str,
) -> (&'static str, Vec2, Rect, Vec<Vec2>, bool, bool, bool) {
    let base = point(pos);
    let t = wall_thickness;
    let bounds = Rect::new(
        base + Vec2::new(-width * 0.5 - t, -height - t),
        base + Vec2::new(width * 0.5 + t, 0.0),
    );
    let samples = corner_samples(&bounds);
    (
        kind,
        Vec2::new(base.x, base.y - height * 0.5),
        bounds,
        samples,
        true,
        true,
        true,
    )
}

fn top_samples(rect: &Rect) -> Vec<Vec2> {
    let center = rect.center();
    vec![
        Vec2::new(rect.min.x, rect.min.y),
        Vec2::new(center.x, rect.min.y),
        Vec2::new(rect.max.x, rect.min.y),
        center,
    ]
}

fn corner_samples(rect: &Rect) -> Vec<Vec2> {
    let center = rect.center();
    vec![
        rect.min,
        Vec2::new(rect.min.x, rect.max.y),
        rect.max,
        Vec2::new(rect.max.x, rect.min.y),
        center,
    ]
}

#[derive(Debug)]
pub struct FogMemory {
    entries: Vec<MemoryEntry>,
    grid: SpatialGrid,
    dynamic_indices: Vec<u32>,
    seen: SeenGrid,
    stats: MemoryStats,
    candidates: Vec<u32>,
}

impl FogMemory {
    pub fn from_level(level: &Level) -> Self {
        let entries: Vec<MemoryEntry> = level
            .entities
            .iter()
            .enumerate()
            .filter_map(|(index, entity)| MemoryEntry::from_entity(index as u64, entity))
            .collect();

        let rects: Vec<Rect> = entries.iter().map(|entry| entry.bounds).collect();
        let grid = SpatialGrid::build(&rects, DEFAULT_CELL_SIZE);
        let dynamic_indices: Vec<u32> = entries
            .iter()
            .enumerate()
            .filter(|(_, entry)| entry.dynamic)
            .map(|(index, _)| index as u32)
            .collect();

        let seen_bounds = Rect::new(
            point(level.world.bounds.min) - Vec2::splat(SEEN_MARGIN),
            point(level.world.bounds.max) + Vec2::splat(SEEN_MARGIN),
        );
        let seen = SeenGrid::new(seen_bounds, SEEN_CELL_SIZE);

        Self {
            entries,
            grid,
            dynamic_indices,
            seen,
            stats: MemoryStats::default(),
            candidates: Vec::new(),
        }
    }

    pub fn entries(&self) -> &[MemoryEntry] {
        &self.entries
    }

    pub fn stats(&self) -> MemoryStats {
        self.stats
    }

    pub fn seen_cells(&self) -> usize {
        self.seen.seen_count()
    }

    /// Side length of one seen-grid cell in world pixels.
    pub fn seen_cell_size(&self) -> f32 {
        self.seen.cell
    }

    /// World-space centers of every revealed seen cell.
    ///
    /// Used by the renderer for its optional debug overlay; game logic never
    /// needs to walk the whole grid.
    pub fn seen_cell_centers(&self) -> impl Iterator<Item = Vec2> + '_ {
        self.seen.centers()
    }

    /// World-space centers of revealed cells whose centers fall inside `rect`.
    ///
    /// The renderer clips remembered silhouettes to these cells so a perceived
    /// corner never reveals the whole object.
    pub fn seen_cell_centers_in(&self, rect: Rect) -> impl Iterator<Item = Vec2> + '_ {
        self.seen.centers_in(rect)
    }

    /// Latest remembered entry covering an already seen `point`. Entries are
    /// checked in reverse creation order so the same overlapping object wins
    /// as in the Godot layer.
    pub fn remembered_entry_at(&self, point: Vec2) -> Option<&MemoryEntry> {
        if !self.seen.is_seen(point) {
            return None;
        }

        if let Some(items) = self.grid.point_items(point) {
            for &index in items.iter().rev() {
                let entry = &self.entries[index as usize];
                if !entry.dynamic && entry.remembered() && entry.bounds.contains_point(point) {
                    return Some(entry);
                }
            }
        }

        // Moving entries are checked separately: their bounds may no longer
        // overlap the spatial-grid cell where they were created.
        for &index in self.dynamic_indices.iter().rev() {
            let entry = &self.entries[index as usize];
            if entry.remembered() && entry.bounds.contains_point(point) {
                return Some(entry);
            }
        }

        None
    }

    pub fn set_present(&mut self, id: u64, present: bool) {
        if let Some(entry) = self.entries.iter_mut().find(|entry| entry.id == id) {
            entry.present = present;
        }
    }

    pub fn update(
        &mut self,
        origin: Vec2,
        vision: &Vision,
        dynamic: &[DynamicMemory],
    ) -> MemoryStats {
        let area = cone_aabb(
            origin,
            vision.facing,
            vision.half_angle,
            vision.memory_range,
        );
        let mut candidates = mem::take(&mut self.candidates);
        self.grid.query_into(area, &mut candidates);

        let entries = &mut self.entries;
        let seen = &mut self.seen;
        let mut revealed = 0usize;

        // Entries outside the current cone are not candidates, so clear the
        // previous tick's visibility for everyone.
        for entry in entries.iter_mut() {
            entry.visible = false;
        }

        // Dynamic entries may have moved out of the static spatial-grid cells,
        // so they are processed separately below instead of through `candidates`.
        let dynamic_ids: Vec<u64> = dynamic.iter().map(|item| item.id).collect();

        for &index in candidates.iter() {
            let entry = &mut entries[index as usize];
            if dynamic_ids.contains(&entry.id) {
                continue;
            }

            if !entry.present {
                if entry.seen && point_visible(origin, vision, entry.anchor) {
                    entry.seen = false;
                    entry.last_seen_bounds = None;
                }
                continue;
            }

            let visible = entry
                .samples
                .iter()
                .any(|&sample| point_visible(origin, vision, sample));

            entry.visible = visible;
            if visible {
                entry.seen = true;
                entry.last_seen_bounds = Some(entry.bounds);
                let budget = REVEAL_BUDGET.saturating_sub(revealed);
                revealed += seen.mark_rect_visible(entry.bounds, origin, vision, budget);
            }
        }

        // Moving objects: only the current position counts. If it is not
        // visible, the entry keeps its last seen bounds (memory, not live
        // information).
        for item in dynamic {
            let Some(entry) = entries.iter_mut().find(|entry| entry.id == item.id) else {
                continue;
            };
            entry.present = item.present;

            if !item.present {
                if entry.seen && point_visible(origin, vision, entry.anchor) {
                    entry.seen = false;
                    entry.last_seen_bounds = None;
                }
                entry.visible = false;
                continue;
            }

            let samples = corner_samples(&item.bounds);
            let visible = samples
                .iter()
                .any(|&sample| point_visible(origin, vision, sample));
            if visible {
                entry.anchor = item.anchor;
                entry.bounds = item.bounds;
                entry.samples = samples;
                entry.seen = true;
                entry.last_seen_bounds = Some(item.bounds);
                entry.visible = true;
                let budget = REVEAL_BUDGET.saturating_sub(revealed);
                revealed += seen.mark_rect_visible(item.bounds, origin, vision, budget);
            }
        }

        let visible = entries.iter().filter(|entry| entry.visible).count();
        let remembered = entries
            .iter()
            .filter(|entry| entry.seen && !entry.visible)
            .count();
        let seen_cells = seen.seen_count();
        let entry_count = entries.len();
        let candidate_count = candidates.len();

        self.candidates = candidates;
        self.stats = MemoryStats {
            entries: entry_count,
            candidates: candidate_count,
            visible,
            remembered,
            seen_cells,
            revealed_last_tick: revealed,
        };
        self.stats
    }
}

fn point_visible(origin: Vec2, vision: &Vision, point: Vec2) -> bool {
    point_visible_excluding(origin, vision, point, None)
}

/// Visibility check that can ignore the object's own body.
///
/// Godot's memory reveal excludes the colliders of the object being
/// remembered, so a platform is stored as the visible chunk rather than only
/// its top surface. Rust only has the ray distances of the whole world, so we
/// approximate the exclusion: if the first wall is at (or beyond) the point
/// where the ray enters the object's own bounds, that wall is the object
/// itself.
fn point_visible_excluding(
    origin: Vec2,
    vision: &Vision,
    point: Vec2,
    own_bounds: Option<Rect>,
) -> bool {
    let delta = point - origin;
    let distance = delta.length();
    if distance > vision.memory_range {
        return false;
    }
    if distance < 0.001 {
        return true;
    }
    let relative = wrap_angle(delta.y.atan2(delta.x) - vision.facing);
    if relative.abs() > vision.half_angle {
        return false;
    }

    let wall = vision.distance_at(relative) + VISIBILITY_MARGIN;
    if distance <= wall {
        return true;
    }

    let Some(bounds) = own_bounds else {
        return false;
    };
    let dir = delta / distance;
    match ray_rect_t(origin, dir, distance, bounds) {
        Some(entry_distance) => wall >= entry_distance,
        None => false,
    }
}

fn wrap_angle(mut angle: f32) -> f32 {
    while angle > std::f32::consts::PI {
        angle -= std::f32::consts::TAU;
    }
    while angle < -std::f32::consts::PI {
        angle += std::f32::consts::TAU;
    }
    angle
}

fn cone_aabb(origin: Vec2, facing: f32, half_angle: f32, range: f32) -> Rect {
    let mut min = origin;
    let mut max = origin;
    // A wide cone can contain the cardinal directions, where the AABB reaches
    // farther than at either edge (the Godot memory layer samples them too).
    let cardinals = [
        0.0,
        std::f32::consts::FRAC_PI_2,
        std::f32::consts::PI,
        3.0 * std::f32::consts::FRAC_PI_2,
    ];
    let edges = [facing - half_angle, facing, facing + half_angle];
    let angles = edges.into_iter().chain(
        cardinals
            .into_iter()
            .filter(|cardinal| wrap_angle(*cardinal - facing).abs() <= half_angle),
    );
    for angle in angles {
        let point = origin + Vec2::new(angle.cos(), angle.sin()) * range;
        min = min.min(point);
        max = max.max(point);
    }
    Rect::new(min, max)
}

#[derive(Debug)]
struct SeenGrid {
    bounds: Rect,
    cell: f32,
    cols: usize,
    rows: usize,
    cells: Vec<u8>,
    seen: usize,
}

impl SeenGrid {
    fn new(bounds: Rect, cell: f32) -> Self {
        let size = bounds.size();
        let cols = (size.x / cell).ceil().max(1.0) as usize;
        let rows = (size.y / cell).ceil().max(1.0) as usize;
        Self {
            bounds,
            cell,
            cols,
            rows,
            cells: vec![0; cols * rows],
            seen: 0,
        }
    }

    fn seen_count(&self) -> usize {
        self.seen
    }

    fn is_seen(&self, point: Vec2) -> bool {
        if point.x < self.bounds.min.x
            || point.y < self.bounds.min.y
            || point.x > self.bounds.max.x
            || point.y > self.bounds.max.y
        {
            return false;
        }
        let col = (((point.x - self.bounds.min.x) / self.cell).floor() as usize).min(self.cols - 1);
        let row = (((point.y - self.bounds.min.y) / self.cell).floor() as usize).min(self.rows - 1);
        self.cells[row * self.cols + col] != 0
    }

    fn centers(&self) -> impl Iterator<Item = Vec2> + '_ {
        self.cells
            .iter()
            .enumerate()
            .filter(|(_, &value)| value != 0)
            .map(|(index, _)| {
                let col = index % self.cols;
                let row = index / self.cols;
                Vec2::new(
                    self.bounds.min.x + (col as f32 + 0.5) * self.cell,
                    self.bounds.min.y + (row as f32 + 0.5) * self.cell,
                )
            })
    }

    /// Revealed cell centers inside `rect`, scanned row by row so the renderer
    /// never walks the whole level-sized grid.
    fn centers_in(&self, rect: Rect) -> impl Iterator<Item = Vec2> + '_ {
        let max_col = (self.cols - 1) as f32;
        let max_row = (self.rows - 1) as f32;
        let col0 = ((rect.min.x - self.bounds.min.x) / self.cell).floor();
        let col1 = ((rect.max.x - self.bounds.min.x) / self.cell).floor();
        let row0 = ((rect.min.y - self.bounds.min.y) / self.cell).floor();
        let row1 = ((rect.max.y - self.bounds.min.y) / self.cell).floor();

        let empty = col0 > col1
            || row0 > row1
            || col1 < 0.0
            || row1 < 0.0
            || col0 > max_col
            || row0 > max_row;

        let (col_start, col_end, row_start, row_end) = if empty {
            (0, 0, 1, 0)
        } else {
            (
                col0.max(0.0).min(max_col) as usize,
                col1.max(0.0).min(max_col) as usize,
                row0.max(0.0).min(max_row) as usize,
                row1.max(0.0).min(max_row) as usize,
            )
        };

        (row_start..=row_end).flat_map(move |row| {
            (col_start..=col_end).filter_map(move |col| {
                let index = row * self.cols + col;
                (self.cells[index] != 0).then(|| {
                    Vec2::new(
                        self.bounds.min.x + (col as f32 + 0.5) * self.cell,
                        self.bounds.min.y + (row as f32 + 0.5) * self.cell,
                    )
                })
            })
        })
    }

    fn mark_rect_visible(
        &mut self,
        rect: Rect,
        origin: Vec2,
        vision: &Vision,
        budget: usize,
    ) -> usize {
        if budget == 0 {
            return 0;
        }

        let col0 = ((rect.min.x - self.bounds.min.x) / self.cell).floor();
        let col1 = ((rect.max.x - self.bounds.min.x) / self.cell).floor();
        let row0 = ((rect.min.y - self.bounds.min.y) / self.cell).floor();
        let row1 = ((rect.max.y - self.bounds.min.y) / self.cell).floor();

        let col0 = col0.max(0.0) as usize;
        let col1 = (col1.min((self.cols - 1) as f32)).max(0.0) as usize;
        let row0 = row0.max(0.0) as usize;
        let row1 = (row1.min((self.rows - 1) as f32)).max(0.0) as usize;

        if col0 > col1 || row0 > row1 {
            return 0;
        }

        let mut revealed = 0;
        for row in row0..=row1 {
            for col in col0..=col1 {
                let center = Vec2::new(
                    self.bounds.min.x + (col as f32 + 0.5) * self.cell,
                    self.bounds.min.y + (row as f32 + 0.5) * self.cell,
                );
                if !point_visible_excluding(origin, vision, center, Some(rect)) {
                    continue;
                }
                let index = row * self.cols + col;
                if self.cells[index] == 0 {
                    self.cells[index] = 1;
                    self.seen += 1;
                    revealed += 1;
                    if revealed >= budget {
                        return revealed;
                    }
                }
            }
        }
        revealed
    }
}

fn point(p: crate::level::Point) -> Vec2 {
    Vec2::new(p.x, p.y)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cone_aabb_includes_cardinals_inside_a_wide_cone() {
        // Facing 30 degrees with a 150-degree cone, the 0- and 90-degree
        // cardinals are inside the cone and reach farther than either edge.
        let half_angle = 75.0_f32.to_radians();
        let area = cone_aabb(Vec2::ZERO, 30.0_f32.to_radians(), half_angle, 100.0);
        assert!((area.max.x - 100.0).abs() < 0.01, "max x = {}", area.max.x);
        assert!((area.max.y - 100.0).abs() < 0.01, "max y = {}", area.max.y);
    }
}
