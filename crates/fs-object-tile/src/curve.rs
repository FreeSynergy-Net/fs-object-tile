//! The tiles of some rectangles along the Hilbert curve of one level.
//!
//! Pattern: Iterator – a block of 4^k steps of the curve covers a square of side 2^k, so squares outside every
//! rectangle are skipped as a whole and nothing is collected or sorted.

use fast_hilbert::h2xy;

use crate::{Tile, Zoom};

/// Columns and rows, both ends included.
#[derive(Clone, Copy)]
pub(crate) struct Rect {
    pub(crate) x: (u32, u32),
    pub(crate) y: (u32, u32),
}

impl Rect {
    pub(crate) fn tiles(&self) -> u64 {
        (u64::from(self.x.1 - self.x.0) + 1) * (u64::from(self.y.1 - self.y.0) + 1)
    }

    /// Whether the square of side `side` with its north-west tile at `x`, `y` touches the rectangle.
    fn touches(&self, x: u32, y: u32, side: u32) -> bool {
        let last = side - 1;
        x <= self.x.1 && x + last >= self.x.0 && y <= self.y.1 && y + last >= self.y.0
    }
}

pub(crate) struct Curve {
    zoom: Zoom,
    rects: Vec<Rect>,
    /// Blocks still to visit: first step and `k`; the next one is last.
    blocks: Vec<(u64, u8)>,
}

impl Curve {
    pub(crate) fn new(zoom: Zoom, rects: Vec<Rect>) -> Self {
        Self {
            zoom,
            rects,
            blocks: vec![(0, zoom.level())],
        }
    }
}

impl Iterator for Curve {
    type Item = Tile;

    fn next(&mut self) -> Option<Tile> {
        while let Some((step, k)) = self.blocks.pop() {
            // Level 0 has no curve: its one tile.
            let (x, y) = match self.zoom.level() {
                0 => (0, 0),
                order => h2xy::<u32>(step, order),
            };
            let side = 1_u32 << k;
            let (west, north) = (x & !(side - 1), y & !(side - 1));
            if !self.rects.iter().any(|r| r.touches(west, north, side)) {
                continue;
            }
            if k == 0 {
                return Tile::new(self.zoom, x, y).ok();
            }
            let quarter = 1_u64 << (2 * (k - 1));
            for child in (0..4).rev() {
                self.blocks.push((step + child * quarter, k - 1));
            }
        }
        None
    }
}
