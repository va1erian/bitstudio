use std::collections::BTreeSet;

use rivet_mir::space::{MAX_FACES, MAX_POINTS, Mix};

use super::*;
use crate::{Corner, Face};

/// A house with comments, and its points and faces mixed.
const HOUSE: &str = "# A house.
texture wood gfx/wood.png  # oak

smooth 40
# The wall.
point a -1 0.0 1
point b  1 0 1   # below
point c  1 1.8 1
point d -1 1.8 1
face a:0,0 b:8,0 c:8,8 d:0,8 texture=wood

# The roof.
point top 0 2.5 2
face d c top #ff0000
face c b top #ff0000   # the side
# That is all.
";

fn draft(text: &str) -> Draft {
    Draft::parse(text).expect("it is right")
}

/// What is written can be read, and says the same. A point that is written above others that
/// were before it gets another number, but not another name.
fn text(draft: &Draft) -> String {
    let text = draft.to_text();
    let again = self::draft(&text);
    assert_eq!(said(again.mesh()), said(draft.mesh()), "{text}");
    assert_eq!(again.mesh().smooth, draft.mesh().smooth);
    assert_eq!(again.to_text(), text);
    text
}

/// The points of a mesh, and its faces with the names of what they have.
fn said(mesh: &Mesh) -> (BTreeSet<String>, Vec<String>) {
    let points = mesh.points.iter().map(|point| format!("{point:?}"));
    let faces = mesh.faces.iter().map(|face| {
        let texture = face.texture.map(|texture| &mesh.textures[texture].path);
        let corners = face.corners.iter().map(|corner| {
            let point = &mesh.points[corner.point].name;
            format!("{point} {:?} {:?}", corner.place, corner.color)
        });
        format!(
            "{:?} {texture:?} {:?}",
            corners.collect::<Vec<_>>(),
            face.mix
        )
    });
    (points.collect(), faces.collect())
}

fn face(points: &[usize]) -> Face {
    let corner = |point: &usize| Corner {
        point: *point,
        place: [0; 2],
        color: [255; 3],
        normal: None,
    };
    Face {
        corners: points.iter().map(corner).collect(),
        texture: None,
        mix: None,
        line: 0,
    }
}

fn numbers<const N: usize>(numbers: [usize; N]) -> BTreeSet<usize> {
    BTreeSet::from(numbers)
}

#[test]
fn what_nobody_changed_is_written_as_it_was() {
    assert_eq!(text(&draft(HOUSE)), HOUSE);
    assert_eq!(text(&draft("# Nothing yet.\n")), "# Nothing yet.\n");
    assert_eq!(draft("").to_text(), "");
}

#[test]
fn only_the_lines_of_what_changed_are_new() {
    let mut house = draft(HOUSE);
    house.move_point(1, [256, 0, 300]);
    house.face_mut(2).mix = Some(Mix::Add);
    let wanted = HOUSE
        .replace("point b  1 0 1   #", "point b 1 0 1.172   #")
        .replace("face c b top #ff0000 ", "face c b top mix=add #ff0000 ");
    assert_eq!(text(&house), wanted);
}

#[test]
fn every_length_is_read_as_it_was_written() {
    let mut one = draft("point a 0 0 0\n");
    for part in (i16::MIN + 1..=i16::MAX).step_by(7) {
        one.move_point(0, [part, -(part / 2), 0]);
        assert_eq!(draft(&one.to_text()).mesh(), one.mesh());
    }
}

#[test]
fn what_is_new_comes_behind_its_kind_and_is_above_what_names_it() {
    let mut house = draft(HOUSE);
    let new = house
        .add_points(&[[0, 0, 512], [0, 128, 512]])
        .expect("there is room");
    assert_eq!(new, [5, 6]);
    let faces = house.add_faces(vec![face(&[0, 5, 6])]);
    assert_eq!(faces, Ok(numbers([3])));
    // The wall gets a new corner, whose line was behind it.
    house.face_mut(0).corners[1].point = 5;
    let brick = house.texture("gfx/brick-red.png").unwrap();
    assert_eq!((brick, house.texture("gfx/wood.png")), (1, Ok(0)));
    house.face_mut(3).texture = Some(brick);
    let text = text(&house);
    let at = |line: &str| text.find(line).unwrap_or_else(|| panic!("{line}: {text}"));
    let order = [
        "texture wood",
        "texture brick_red gfx/brick-red.png\n",
        "point p6 0 0 2\n",
        "face a:0,0 p6:8,0 c:8,8 d:0,8 texture=wood\n",
        "# The roof.",
        "point top",
        "point p7 0 0.5 2\n",
        "face c b top",
        "face a:0,0 p6:0,0 p7:0,0 texture=brick_red\n# That is all.",
    ];
    assert!(order.map(at).is_sorted(), "{text}");
}

#[test]
fn a_new_file_grows_below_its_comments() {
    let mut one = draft("# Mine.\n");
    let points = one.add_points(&[[0; 3], [0, 256, 0], [256, 0, 0]]);
    assert_eq!(points, Ok(vec![0, 1, 2]));
    one.add_faces(vec![face(&[0, 1, 2])])
        .expect("there is room");
    one.set_smooth(Some(60));
    let wanted = "# Mine.\nsmooth 60\npoint p1 0 0 0\npoint p2 0 1 0\npoint p3 1 0 0\n\
                  face p1 p2 p3\n";
    assert_eq!(text(&one), wanted);
    one.set_smooth(None);
    assert!(!text(&one).contains("smooth"));
}

#[test]
fn faces_go_with_the_points_that_only_they_had() {
    let mut house = draft(HOUSE);
    house.remove_faces(&numbers([1, 2]));
    let names: Vec<&str> = house
        .mesh()
        .points
        .iter()
        .map(|p| p.name.as_str())
        .collect();
    assert_eq!(names, ["a", "b", "c", "d"]);
    // What was said above them may be about more.
    assert!(text(&house).ends_with("texture=wood\n\n# The roof.\n# That is all.\n"));
}

#[test]
fn points_go_with_the_faces_that_have_them() {
    let mut house = draft(HOUSE);
    house.remove_points(&numbers([0]));
    assert_eq!(house.mesh().points.len(), 4);
    let text = text(&house);
    assert!(
        !text.contains("face a") && text.contains("# The wall.\npoint b "),
        "{text}"
    );
    assert!(
        text.contains("face d c top #ff0000\nface c b top"),
        "{text}"
    );
}

#[test]
fn points_that_become_one_make_faces_smaller() {
    let mut house = draft(HOUSE);
    // One side of the roof is flat then.
    assert_eq!(house.join(&numbers([2, 4]), [0, 512, 256]), Some(2));
    let mesh = house.mesh();
    assert_eq!(mesh.points.len(), 4);
    assert_eq!(mesh.points[2].at, [0, 512, 256]);
    assert_eq!(mesh.faces.len(), 1);
    house.join(&numbers([2, 3]), [0; 3]);
    let points: Vec<usize> = house.mesh().faces[0]
        .corners
        .iter()
        .map(|c| c.point)
        .collect();
    assert_eq!(points, [0, 1, 2]);
    text(&house);
    // A lone face leaves the one point only.
    assert_eq!(house.join(&numbers([1, 2]), [0; 3]), Some(0));
    assert!(house.mesh().faces.is_empty());
    assert_eq!(house.mesh().points.len(), 1);
}

#[test]
fn a_mesh_stays_as_large_as_it_may_be() {
    let mut one = Draft::default();
    let points = one
        .add_points(&[[0; 3]; MAX_POINTS])
        .expect("there is room");
    assert_eq!(points.len(), MAX_POINTS);
    assert!(one.add_points(&[[0; 3]]).is_err());
    one.add_faces(vec![face(&[0, 1, 2]); MAX_FACES])
        .expect("there is room");
    assert!(one.add_faces(vec![face(&[0, 1, 2])]).is_err());
    assert_eq!(
        (one.mesh().points.len(), one.mesh().faces.len()),
        (MAX_POINTS, MAX_FACES)
    );
    text(&one);
}

#[test]
fn a_face_that_folds_onto_itself_is_gone() {
    let mut mesh = "point a 0 1 0\npoint b 0 1 1\npoint c 1 1 1\npoint d 1 1 0\n".to_owned();
    mesh += "point e 0 0 0\npoint f 0 0 1\npoint g 1 0 1\npoint h 1 0 0\nface a b c d\n";
    mesh += "face e a d h\nface f b a e\nface g c b f\nface h d c g\nface f e h g\n";
    let mut cube = draft(&mesh);
    assert_eq!(cube.mesh().open_edges(), [[0; 2]; 0]);
    // Opposite corners of the lid.
    cube.join(&numbers([0, 2]), [128, 256, 128]);
    assert_eq!(cube.mesh().faces.len(), 5);
    assert_eq!(cube.mesh().open_edges(), [[0; 2]; 0]);
    text(&cube);
}

#[test]
fn textures_that_were_only_tried_are_not_kept() {
    let mut house = draft(HOUSE);
    let count = house.mesh().textures.len();
    house.texture("gfx/one.png").unwrap();
    let two = house.texture("gfx/two.png").unwrap();
    house.face_mut(0).texture = Some(two);
    house.drop_new_textures();
    let mesh = house.mesh();
    assert_eq!(mesh.textures.len(), count + 1);
    assert_eq!(mesh.faces[0].texture, Some(count));
    assert_eq!(mesh.textures[count].path, "gfx/two.png");
    text(&house);
    assert!(house.texture("gfx/a wall.png").is_err());
}
