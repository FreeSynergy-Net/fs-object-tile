//! Zoom levels.
//!
//! Pattern: Value object – checked once against the ceiling of the standard.

use crate::TileProblem;

/// The highest zoom of the standard (`PMTiles` v3). A lower limit in force is checked by the caller.
pub const MAX_ZOOM: u8 = 31;

/// A zoom level, 0 to [`MAX_ZOOM`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Zoom(u8);

impl Zoom {
    /// The level `level`.
    ///
    /// # Errors
    /// `InvalidZoom`: above [`MAX_ZOOM`].
    pub fn new(level: u8) -> Result<Self, TileProblem> {
        if level > MAX_ZOOM {
            return Err(TileProblem::InvalidZoom);
        }
        Ok(Self(level))
    }

    /// The number.
    #[must_use]
    pub fn level(self) -> u8 {
        self.0
    }

    /// The tiles on one side of the pyramid at this level.
    #[must_use]
    pub fn side(self) -> u64 {
        1_u64 << self.0
    }
}

/// The zoom levels from a lowest to a highest one, both included.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ZoomRange {
    min: Zoom,
    max: Zoom,
}

impl ZoomRange {
    /// From `min` to `max`.
    ///
    /// # Errors
    /// `InvalidZoom`: `min` above `max`.
    pub fn new(min: Zoom, max: Zoom) -> Result<Self, TileProblem> {
        if min > max {
            return Err(TileProblem::InvalidZoom);
        }
        Ok(Self { min, max })
    }

    /// The lowest level.
    #[must_use]
    pub fn min(&self) -> Zoom {
        self.min
    }

    /// The highest level.
    #[must_use]
    pub fn max(&self) -> Zoom {
        self.max
    }

    /// The levels, lowest first.
    pub fn levels(&self) -> impl Iterator<Item = Zoom> + use<> {
        (self.min.0..=self.max.0).map(Zoom)
    }
}
