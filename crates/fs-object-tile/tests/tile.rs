//! The tile address, the projection and the coverage.

use fs_object::{AiCeiling, Declaration, Declared, Marking, Object, Sight, declaration_of};
use fs_object_place::{Bounds, Latitude, Longitude, Place};
use fs_object_tile::{Coverage, Tile, TileKind, TileProblem, Zoom, ZoomRange};

fn id() -> fs_object::ObjectId {
    fs_object::ObjectId::from_bytes([1, 2, 3, 4, 5, 6, 0x70, 8, 0x80, 1, 2, 3, 4, 5, 6, 7])
        .expect("a version 7 id")
}

fn z(level: u8) -> Zoom {
    Zoom::new(level).unwrap()
}

fn area(w: f64, s: f64, e: f64, n: f64) -> Bounds {
    Bounds::new(
        Longitude::new(w).unwrap(),
        Latitude::new(s).unwrap(),
        Longitude::new(e).unwrap(),
        Latitude::new(n).unwrap(),
    )
    .unwrap()
}

#[test]
fn the_golden_declaration_row_of_the_tile_kind() {
    assert_eq!(
        declaration_of::<TileKind>(),
        Declaration::new(Marking::Sensitive, Sight::Owner, AiCeiling::None)
    );
    // the const asks for read; the contract (fs-object 0.9.0) still forces none for a masked kind until the consent and the host check exist
    assert_eq!(TileKind::AI_CEILING, AiCeiling::Read);
    assert_eq!(TileKind::VERSION, 1);
    assert_eq!(TileKind::NAME, "tile");
    assert!(Object::<TileKind>::make(id(), "5/17/11").is_ok());
    assert!(Object::<TileKind>::make(id(), "5/32/0").is_err());
}

#[test]
fn parse_and_text_agree_and_refuse_the_rest() {
    assert_eq!(Tile::parse(" 5/17/11 ").unwrap().text(), "5/17/11");
    assert_eq!(Tile::parse("").unwrap_err(), TileProblem::Empty);
    for bad in ["5/17", "5/17/11/1", "a/b/c", "5/-1/0", "5/ 1/0", "5/+1/0"] {
        assert_eq!(Tile::parse(bad).unwrap_err(), TileProblem::BadTile, "{bad}");
    }
    assert_eq!(Tile::parse("32/0/0").unwrap_err(), TileProblem::InvalidZoom);
    assert_eq!(
        Tile::parse("300/0/0").unwrap_err(),
        TileProblem::InvalidZoom
    );
    assert_eq!(
        Tile::parse("1/2/0").unwrap_err(),
        TileProblem::OutsidePyramid
    );
    assert!(Tile::parse("31/2147483647/0").is_ok());
}

#[test]
fn a_point_lies_in_its_tile_box() {
    let p = Place::parse("geo:48.2010,16.3695").unwrap();
    let tile = Tile::containing(&p, z(10));
    assert_eq!(tile.text(), "10/558/355");
    let b = tile.bounds();
    assert!(b.west().degrees() <= 16.3695 && 16.3695 <= b.east().degrees());
    assert!(b.south().degrees() <= 48.2010 && 48.2010 <= b.north().degrees());
}

#[test]
fn the_world_is_one_tile_at_zoom_zero_and_the_poles_clamp() {
    let world = Coverage::new(
        &area(-180.0, -90.0, 180.0, 90.0),
        ZoomRange::new(z(0), z(0)).unwrap(),
    );
    assert_eq!(world.count(), 1);
    let north = Tile::containing(&Place::parse("geo:90,0").unwrap(), z(3));
    assert_eq!(north.y(), 0);
}

#[test]
fn coverage_counts_agree_with_the_walk_and_the_order_is_by_level() {
    let c = Coverage::new(
        &area(5.0, 47.0, 15.0, 55.0),
        ZoomRange::new(z(2), z(6)).unwrap(),
    );
    let walked: Vec<Tile> = c.tiles().collect();
    assert_eq!(walked.len() as u64, c.count());
    assert!(walked.iter().all(|t| c.contains(*t)));
    assert!(walked.windows(2).all(|w| w[0].zoom() <= w[1].zoom()));
}

#[test]
fn a_box_over_the_antimeridian_has_tiles_on_both_sides() {
    let c = Coverage::new(
        &area(170.0, -10.0, -170.0, 10.0),
        ZoomRange::new(z(4), z(4)).unwrap(),
    );
    let xs: Vec<u32> = c.tiles().map(|t| t.x()).collect();
    assert!(xs.iter().any(|x| *x == 0) && xs.iter().any(|x| *x == 15));
    assert_eq!(xs.len() as u64, c.count());
}

#[test]
fn debug_of_a_coverage_prints_no_edge() {
    let c = Coverage::new(
        &area(5.5, 47.5, 15.5, 55.5),
        ZoomRange::new(z(1), z(2)).unwrap(),
    );
    assert!(!format!("{c:?}").contains("47.5"));
}

#[test]
fn a_zoom_range_upside_down_is_refused() {
    assert_eq!(
        ZoomRange::new(z(5), z(3)).unwrap_err(),
        TileProblem::InvalidZoom
    );
    assert_eq!(Zoom::new(32).unwrap_err(), TileProblem::InvalidZoom);
}

#[test]
fn debug_of_a_tile_prints_no_address() {
    let t = Tile::parse("10/558/355").unwrap();
    assert!(!format!("{t:?}").contains("558"));
}
