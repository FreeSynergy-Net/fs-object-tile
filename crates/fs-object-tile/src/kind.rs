//! `TileKind`: the kind of object "tile".
//!
//! Pattern: Template method with a sealed call – the kind brings its check, only the contract (`Object::make`) calls it.

use fs_object::{AiCeiling, CheckToken, Declared, Kind, Marking, Sight};

use crate::{Tile, TileProblem};

/// The kind of object "tile". Make one with `Object::<TileKind>::make(id, "5/17/11")`.
#[derive(Clone, Copy, Debug)]
pub struct TileKind;

impl Declared for TileKind {
    const NAME: &'static str = "tile";
    const VERSION: u32 = 1;
    const MARKING: Marking = Marking::Open;
    const SIGHT: Sight = Sight::Everyone;
    const AI_CEILING: AiCeiling = AiCeiling::ReadWrite;
}

impl Kind for TileKind {
    type Value = Tile;
    type Problem = TileProblem;

    fn check(_token: &CheckToken, raw: &str) -> Result<Tile, TileProblem> {
        Tile::parse(raw)
    }

    fn text(value: &Tile) -> String {
        value.text()
    }
}
