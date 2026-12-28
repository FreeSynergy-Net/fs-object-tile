//! Pattern: Value kind of the object contract – the tile address as a kind of object (`TileKind`), with its value types [`Zoom`],
//! [`ZoomRange`] and [`Tile`], the pure tile math ([`Coverage`]) and the refusal [`TileProblem`].
//!
//! A tile is one square of the Web-Mercator pyramid (XYZ scheme, y down, as in OSM and `PMTiles`), written `z/x/y`. The crate holds the
//! pure math both the backend and the map component need (point to tile, tile to box, the tiles that cover a box in Hilbert order);
//! it has no I/O. Where tiles come from (sources, their terms, fetching, the cache) is the map module's. The zoom ceiling here is the
//! one of the standard (31, `PMTiles` v3); a lower limit in force is the module's rule, never a constant of this crate.
//!
//! The crate depends on `fs-object` and `fs-object-place` only.

mod coverage;
mod curve;
mod kind;
mod problem;
mod projection;
mod tile;
mod zoom;

pub use coverage::Coverage;
pub use kind::TileKind;
pub use problem::TileProblem;
pub use tile::Tile;
pub use zoom::{MAX_ZOOM, Zoom, ZoomRange};
