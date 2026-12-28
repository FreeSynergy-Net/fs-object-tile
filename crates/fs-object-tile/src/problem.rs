//! `TileProblem`: why typed text is not a tile, a zoom or a range.
//!
//! Pattern: Value object – a plain code, no sentence (texts are text objects).

/// Why typed text is not a tile address.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum TileProblem {
    /// Nothing typed.
    Empty,
    /// Not `z/x/y` of three whole numbers.
    BadTile,
    /// A zoom above the ceiling of the standard, or a range upside down.
    InvalidZoom,
    /// A column or row outside the pyramid of its zoom.
    OutsidePyramid,
}

impl TileProblem {
    /// The code word (the name of the variant).
    #[must_use]
    pub fn word(self) -> &'static str {
        match self {
            Self::Empty => "Empty",
            Self::BadTile => "BadTile",
            Self::InvalidZoom => "InvalidZoom",
            Self::OutsidePyramid => "OutsidePyramid",
        }
    }
}

impl std::fmt::Display for TileProblem {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.word())
    }
}

impl std::error::Error for TileProblem {}
