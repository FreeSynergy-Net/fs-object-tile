# Open work – fs-object-tile

- [ ] 28.12. First push: the repo is created by the user; then `fs-ci repo-init` (the workflow files are copies of the sister kind crate; check the tool pin). The lock is a copy plus `fast_hilbert`; regenerate against the index when `fs-object` 0.9.0 and `fs-object-place` 0.1.0 are indexed (no `[patch]` is committed).
- [ ] 28.12. The rows carried from `fs-lib-tiles` (`fs-tiles` tests of coverage, curve and id) are not all copied yet: compare the old rows with `tests/tile.rs` and carry what is missing; then `fs-lib-tiles` loses this part (no copy stays).
- [ ] 28.12. The zoom ceiling here is 31 (PMTiles v3); the lower limit in force (`TileLimits.max_zoom`) is the map module's rule.
- [ ] 28.12. Consumers move in the same wave, no wrapper: `fs-module-map` (`fs-map-module`, `fs-map-service`), the map component (`fs-components-map`), `fs-lib-tiles` crates that stay with their owner cards.
- [ ] 28.12. The wasm32 check (the map component runs in a browser or app); the line for this crate in the wasm crate list of the release tool; `fast_hilbert` must build for wasm32.
- [ ] 28.12. The doors row: a kind crate depends only on `fs-object` and other object crates.
- [ ] 28.12. Card (advisor K1): `Tile::containing(place, zoom)` turns a sensitive place into an open value; at zoom 18 and above a tile is one building. A tile derived from a person's place keeps the place's marking and sight when stored or sent, or is cut to a low zoom set by the sheet. The rule is a row in the map module and the host (not in this kind); the doc line on `containing` names the risk (done). Card (A4 a): a tile fetched from a source tells that source where the person looks; prefetch an area at a coarse zoom (the map module).
- [ ] 28.12. Card (advisor K2): a caller checks `Coverage::count()` against a data limit BEFORE iterating `tiles()`; the walk itself has no bound. Doc line on `tiles()`.
