use rivet_assets::ThingSpec;
use rivet_space::Level;
use rivet_space::level::{Piece, Presence, What};

use super::*;
use crate::catalog::Catalog;

/// A square of two units for each side of a cube, that stands on its place.
const CUBE: &str = "point a -1 2 -1\npoint b 1 2 -1\npoint c 1 0 -1\npoint d -1 0 -1\n\
    point e -1 2 1\npoint f 1 2 1\npoint g 1 0 1\npoint h -1 0 1\n\
    face a b c d #ff0000\nface e f b a #00ff00\nface b f g c #0000ff\n\
    face f e h g #ffffff\nface e a d h #ffff00\n";
/// The ground, at y = 0, and a step at y = 1 in the right half.
const GROUND: &str = "point a -20 0 20\npoint b 5 0 20\npoint c 5 0 -20\npoint d -20 0 -20\n\
    point e 5 1 20\npoint f 20 1 20\npoint g 20 1 -20\npoint h 5 1 -20\n\
    face a b c d #808080\nface e f g h #808080\n";
/// Four faces that look to the camera, one like the other.
const WALLS: &str = "point a -1 2 0\npoint b 1 2 0\npoint c 1 0 0\npoint d -1 0 0\n\
    face a b c d #ff0000\nface a b c d #ff0000\nface a b c d #ff0000\nface a b c d #ff0000\n";
const CODE: &str = r#"let GEM = mesh("cube.mesh");
    let TWINS = figure("twins.figure");
    @place(TWINS, 16384) fn twins(at: vec) {}
    @place(always, GEM) fn gem(at: vec, high: fix = 1.0) {}
    @place fn walker(at: vec) {}"#;
const TEXT: &str = "mesh ground ground.mesh\nmesh cube cube.mesh\nput ground 0 0 0\n\
    put cube 0 0 0\nput cube 0 0 6\nthing walker 3 0 0\n";

fn files(path: &str) -> Result<Vec<u8>, String> {
    match path {
        "cube.mesh" => Ok(CUBE.into()),
        "twins.figure" => Ok("part a cube.mesh -2 0 0\npart b cube.mesh 2 0 0\n\
            move stand\npose 1\n"
            .into()),
        "ground.mesh" => Ok(GROUND.into()),
        "walls.mesh" => Ok(WALLS.into()),
        "cubes.level" => Ok("mesh cube cube.mesh\nput cube 0 0 0\n".into()),
        "hidden.level" => Ok("mesh cube cube.mesh\nput cube 0 0 0 hidden\n".into()),
        "odd.level" => Ok("put nothing".into()),
        _ => Err("it is not there".into()),
    }
}

fn looks(level: &Level) -> Looks {
    let paths = ["more.mesh".to_owned()];
    Looks::read(&files, Catalog::read(&[CODE.into()]), level, &paths)
}

fn editor(text: &str) -> (Editor, Looks) {
    let level = Level::parse(text).expect("it is right");
    let looks = looks(&level);
    (Editor::new(level), looks)
}

/// A camera before the cubes that sees both.
fn eye() -> Eye {
    let mut eye = Eye::new();
    eye.at = [0.0, 1.0, -8.0];
    eye.look(0, -0x1000);
    eye
}

fn at(editor: &Editor, index: usize) -> [i32; 3] {
    editor.document.level().placed[index].what.at
}

#[test]
fn a_pixel_and_its_ray_belong_together() {
    let mut eye = Eye::new();
    eye.look(5000, 3000);
    let view = View::new(eye, 500, 300);
    for pixel in [[250.0, 150.0], [0.0, 0.0], [499.0, 20.0]] {
        let spot = view.ray(pixel).at(7.0);
        let back = view.pixel(spot).expect("it is before the camera");
        assert!(
            (0..2).all(|n| (pixel[n] - back[n]).abs() < 1e-6),
            "{back:?}"
        );
    }
    assert_eq!(view.pixel(view.ray([250.0, 150.0]).at(-1.0)), None);
    // A line through the camera is cut where that is.
    let line = view.line([
        view.ray([250.0, 150.0]).at(-5.0),
        view.ray([300.0, 150.0]).at(5.0),
    ]);
    assert!(line.is_some_and(|[_, end]| (end[0] - 300.0).abs() < 1e-6));
}

#[test]
fn a_view_shows_what_the_game_does() {
    let view = View::new(eye(), 320, 240);
    assert_eq!(view.frame(), ([0.0; 2], [320.0, 240.0]));
    // 1 unit to the right of the middle, 4 units away: 256 / 4 pixels.
    let [x, y] = view.pixel([1.0, 1.0, -4.0]).expect("it is seen");
    assert!((x - 224.0).abs() < 1e-6 && (y - 120.0).abs() < 1e-6);
    let wide = View::new(eye(), 1000, 480);
    assert_eq!(wide.frame(), ([180.0, 0.0], [640.0, 480.0]));
    assert_eq!(wide.scale([0.0, 1.0, 0.0]), 512.0 / 8.0);
}

#[test]
fn what_is_drawn_is_where_the_ray_meets_it() {
    let (editor, looks) = editor(TEXT);
    let level = editor.document.level();
    let shot = Shot {
        level,
        looks: &looks,
    };
    let view = View::new(eye(), 320, 240);
    let bodies = looks.bodies(level, &view.eye);
    let picture = shot.draw(&view, &bodies[1..2], true);
    let mut both = 0;
    for y in 0..240 {
        for x in 0..320 {
            let ray = view.ray([f64::from(x) + 0.5, f64::from(y) + 0.5]);
            let met = bodies[1].meets(&ray).is_some();
            let drawn = picture.pixels()[(y * 320 + x) as usize] != 0;
            both += usize::from(met && drawn);
            // The machine has whole pixels for corners, so the edge may be one off. It is 1
            // unit from the middle and 7 away.
            let is_edge = |at: i32, middle: i32| {
                let off = f64::from((at - middle).abs()) - 256.0 / 7.0;
                off.abs() < 1.5
            };
            assert!(
                met == drawn || is_edge(x, 160) || is_edge(y, 120),
                "{x}, {y}"
            );
        }
    }
    assert!(both > 5000, "{both}");
}

#[test]
fn clicking_again_chooses_what_is_behind() {
    let (mut editor, looks) = editor(TEXT);
    let view = View::new(eye(), 320, 240);
    let middle = view.ray([160.0, 120.0]);
    let mut chosen = Vec::new();
    for _ in 0..3 {
        let bodies = looks.bodies(editor.document.level(), &view.eye);
        editor.press(&middle, &bodies);
        editor.release();
        chosen.push(editor.selected());
    }
    assert_eq!(chosen, [Some(1), Some(2), Some(1)]);
    let bodies = looks.bodies(editor.document.level(), &view.eye);
    editor.press(&view.ray([160.0, 1.0]), &bodies);
    assert_eq!(editor.selected(), None);
    assert!(!editor.is_dragging() && !editor.document.is_dirty());
}

#[test]
fn what_is_hidden_is_chosen_last() {
    let (mut editor, looks) = editor(TEXT);
    editor.select(Some(1));
    editor.change_piece("presence", |piece| piece.presence = Presence::Hidden);
    let view = View::new(eye(), 320, 240);
    let bodies = looks.bodies(editor.document.level(), &view.eye);
    let met = hits(&view.ray([160.0, 120.0]), &bodies);
    assert_eq!(met.iter().map(|(n, _)| *n).collect::<Vec<_>>(), [2, 1]);
}

#[test]
fn a_drag_moves_along_the_ground_in_one_step() {
    let (mut editor, looks) = editor(TEXT);
    let mut eye = eye();
    eye.at[1] = 8.0;
    eye.look(0, 0x1C00);
    let view = View::new(eye, 320, 240);
    let bodies = looks.bodies(editor.document.level(), &view.eye);
    let start = view.pixel([0.3, 2.0, 0.3]).expect("it is seen");
    let end = view.pixel([2.2, 2.0, 1.1]).expect("it is seen");
    editor.press(&view.ray(start), &bodies);
    assert_eq!(editor.selected(), Some(1));
    editor.drag_to(&view.ray([start[0] + 2.0, start[1]]));
    editor.drag_to(&view.ray(end));
    editor.release();
    assert_eq!(at(&editor, 1), [2000, 0, 1000]);
    assert!(editor.document.is_dirty());
    editor.document.undo();
    assert_eq!(at(&editor, 1), [0, 0, 0]);
    assert!(!editor.document.is_dirty());
    editor.document.redo();
    assert_eq!(at(&editor, 1), [2000, 0, 1000]);
}

#[test]
fn things_are_put_on_what_is_there() {
    let (mut editor, looks) = editor(TEXT);
    let mut eye = Eye::new();
    eye.look_down_on([0.0, 0.0, 0.0], 40.0);
    let view = View::new(eye, 320, 240);
    editor.tool = Tool::Place;
    let piece = Piece::new(9);
    let path = "cube.mesh".to_owned();
    editor.next = Some(Next {
        stock: Stock::Mesh { path, piece },
        lift: 250,
    });
    let bodies = looks.bodies(editor.document.level(), &view.eye);
    let landing = |[x, high, z]: Spot| {
        let pixel = view.pixel([x, high, z]).expect("it is seen");
        editor.landing(&view.ray(pixel), &bodies)
    };
    // On the ground, on the step, on a cube and beside all of it.
    assert_eq!(landing([-6.1, 0.0, 3.2]), Some([-6000, 250, 3000]));
    assert_eq!(landing([9.0, 1.0, 3.0]), Some([9000, 1250, 3000]));
    assert_eq!(landing([0.1, 2.0, 0.1]), Some([0, 2250, 0]));
    assert_eq!(landing([-25.0, 0.0, 3.0]), Some([-25000, 250, 3000]));
    editor.put([1, 2, 3]).expect("there is room");
    let last = editor.document.level().placed.last().expect("it is there");
    assert_eq!(
        last.what.what,
        What::Piece(Piece::new(1)),
        "the mesh is known"
    );
    // Towards the sky there is no place.
    let sky = View::new(self::eye(), 320, 240).ray([160.0, 10.0]);
    assert_eq!(editor.landing(&sky, &bodies), None);
}

#[test]
fn one_more_like_it_is_as_high_over_the_ground() {
    let (mut editor, looks) =
        editor("mesh g ground.mesh\nput g 0 0 0\nthing gem 9 1.8 0 high=2.0\n");
    let bodies = looks.bodies(editor.document.level(), &eye());
    editor.pick(1, &bodies);
    let next = editor.next.clone().expect("it was there");
    assert_eq!((next.lift, editor.tool), (800, Tool::Place));
    assert_eq!(
        editor.spec().and_then(|spec| spec.value("high")),
        Some("2.0")
    );
    editor.change_spec("value", |spec| spec.values.clear());
    assert!(!editor.document.is_dirty(), "only the next one is another");
    editor.nudge([5, 1, 5]);
    assert_eq!(editor.next.map(|next| next.lift), Some(1300));
}

#[test]
fn what_is_chosen_can_be_changed_and_taken_away() {
    let (mut editor, _) = editor(TEXT);
    editor.select(Some(2));
    editor.nudge([-1, 0, 2]);
    editor.change_piece("yaw", |piece| piece.turn[0] = 1);
    editor.change_piece("yaw", |piece| piece.turn[0] = 12);
    assert_eq!(at(&editor, 2), [-500, 0, 7000]);
    editor.document.undo();
    assert_eq!(editor.piece().map(|(_, piece)| piece.turn), Some([0; 3]));
    editor.remove();
    assert_eq!((editor.selected(), editor.piece()), (None, None));
    assert_eq!(editor.document.level().placed.len(), 3);
    editor.document.undo();
    editor.document.undo();
    assert!(!editor.document.is_dirty());
}

#[test]
fn a_step_that_adds_or_removes_something_keeps_the_choice() {
    // The numbers of the meshes change as well, as each goes with the one made of it.
    let (mut editor, _) = editor(
        "mesh a a.mesh\nmesh b b.mesh\nmesh c c.mesh\nput a 0 0 0\nput b 0 0 0\nput c 0 0 0\n",
    );
    editor.select(Some(1));
    editor.remove();
    editor.select(Some(1));
    editor.step(false);
    assert_eq!(editor.selected(), Some(2));
    assert_eq!(editor.piece().map(|(path, _)| path), Some("c.mesh"));
    editor.step(true);
    assert_eq!(editor.piece().map(|(path, _)| path), Some("c.mesh"));
    editor.select(Some(0));
    editor.step(false);
    assert_eq!(editor.selected(), Some(0));
    editor.select(Some(1));
    editor.step(true);
    assert_eq!(editor.selected(), None);
}

#[test]
fn letting_go_is_no_click() {
    let (mut editor, looks) = editor(TEXT);
    let view = View::new(eye(), 320, 240);
    let bodies = looks.bodies(editor.document.level(), &view.eye);
    editor.select(Some(1));
    editor.press(&view.ray([160.0, 120.0]), &bodies);
    editor.let_go();
    assert_eq!((editor.selected(), editor.is_dragging()), (Some(1), false));
}

#[test]
fn another_text_of_the_file_keeps_the_choice() {
    let (mut editor, _) = editor(TEXT);
    editor.select(Some(3));
    let changed = TEXT.replace("put cube 0 0 0\n", "");
    editor.adopt(Level::parse(&changed).expect("it is right"));
    assert_eq!(editor.selected(), Some(2));
    assert!(!editor.document.is_dirty());
    editor.adopt(Level::default());
    assert_eq!(editor.selected(), None);
}

fn budget(text: &str) -> Budget {
    let (editor, looks) = editor(text);
    let level = editor.document.level();
    let shot = Shot {
        level,
        looks: &looks,
    };
    shot.budget(eye(), &looks.bodies(level, &eye()))
}

#[test]
fn the_list_of_faces_is_counted_as_the_game_fills_it() {
    let few = budget(TEXT);
    assert_eq!((few.percent, few.left_out), (1, false));
    let cube = "mesh cube cube.mesh\n".to_owned();
    let many = budget(&(cube.clone() + &"put cube 0 0 9\n".repeat(512)));
    assert!(many.percent > few.percent && !many.left_out);
    // The same with four corners in different colours each would not fit.
    assert_eq!(
        budget(&(cube + &"put cube 0 0 9 hidden\n".repeat(99))).percent,
        0
    );
    assert_eq!(budget("thing gem 0 0 0\n").percent, 1);
    assert_eq!(budget("near 2\nthing gem 0 0 0 near\n").percent, 0);
    assert_eq!(
        budget("thing walker 0 0 0\nthing nobody 0 0 0\n").percent,
        0
    );
}

#[test]
fn the_budget_says_what_lamps_take() {
    // One face of each cube is seen. It has one colour, so that it takes 6 words, and 9 with
    // lamps.
    let many = |name| {
        let mesh = format!("mesh {name} {name}.mesh\n");
        budget(&(mesh + &format!("put {name} 0 0 9\n").repeat(512)))
    };
    let few = many("cube");
    let lamps = Lamps {
        percent: 29,
        left_out: false,
        cycles: 512 * (700 + 8 * 42 + 95),
        cycles_of_four: 512 * (2000 + 8 * 92 + 95),
    };
    assert_eq!((few.percent, few.lamps), (19, Some(lamps)));
    assert_eq!(
        few.to_string(),
        "List of faces: 19% full here, 29% with lamps (+580k cycles, four: +1450k)"
    );
    // There is room for them only without lamps.
    let walls = many("walls");
    assert!(!walls.left_out && walls.lamps.is_some_and(|lamps| lamps.left_out));
    assert_eq!(
        walls.to_string(),
        "List of faces: 75% full here, and too full with lamps"
    );
}

#[test]
fn lamps_light_the_corners_of_what_the_level_puts() {
    let points = |text: &str| {
        let lamps = budget(text).lamps?;
        // Four lamps take 50 cycles more for each point, and 1,300 for each mesh.
        Some((lamps.cycles_of_four - lamps.cycles) / (1300 + 8 * 50))
    };
    let gem = "thing gem 0 0 0\n";
    assert_eq!(points(gem), None);
    // A thing with the mesh that the level puts is lit like that one.
    let cube = "mesh cube cube.mesh\nput cube 0 0 9";
    assert_eq!(points(&format!("{cube}\n{gem}")), Some(2));
    assert_eq!(points(&format!("{cube} hidden\n{gem}")), None);
}

#[test]
fn lamps_light_the_corners_of_what_other_levels_put() {
    let (editor, mut looks) = editor("thing gem 0 0 0\n");
    let level = editor.document.level();
    let mut is_lit = |other| {
        looks.read_levels(&files, [other].into_iter());
        let shot = Shot {
            level,
            looks: &looks,
        };
        let budget = shot.budget(eye(), &looks.bodies(level, &eye()));
        budget.lamps.is_some()
    };
    for other in ["hidden.level", "odd.level", "none.level"] {
        assert!(!is_lit(other), "{other}");
    }
    assert!(is_lit("cubes.level"));
}

#[test]
fn what_is_beside_the_picture_takes_nothing() {
    // 8 units away, a picture shows 5 to each side, and a cube reaches 2.5 at most.
    let cube = |x| budget(&format!("mesh cube cube.mesh\nput cube {x} 0 0\n"));
    for (x, percent) in [(0, 1), (7, 1), (10, 0), (-10, 0)] {
        let budget = cube(x);
        assert_eq!(budget.percent, percent, "{x}");
        assert_eq!(budget.lamps.is_some(), percent > 0, "{x}");
    }
    let fog = budget("fog 2 5\nmesh cube cube.mesh\nput cube 0 0 0\n");
    assert_eq!(fog, Budget::default());
    assert_eq!(fog.to_string(), "List of faces: 0% full here");
}

#[test]
fn what_cannot_be_read_is_still_there_to_be_chosen() {
    let (editor, looks) = editor("mesh m more.mesh\nput m 0 0 0\nthing nobody 3 0 0\n");
    assert!(
        looks
            .problem("more.mesh")
            .is_some_and(|p| p.contains("it is not there"))
    );
    let bodies = looks.bodies(editor.document.level(), &eye());
    let above = |x| Ray::down([x, 5.0, 0.0]);
    assert!(bodies[0].meets(&above(0.0)).is_some());
    assert!(bodies[1].meets(&above(3.0)).is_some());
    let (middle, reach) = bodies[1].middle();
    assert_eq!(middle, [3.0, 0.375, 0.0]);
    assert!(reach > 0.375 && reach < 1.0);
    let edges = bodies[1].edges();
    let long = edges.map(|[a, b]| (0..3).map(|n| (a[n] - b[n]).abs()).sum::<f64>());
    assert_eq!(long, [0.75; 12]);
}

#[test]
fn light_goes_by_two_angles() {
    let close = |a: [f64; 2], b: [f64; 2]| a.into_iter().zip(b).all(|(a, b)| (a - b).abs() < 1e-9);
    assert!(close(angles([0.0, -1.0, 1.0]), [0.0, 45.0]));
    assert!(close(angles([1.0, 0.0, 0.0]), [90.0, 0.0]));
    for degrees in [[30.0, 60.0], [-120.0, -10.0]] {
        assert!(close(angles(direction(degrees)), degrees));
    }
}

#[test]
fn places_become_whole_parts() {
    assert_eq!(place([0.0004, -1.2346, 9999.0]), [0, -1235, 500_000]);
    assert_eq!(spot([1500, 0, -250]), [1.5, 0.0, -0.25]);
    let spec = What::Thing(ThingSpec::new("gem"));
    assert!(Level::default().has_room_for(&spec));
}

#[test]
fn a_figure_is_shown_as_it_first_stands() {
    let (editor, looks) = editor("mesh g ground.mesh\nthing twins 0 0 0\n");
    let bodies = looks.bodies(editor.document.level(), &eye());
    assert!(!bodies[0].is_mark);
    // Two cubes in a row that is turned to the right.
    let (middle, reach) = bodies[0].middle();
    let (cube, _) = looks.piece("cube.mesh", &Piece::new(0)).middle();
    assert!((middle[1] - cube[1]).abs() < 0.01, "{middle:?} {cube:?}");
    assert!(reach > 2.9 && reach < 4.0, "{reach}");
}
