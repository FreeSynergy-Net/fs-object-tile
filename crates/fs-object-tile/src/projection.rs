//! The Web-Mercator projection of a position onto the tile grid.
//!
//! Pattern: Strategy-free pure function – no state, no I/O.

use std::f64::consts::PI;

use crate::Zoom;

/// The latitude where the Web-Mercator square ends (a fact of the projection).
const MAX_LATITUDE: f64 = 85.051_128_779_806_59;

/// Column and row of the tile containing a position, both inside the pyramid; the latitude is clamped to the projection's range.
#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)] // floored and clamped to 0..2^31
pub(crate) fn cell(longitude: f64, latitude: f64, zoom: Zoom) -> (u32, u32) {
    let side = f64::from(zoom.level()).exp2();
    let latitude = latitude.clamp(-MAX_LATITUDE, MAX_LATITUDE).to_radians();
    let x = ((longitude + 180.0) / 360.0 * side).floor();
    let y = ((1.0 - (latitude.tan() + 1.0 / latitude.cos()).ln() / PI) / 2.0 * side).floor();
    let last = side - 1.0;
    (x.clamp(0.0, last) as u32, y.clamp(0.0, last) as u32)
}

/// The longitude of the west edge of column `x` at `zoom`.
pub(crate) fn west_edge(x: u32, zoom: Zoom) -> f64 {
    f64::from(x) / f64::from(zoom.level()).exp2() * 360.0 - 180.0
}

/// The latitude of the north edge of row `y` at `zoom`.
pub(crate) fn north_edge(y: u32, zoom: Zoom) -> f64 {
    let n = PI - 2.0 * PI * f64::from(y) / f64::from(zoom.level()).exp2();
    n.sinh().atan().to_degrees()
}
