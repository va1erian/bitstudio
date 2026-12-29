//! What goes wrong only now and then: rare forms, and one step after another.

use std::collections::BTreeSet;

use super::*;
use crate::figure::Orbit;
use crate::level::halves;

/// A mesh of its text, with nothing chosen.
fn of(text: &str) -> Editor {
    Editor::new(Draft::parse(text).expect("it is right"))
}

/// The two places between which a face of four is cut in two.
fn cut(mesh: &Mesh, face: usize) -> [Place; 2] {
    let corners = &mesh.faces[face].corners;
    let mut ends = [1, 3].map(|corner| mesh.points[corners[corner].point].at);
    ends.sort();
    ends
}

#[test]
fn a_step_back_chooses_what_was_chosen_then() {
    let mut editor = with(Solid::Box);
    editor.choose(Some(One::Face(0)), false);
    editor.remove();
    editor.choose(Some(One::Face(0)), false);
    editor.back(false);
    assert_eq!(*editor.chosen(), Chosen::Faces([0].into()));
    // Numbers count from the mesh that they belong to.
    editor.back(true);
    editor.choose(Some(One::Face(4)), false);
    editor.back(false);
    editor.back(true);
    assert_eq!(*editor.chosen(), Chosen::Faces([4].into()));
}

#[test]
fn what_is_chosen_is_the_same_after_another_program_wrote_the_file() {
    let points = "point a 0 0 0\npoint b 0 1 0\npoint c 1 1 0\npoint d 1 0 0\n";
    let before = format!("{points}face a b c\nface a c d\n");
    let after = format!("point x 5 5 5\n{points}face x b c\nface a c d\n");
    for (one, now) in [
        (One::Face(1), Chosen::Faces([1].into())),
        (One::Face(0), Chosen::none(Kind::Faces)),
        (One::Point(1), Chosen::Points([2].into())),
        (One::Edge([2, 3]), Chosen::Edges([[3, 4]].into())),
        (One::Edge([0, 1]), Chosen::none(Kind::Edges)),
    ] {
        let mut editor = of(&before);
        let kind = match one {
            One::Point(_) => Kind::Points,
            One::Edge(_) => Kind::Edges,
            One::Face(_) => Kind::Faces,
        };
        editor.set_kind(kind);
        editor.choose(Some(one), false);
        editor.adopt(Draft::parse(&after).expect("it is right"));
        assert_eq!(*editor.chosen(), now, "{one:?}");
    }
    // Two on the same points, of which one shines.
    let two = format!("{points}face a b c\nface a b c mix=add\n");
    let mut editor = of(&two);
    editor.choose(Some(One::Face(1)), false);
    editor.adopt(Draft::parse(&two).expect("it is right"));
    assert_eq!(*editor.chosen(), Chosen::Faces([1].into()));
}

#[test]
fn a_box_takes_a_face_of_which_one_sees_a_half() {
    let editor =
        of("point a -1 0 0\npoint b 0 1 0\npoint c -1.5 0 -2\npoint d 0 -1 0\nface a b c d\n");
    let mut eye = Eye::new();
    eye.look(0, -0x1000);
    eye.at = [0.0, 0.0, -10.0];
    let sight = Sight::new(editor.mesh(), View::new(eye, 320, 240), false);
    let there = sight.within(Kind::Faces, [[0.0; 2], [320.0, 240.0]]);
    assert_eq!(there, Chosen::Faces([0].into()));
}

#[test]
fn what_is_done_to_something_else_is_another_step() {
    let mut editor = with(Solid::Box);
    let first = editor.mesh().faces[0].corners[0].color;
    editor.choose(Some(One::Face(0)), false);
    editor.set_paint([1, 2, 3]);
    editor.choose_all(Chosen::Faces([1].into()), true);
    editor.set_paint([4, 5, 6]);
    editor.back(false);
    assert_eq!(painted(editor.mesh(), [1, 2, 3]), 4);
    editor.set_paint([4, 5, 6]);
    editor.set_kind(Kind::Points);
    editor.set_paint([7, 8, 9]);
    editor.back(false);
    assert_eq!(painted(editor.mesh(), [4, 5, 6]), 8);
    editor.back(false);
    editor.back(false);
    assert_eq!(painted(editor.mesh(), first), 24);
}

/// How many corners have this colour.
fn painted(mesh: &Mesh, color: [u8; 3]) -> usize {
    let corners = mesh.faces.iter().flat_map(|face| &face.corners);
    corners.filter(|corner| corner.color == color).count()
}

#[test]
fn a_bent_face_keeps_its_fold() {
    let bent = "point a 1 0 0\npoint b 1 1 0\npoint c 2 1 1\npoint d 2 0 0\nface a b c d\n";
    let mut editor = of(bent);
    let fold = cut(editor.mesh(), 0);
    editor.mirror().expect("there is room");
    let there = cut(editor.mesh(), 1).map(|[x, y, z]| [-x, y, z]);
    assert!(there.iter().all(|end| fold.contains(end)), "{there:?}");
    editor.flip().expect("it is chosen");
    assert_eq!(cut(editor.mesh(), 1).map(|[x, y, z]| [-x, y, z]), there);
}

#[test]
fn a_mirror_keeps_points_apart_that_are_at_one_place() {
    let text = "point a 1 0 0\npoint b 1 1 0\npoint c 2 1 0\npoint d 2 1 0\npoint e -2 1 0\n\
                point f -2 0 0\npoint g -3 0 0\nface a b c d\nface e f g\n";
    let mut editor = of(text);
    editor.choose(Some(One::Face(0)), false);
    editor.mirror().expect("there is room");
    let new = &editor.mesh().faces[2].corners;
    let points: Numbers = new.iter().map(|corner| corner.point).collect();
    assert_eq!(points.len(), 4);
    assert!(points.contains(&4), "that is there already");
    let text = editor.document.now().to_text();
    Mesh::parse(&text).expect("it can be read again");
    // With two points at the place there, each gets one of them.
    let text = "point a 1 0 0\npoint b 1 1 0\npoint c 2 1 0\npoint d 2 1 0\npoint e -2 1 0\n\
                point f -2 1 0\npoint g -3 0 0\nface a b c d\nface e f g\n";
    let mut editor = of(text);
    editor.choose(Some(One::Face(0)), false);
    editor.mirror().expect("there is room");
    assert_eq!(editor.mesh().points.len(), 9);
}

#[test]
fn a_box_chooses_every_face_that_one_sees() {
    let mut editor = with(Solid::Box);
    // A box whose lid is bent.
    editor.set_kind(Kind::Points);
    let corner = editor.mesh().points.iter().position(|p| p.at[1] > 0);
    let corner = corner.expect("it has a lid");
    editor.choose(Some(One::Point(corner)), false);
    editor.put_middle(1, 300.0);
    let mesh = editor.mesh();
    let mut orbit = Orbit::new();
    orbit.show([0.0, 0.5, 0.0], 1.0);
    for turn in 0..2000 {
        orbit.turn(331, [40, -40][turn / 50 % 2]);
        let view = View::new(orbit.eye(), 320, 240);
        let from = orbit.eye().at;
        let is_to_us = |face: &usize| {
            let corners = corners(mesh, &mesh.faces[*face]);
            halves(&corners).iter().all(|half| {
                let look = shape::normal(half);
                let far = (0..3).map(|axis| (from[axis] - half[0][axis]) * look[axis]);
                far.sum::<f64>() > 0.0
            })
        };
        let seen: Numbers = (0..mesh.faces.len()).filter(is_to_us).collect();
        let all = [[0.0; 2], [320.0, 240.0]];
        let there = Sight::new(mesh, view, false).within(Kind::Faces, all);
        let Chosen::Faces(there) = there else {
            panic!("they are faces")
        };
        assert!(there.is_superset(&seen), "{turn}: {there:?}, {seen:?}");
    }
}

#[test]
fn an_edge_that_goes_past_the_camera_is_taken_where_one_sees_it() {
    let editor =
        of("point a -1 0 -9\npoint b -1 0 9\npoint c 1 0 9\npoint d 1 0 -9\nface a b c d\n");
    let mut eye = Eye::new();
    eye.look(0, -0x1000);
    eye.at = [0.0, 1.0, -4.0];
    let view = View::new(eye, 320, 240);
    let there = [-1.0, 0.0, 0.0];
    let at = view.pixel(there).expect("it is before the camera");
    let sight = Sight::new(editor.mesh(), view, false);
    let (one, place) = sight.pick(Kind::Edges, at, 2.0).expect("it is there");
    assert_eq!(one, One::Edge([0, 1]));
    assert!((place[2] - there[2]).abs() < 0.01, "{place:?}");
}

#[test]
fn faces_are_laid_anew_on_the_texture_that_they_have() {
    let text = "texture water w.png 16 16 8\npoint a 0 0 0\npoint b 0 1 0\npoint c 1 1 0\n\
                point d 1 0 0\nface a:0,0 b:0,1 c:1,1 d:1,0 texture=water\n";
    let mut editor = of(text);
    editor.sizes = vec![Some([16, 16])];
    editor.choose(Some(One::Face(0)), false);
    editor.lay_anew().expect("it has one");
    let mesh = editor.mesh();
    assert_eq!((mesh.textures.len(), mesh.faces[0].texture), (1, Some(0)));
    let places: Vec<_> = mesh.faces[0].corners.iter().map(|c| c.place).collect();
    assert!(places.contains(&[16, 16]), "{places:?}");
    // Its picture is chosen by its path, and still moves.
    let before = editor.mesh().clone();
    editor.put_texture("w.png", [16, 64]).expect("it is chosen");
    assert_eq!(*editor.mesh(), before);
    editor.take_texture().expect("it is chosen");
    assert!(editor.lay_anew().is_err());
    // A person wrote that line.
    assert_eq!(editor.mesh().textures.len(), 1);
    // Frames that do not fit the picture are of no use.
    editor.sizes = vec![None];
    editor.put_texture("w.png", [32, 16]).expect("it is chosen");
    assert_eq!(editor.mesh().faces[0].texture, Some(1));
    // What the picture is now counts, and not what it was.
    editor.sizes = vec![None, Some([64, 64])];
    editor.put_texture("w.png", SIZE).expect("it is chosen");
    let corners = editor.mesh().faces[0].corners.iter();
    assert_eq!(corners.map(|c| c.place[0]).max(), Some(32));
}

#[test]
fn only_the_picture_that_stays_is_named() {
    let mut editor = with(Solid::Square);
    for path in ["a.png", "b.png", "c.png"] {
        editor.put_texture(path, SIZE).expect("it is chosen");
    }
    let textures = &editor.mesh().textures;
    assert_eq!((textures.len(), textures[0].path.as_str()), (1, "c.png"));
    assert!(editor.put_texture("red brick.png", SIZE).is_err());
    editor.remove();
    assert!(editor.mesh().textures.is_empty());
}

#[test]
fn what_grows_at_the_end_of_the_space_keeps_its_form() {
    let mut editor = with(Solid::Cylinder);
    editor.put_middle(0, 120.0 * 256.0);
    let count = |editor: &Editor| {
        let points = editor.mesh().points.iter().map(|point| point.at);
        points.collect::<BTreeSet<Place>>().len()
    };
    let before = count(&editor);
    editor.stretch(0, 40.0 * 256.0);
    assert_eq!(count(&editor), before);
    let [low, high] = editor.bounds().expect("it is chosen");
    assert_eq!((low[0], high[0]), (28673, 32767));
}

#[test]
fn a_mirror_adds_what_looks_the_other_way_too() {
    let points = "point a 1 0 0\npoint b 1 1 0\npoint c 2 1 0\n";
    let mut editor = of(&format!("{points}face a b c\nface c b a\n"));
    editor.choose(Some(One::Face(0)), false);
    editor.mirror().expect("there is room");
    editor.choose(None, false);
    editor.mirror().expect("the back is not there yet");
    assert_eq!(editor.mesh().faces.len(), 4);
    editor.choose(None, false);
    assert!(editor.mirror().is_err());
    // What lies in the mirror is on both sides.
    let mut editor = of("point a 0 0 0\npoint b 0 1 0\npoint c 0 1 1\nface a b c\n");
    assert!(editor.mirror().is_err());
}
