//! `Tile`: one tile z/x/y.
//!
//! Pattern: Value object – a `z/x/y` that cannot be out of range once made.

use fs_object_place::{Bounds, Latitude, Longitude, Place};

use crate::projection::{cell, north_edge, west_edge};
use crate::{TileProblem, Zoom};

/// One tile: column `x` (west to east) and row `y` (north to south), both below 2^zoom.
#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Tile {
    zoom: Zoom,
    x: u32,
    y: u32,
}

/// A tile is a position (about 150 m wide at zoom 18, under a centimetre at zoom 31): no tile reaches a log through `Debug`.
impl std::fmt::Debug for Tile {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Tile(<masked>)")
    }
}

impl Tile {
    /// The tile in column `x` and row `y`.
    ///
    /// # Errors
    /// `OutsidePyramid`: a column or row outside the pyramid of the zoom.
    pub fn new(zoom: Zoom, x: u32, y: u32) -> Result<Self, TileProblem> {
        if u64::from(x) >= zoom.side() || u64::from(y) >= zoom.side() {
            return Err(TileProblem::OutsidePyramid);
        }
        Ok(Self { zoom, x, y })
    }

    /// From `z/x/y` as typed (spaces around it do not matter).
    ///
    /// # Errors
    /// `Empty`, `BadTile` (not three whole numbers), `InvalidZoom`, `OutsidePyramid`.
    pub fn parse(typed: &str) -> Result<Self, TileProblem> {
        if typed.len() > 64 {
            return Err(TileProblem::BadTile);
        }
        let t = typed.trim();
        if t.is_empty() {
            return Err(TileProblem::Empty);
        }
        let mut parts = t.split('/');
        let (Some(z), Some(x), Some(y), None) =
            (parts.next(), parts.next(), parts.next(), parts.next())
        else {
            return Err(TileProblem::BadTile);
        };
        let number = |s: &str| {
            if s.is_empty() || !s.bytes().all(|b| b.is_ascii_digit()) {
                return None;
            }
            s.parse::<u32>().ok()
        };
        let (Some(z), Some(x), Some(y)) = (number(z), number(x), number(y)) else {
            return Err(TileProblem::BadTile);
        };
        let zoom = Zoom::new(u8::try_from(z).map_err(|_| TileProblem::InvalidZoom)?)?;
        Self::new(zoom, x, y)
    }

    /// The tile containing `place`; the latitude is clamped to the Web-Mercator range. A tile made from a person's place is a
    /// position too (at zoom 18 and above one building): it is as sensitive as the place, and the kind says so.
    #[must_use]
    pub fn containing(place: &Place, zoom: Zoom) -> Self {
        let (x, y) = cell(place.lon(), place.lat(), zoom);
        Self { zoom, x, y }
    }

    /// The zoom level.
    #[must_use]
    pub fn zoom(&self) -> Zoom {
        self.zoom
    }

    /// The column.
    #[must_use]
    pub fn x(&self) -> u32 {
        self.x
    }

    /// The row.
    #[must_use]
    pub fn y(&self) -> u32 {
        self.y
    }

    /// The text `z/x/y`.
    #[must_use]
    pub fn text(&self) -> String {
        format!("{}/{}/{}", self.zoom.level(), self.x, self.y)
    }

    /// The box this tile covers (the northern edge at the Web-Mercator limit for the first row).
    ///
    /// # Panics
    /// Never: every edge is inside the WGS 84 ranges by construction.
    #[must_use]
    pub fn bounds(&self) -> Bounds {
        let west = west_edge(self.x, self.zoom);
        let east = west_edge(self.x + 1, self.zoom);
        let north = north_edge(self.y, self.zoom);
        let south = north_edge(self.y + 1, self.zoom);
        Bounds::new(
            Longitude::new(west).expect("a tile edge is a longitude"),
            Latitude::new(south).expect("a tile edge is a latitude"),
            Longitude::new(east).expect("a tile edge is a longitude"),
            Latitude::new(north).expect("a tile edge is a latitude"),
        )
        .expect("south is not north of north")
    }
}
