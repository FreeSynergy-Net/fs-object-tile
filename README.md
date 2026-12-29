# fs-object-tile

The map tile address (zoom, column, row in the Web-Mercator pyramid, written `z/x/y`) as a value kind of the object contract (`fs-core-objects`), with the pure tile math: a point to its tile, a tile to its box, and the tiles that cover a box over a zoom range in Hilbert order (`Coverage`). The crate brings the kind `TileKind`, the values `Tile`, `Zoom`, `ZoomRange`, `Coverage` and the refusal `TileProblem`. An object is made only through the contract: `Object::<TileKind>::make(id, "5/17/11")`.

The kind declares: marking `Sensitive` (a tile is a position: made from a person's place it is as sensitive as the place), sight owner, AI ceiling read as declared (the contract still forces none for a masked kind until the per-record, expiring consent and the host check exist). A change of any of them is a change of the kind (the golden row in `tests/tile.rs`).

Not here: where tiles come from (sources, their terms, fetching, the cache) is the map module's. The crate depends on `fs-core-objects` and `fs-object-place` only; the map component and the map module both use it.

AI participation: written with Claude Sonnet 5.5.
