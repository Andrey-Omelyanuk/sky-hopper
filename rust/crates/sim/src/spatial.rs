//! Uniform spatial hash shared by static collision, FOV rays and fog memory.

use std::collections::HashMap;

use glam::Vec2;

use crate::geometry::Rect;

pub const DEFAULT_CELL_SIZE: f32 = 256.0;

#[derive(Debug)]
pub struct SpatialGrid {
    cell: f32,
    cells: HashMap<(i32, i32), Vec<u32>>,
}

impl SpatialGrid {
    pub fn build(rects: &[Rect], cell: f32) -> Self {
        let mut cells: HashMap<(i32, i32), Vec<u32>> = HashMap::new();

        for (index, rect) in rects.iter().enumerate() {
            let (x0, y0) = cell_coord(rect.min, cell);
            let (x1, y1) = cell_coord(rect.max, cell);
            for x in x0..=x1 {
                for y in y0..=y1 {
                    cells.entry((x, y)).or_default().push(index as u32);
                }
            }
        }

        Self { cell, cells }
    }

    pub fn cell_size(&self) -> f32 {
        self.cell
    }

    pub fn query_into(&self, area: Rect, out: &mut Vec<u32>) {
        out.clear();
        let (x0, y0) = cell_coord(area.min, self.cell);
        let (x1, y1) = cell_coord(area.max, self.cell);

        for x in x0..=x1 {
            for y in y0..=y1 {
                if let Some(bucket) = self.cells.get(&(x, y)) {
                    out.extend_from_slice(bucket);
                }
            }
        }

        out.sort_unstable();
        out.dedup();
    }

    pub(crate) fn cell_items(&self, x: i32, y: i32) -> Option<&[u32]> {
        self.cells.get(&(x, y)).map(Vec::as_slice)
    }

    /// Entries whose bounding cells cover `p`, in creation order.
    pub fn point_items(&self, p: Vec2) -> Option<&[u32]> {
        let (x, y) = cell_coord(p, self.cell);
        self.cell_items(x, y)
    }
}

pub fn cell_coord(p: Vec2, cell: f32) -> (i32, i32) {
    ((p.x / cell).floor() as i32, (p.y / cell).floor() as i32)
}
