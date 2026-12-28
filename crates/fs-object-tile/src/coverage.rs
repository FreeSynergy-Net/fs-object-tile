//! The tiles of an area.
//!
//! Pattern: Iterator – in tile order along the Hilbert curve, the order a clustered `PMTiles` archive is written in.

use fs_object_place::Bounds;

use crate::curve::{Curve, Rect};
use crate::projection::cell;
use crate::{Tile, Zoom, ZoomRange};

/// The tiles of a box over a zoom range.
#[derive(Clone, Copy, PartialEq)]
pub struct Coverage {
    bounds: Bounds,
    zooms: ZoomRange,
}

impl std::fmt::Debug for Coverage {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Coverage(<masked>)")
    }
}

impl Coverage {
    /// The tiles of `bounds` over `zooms`; a box over the antimeridian is two parts inside.
    #[must_use]
    pub fn new(bounds: &Bounds, zooms: ZoomRange) -> Self {
        Self {
            bounds: *bounds,
            zooms,
        }
    }

    /// The box.
    #[must_use]
    pub fn bounds(&self) -> Bounds {
        self.bounds
    }

    /// The zoom levels.
    #[must_use]
    pub fn zooms(&self) -> ZoomRange {
        self.zooms
    }

    /// How many tiles in all.
    #[must_use]
    pub fn count(&self) -> u64 {
        self.per_zoom().iter().map(|(_, n)| *n).sum()
    }

    /// How many tiles per level.
    #[must_use]
    pub fn per_zoom(&self) -> Vec<(Zoom, u64)> {
        self.zooms
            .levels()
            .map(|zoom| {
                (
                    zoom,
                    rects(&self.bounds, zoom).iter().map(Rect::tiles).sum(),
                )
            })
            .collect()
    }

    /// The tiles, level by level, each level along the Hilbert curve. The walk has no bound of its own: a caller checks
    /// [`Coverage::count`] against its data limit BEFORE it iterates.
    pub fn tiles(&self) -> impl Iterator<Item = Tile> + use<> {
        let bounds = self.bounds;
        self.zooms
            .levels()
            .flat_map(move |zoom| Curve::new(zoom, rects(&bounds, zoom)))
    }

    /// Whether `tile` is one of the tiles.
    #[must_use]
    pub fn contains(&self, tile: Tile) -> bool {
        (self.zooms.min()..=self.zooms.max()).contains(&tile.zoom())
            && rects(&self.bounds, tile.zoom())
                .iter()
                .any(|r| (r.x.0..=r.x.1).contains(&tile.x()) && (r.y.0..=r.y.1).contains(&tile.y()))
    }

    /// Whether the box touches `other`.
    #[must_use]
    pub fn overlaps(&self, other: &Bounds) -> bool {
        self.bounds.parts().iter().any(|a| {
            other.parts().iter().any(|b| {
                a.west() <= b.east()
                    && a.east() >= b.west()
                    && a.south() <= b.north()
                    && a.north() >= b.south()
            })
        })
    }
}

/// The columns and rows of `bounds` at `zoom`, as rectangles that share no tile.
fn rects(bounds: &Bounds, zoom: Zoom) -> Vec<Rect> {
    let mut rects: Vec<Rect> = bounds
        .parts()
        .iter()
        .map(|part| {
            let (west, north) = cell(part.west().degrees(), part.north().degrees(), zoom);
            let (east, south) = cell(part.east().degrees(), part.south().degrees(), zoom);
            Rect {
                x: (west, east),
                y: (north, south),
            }
        })
        .collect();
    // The two parts of a box over the antimeridian may meet at a low zoom.
    if let [first, second] = rects[..]
        && second.x.1 >= first.x.0
    {
        rects = vec![Rect {
            x: (0, first.x.1.max(second.x.1)),
            y: first.y,
        }];
    }
    rects
}
