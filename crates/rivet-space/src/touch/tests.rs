use super::*;
use crate::Skin;

const NO_SKINS: &[Skin] = &[];

/// What the faces between these points come to, at a place in units.
fn touched(source: &str, turn: [u16; 3], at: [i32; 3]) -> Touch {
    let mesh = crate::Mesh::parse(source).expect("it is right");
    let mesh = mesh.build(NO_SKINS).expect("it is right");
    let mut touch = Touch::default();
    let at = at.map(|part| part * PARTS);
    let solid = Solid {
        mesh: &mesh,
        turn,
        at,
    };
    touch.add(&solid).expect("it is near");
    touch.sort();
    touch
}

const SQUARE: &str = "point a -1 0 1\npoint b 1 0 1\npoint c 1 0 -1\npoint d -1 0 -1\n";

fn units(values: [i32; 2]) -> [f64; 2] {
    values.map(|value| f64::from(value) / ONE)
}

#[test]
fn a_floor_is_seen_from_above_and_nothing_from_below() {
    let touch = touched(
        &format!("{SQUARE}face a b c d\nface d c b a"),
        [0; 3],
        [3, 2, 0],
    );
    assert!(touch.walls.is_empty());
    let [floor] = touch.floors.as_slice() else {
        panic!("{touch:?}");
    };
    assert_eq!(
        floor.corners,
        [[128, 64], [256, 64], [256, -64], [128, -64]]
    );
    assert_eq!((floor.rise, floor.high), ([0; 2], 2 << 16));
}

#[test]
fn a_slope_rises_and_a_steeper_one_is_a_wall_where_it_begins() {
    let slope = |high: i32| {
        let points =
            format!("point a -1 {high} 1\npoint b 1 {high} 1\npoint c 1 0 -1\npoint d -1 0 -1\n");
        touched(&format!("{points}face a b c d"), [0; 3], [0, 0, 5])
    };
    let floor = &slope(2).floors[0];
    // It is 0 where z is 4 and 2 where it is 6.
    assert_eq!((floor.rise, floor.high), ([0, 1 << 16], -4 << 16));
    let touch = slope(3);
    assert!(touch.floors.is_empty());
    let wall = &touch.walls[0];
    assert_eq!(units(wall.from), [1.0, 4.0]);
    assert_eq!((units(wall.along), wall.long), ([-1.0, 0.0], 2 << 16));
    assert_eq!(units(wall.tall), [0.0, 3.0]);
}

#[test]
fn a_mesh_is_turned_before_it_is_moved() {
    let wall = "point a -1 2 0\npoint b 1 2 0\npoint c 1 0 0\npoint d -1 0 0\nface a b c d";
    // It looks to where z is less, and after a quarter turn to the right to where x is.
    let wall = &touched(wall, [0x4000, 0, 0], [10, 0, 0]).walls[0];
    assert_eq!(units(wall.from), [10.0, -1.0]);
    assert_eq!(units(wall.along), [0.0, 1.0]);
}

#[test]
fn a_face_that_is_bent_or_hollow_is_two() {
    for d in ["-1 1 -1", "0.5 0 0.5"] {
        let source = SQUARE.replace("-1 0 -1", d) + "face a b c d";
        assert_eq!(touched(&source, [0; 3], [0; 3]).floors.len(), 2, "{d}");
    }
}

#[test]
fn squares_know_what_is_near_them() {
    let far = "point e 99 0 1\npoint f 99 0 -1\npoint g 99 3 0\nface g f e\nface a b c d";
    let touch = touched(&format!("{SQUARE}{far}"), [0; 3], [0; 3]);
    let grid = &touch.grid;
    assert_eq!((grid.corner, grid.shift, grid.size), ([-4, -4], 2, [27, 2]));
    let with = |kind: fn(&Cell) -> &Vec<u16>| {
        let cells = grid.cells.iter().enumerate();
        let found = cells.filter(|(_, cell)| *kind(cell) == [0]);
        found.map(|(index, _)| index).collect::<Vec<_>>()
    };
    assert_eq!(with(|cell| &cell.floors), [0, 1, 27, 28]);
    // The wall holds off what is up to 2 units from it.
    assert_eq!(with(|cell| &cell.walls), [25, 26, 52, 53]);
    let wide = SQUARE.replace('1', "120") + "face a b c d";
    let grid = touched(&wide, [0; 3], [0; 3]).grid;
    assert_eq!(
        (grid.corner, grid.shift, grid.size),
        ([-120, -120], 3, [31, 31])
    );
}

#[test]
fn nothing_is_touched_where_nobody_counts() {
    let mesh = crate::Mesh::parse(&format!("{SQUARE}face a b c d")).expect("it is right");
    let mesh = mesh.build(NO_SKINS).expect("it is right");
    let mut touch = Touch::default();
    let mut solid = Solid {
        mesh: &mesh,
        turn: [0; 3],
        at: [500 * PARTS, 0, 0],
    };
    assert_eq!(touch.add(&solid), Ok(()));
    solid.at[0] = 512 * PARTS;
    assert!(
        touch
            .add(&solid)
            .expect_err("too far")
            .contains("511 units")
    );
    let mut empty = Touch::default();
    empty.sort();
    assert_eq!(empty, Touch::default());
}
