//! What one does to a mesh, checked by what the checks of `rivet models` say about it.

use rivet_space::{Draft, Mesh, Skin};

use super::chosen::{edge, edges};
use super::*;
use crate::level::{Eye, Ray, View};

mod careful;
mod hand;

const SIZE: [u16; 2] = [32, 32];

fn empty() -> Editor {
    Editor::new(Draft::parse("").expect("it is right"))
}

/// An editor with a body, whose faces are chosen.
fn with(solid: Solid) -> Editor {
    let mut editor = empty();
    editor.add(solid).expect("there is room");
    editor
}

/// The number of the face that looks along `way` most.
fn facing(mesh: &Mesh, way: Spot) -> usize {
    let look = |face: &usize| {
        let look = shape::looks(mesh, *face);
        let long = look.iter().map(|part| part * part).sum::<f64>().sqrt();
        (0..3).map(|axis| look[axis] * way[axis]).sum::<f64>() / long
    };
    let faces = 0..mesh.faces.len();
    let most = faces.max_by(|a, b| look(a).total_cmp(&look(b)));
    most.expect("there are faces")
}

/// A camera that looks straight at the front of a body.
fn before() -> Eye {
    let mut eye = Eye::new();
    eye.look(0, -0x1000);
    eye.at = [0.0, 0.5, -4.0];
    eye
}

fn choose_face(editor: &mut Editor, way: Spot) -> usize {
    let face = facing(editor.mesh(), way);
    editor.set_kind(Kind::Faces);
    editor.choose(Some(One::Face(face)), false);
    face
}

/// Has no holes, no faces through each other, none that cannot be drawn and none that looks
/// inwards, and reads the same after it was written.
fn is_whole(editor: &Editor) {
    let mesh = editor.mesh();
    assert_eq!(mesh.open_edges(), Vec::<[usize; 2]>::new());
    assert_eq!(mesh.crossings(), Vec::<[usize; 2]>::new());
    draws(editor);
    assert!(volume(mesh) > 0.0);
}

fn draws(editor: &Editor) {
    let skins = editor.mesh().textures.iter();
    let skins: Vec<Skin> = skins
        .map(|_| Skin {
            number: 0,
            size: SIZE,
        })
        .collect();
    editor.mesh().build(&skins).expect("it can be drawn");
    let text = editor.document.now().to_text();
    let again = Mesh::parse(&text).expect("it can be read");
    let points = |mesh: &Mesh| mesh.points.len();
    assert_eq!(points(&again), points(editor.mesh()));
    again.build(&skins).expect("it can be drawn");
}

/// What a closed mesh holds, in cubic units and as exact as sums are; less than 0 if it is
/// inside out.
fn volume(mesh: &Mesh) -> f64 {
    let part = |face: &rivet_space::Face| {
        let corners = corners(mesh, face);
        let look = shape::normal(&corners);
        let from = corners[0];
        (0..3).map(|axis| look[axis] * from[axis]).sum::<f64>() / 6.0
    };
    let all: f64 = mesh.faces.iter().map(part).sum();
    (all * 1e6).round() / 1e6
}

#[test]
fn a_new_mesh_begins_with_a_body_that_is_whole() {
    for (solid, faces) in [(Solid::Box, 6), (Solid::Cylinder, 14)] {
        let editor = with(solid);
        is_whole(&editor);
        assert_eq!(editor.chosen().len(), faces);
        assert_eq!(editor.bounds().map(|[low, _]| low[1]), Some(0));
    }
    let square = with(Solid::Square);
    draws(&square);
    assert_eq!(facing(square.mesh(), [0.0, 1.0, 0.0]), 0);
    assert!(shape::looks(square.mesh(), 0)[1] > 0.0);
}

#[test]
fn an_extruded_face_stays_closed_all_around() {
    let mut editor = with(Solid::Box);
    choose_face(&mut editor, [0.0, 1.0, 0.0]);
    editor.extrude().expect("there is room");
    is_whole(&editor);
    assert_eq!(
        (editor.mesh().faces.len(), editor.mesh().points.len()),
        (10, 12)
    );
    assert_eq!(volume(editor.mesh()), 1.25);
    // What is chosen is the face that went out.
    assert_eq!(editor.bounds().map(|[low, _]| low[1]), Some(320));

    // Two faces beside each other go out as one.
    let mut editor = with(Solid::Box);
    let top = choose_face(&mut editor, [0.0, 1.0, 0.0]);
    let right = facing(editor.mesh(), [1.0, 0.0, 0.0]);
    editor.choose(Some(One::Face(right)), true);
    assert_eq!(*editor.chosen(), Chosen::Faces([top, right].into()));
    editor.extrude().expect("there is room");
    is_whole(&editor);
    assert_eq!(editor.mesh().faces.len(), 12);

    // All of them have no way out.
    let mut editor = with(Solid::Box);
    let before = editor.document.now().clone();
    assert!(editor.extrude().is_err());
    assert_eq!(*editor.document.now(), before);
}

#[test]
fn an_extruded_edge_goes_on_with_its_face() {
    let mut editor = with(Solid::Square);
    editor.set_kind(Kind::Points);
    editor.choose(None, false);
    for (number, point) in editor.mesh().points.clone().iter().enumerate() {
        if point.at[0] > 0 {
            editor.choose(Some(One::Point(number)), true);
        }
    }
    editor.set_kind(Kind::Edges);
    assert_eq!(editor.chosen().len(), 1);
    editor.extrude().expect("there is room");
    draws(&editor);
    let mesh = editor.mesh();
    assert_eq!(mesh.faces.len(), 2);
    assert!((0..2).all(|face| shape::looks(mesh, face)[1] > 0.0));
    assert_eq!(editor.bounds(), Some([[192, 0, -128], [192, 0, 128]]));
    // An edge between two faces cannot.
    let shared = edges(mesh).into_iter().find(|shared| {
        let has = |face: &&rivet_space::Face| ways(face).any(|way| edge(way) == *shared);
        mesh.faces.iter().filter(has).count() == 2
    });
    editor.choose(shared.map(One::Edge), false);
    assert!(editor.extrude().is_err());
}

#[test]
fn a_cut_goes_around_the_mesh() {
    for (solid, faces) in [(Solid::Box, 10), (Solid::Cylinder, 22)] {
        let mut editor = with(solid);
        let whole = volume(editor.mesh());
        editor.set_kind(Kind::Edges);
        let mesh = editor.mesh();
        let upright = edges(mesh).into_iter().find(|ends| {
            let [a, b] = ends.map(|point| mesh.points[point].at);
            a[0] == b[0] && a[2] == b[2]
        });
        editor.choose(upright.map(One::Edge), false);
        editor.cut().expect("there is room");
        is_whole(&editor);
        assert_eq!(editor.mesh().faces.len(), faces);
        assert_eq!(volume(editor.mesh()), whole);
        // The new edges are chosen, half as high.
        assert_eq!(
            editor.bounds().map(|[low, high]| [low[1], high[1]]),
            Some([128; 2])
        );
    }
}

#[test]
fn cuts_that_cross_leave_no_edge_within_another() {
    // Three edges at one corner: around all three axes, and so across each face twice.
    let mut editor = with(Solid::Box);
    let whole = volume(editor.mesh());
    editor.set_kind(Kind::Edges);
    let at_corner = edges(editor.mesh()).into_iter().filter(|edge| edge[0] == 0);
    editor.choose(None, false);
    for edge in at_corner {
        editor.choose(Some(One::Edge(edge)), true);
    }
    assert_eq!(editor.chosen().len(), 3);
    editor.cut().expect("there is room");
    is_whole(&editor);
    assert_eq!(
        (editor.mesh().faces.len(), volume(editor.mesh())),
        (24, whole)
    );
}

#[test]
fn faces_of_three_corners_are_cut_too() {
    let mut editor = with(Solid::Box);
    // Two opposite corners of the lid, and then all edges there.
    let top = facing(editor.mesh(), [0.0, 1.0, 0.0]);
    let corners = editor.mesh().faces[top].corners.clone();
    editor.set_kind(Kind::Points);
    editor.choose(Some(One::Point(corners[0].point)), false);
    editor.choose(Some(One::Point(corners[2].point)), true);
    editor.cut().expect("they are opposite");
    is_whole(&editor);
    assert_eq!(editor.mesh().faces.len(), 7);
    let all = edges(editor.mesh());
    for number in 0..all.len() {
        for other in 0..all.len() {
            let mut both = Editor::new(editor.document.now().clone());
            both.set_kind(Kind::Edges);
            let one = |number: usize| all.iter().nth(number).copied().map(One::Edge);
            both.choose(one(number), false);
            both.choose(one(other), true);
            if both.chosen().is_empty() {
                continue;
            }
            both.cut().expect("there is room");
            is_whole(&both);
            assert_eq!(volume(both.mesh()), 1.0);
        }
    }
}

#[test]
fn a_hole_is_filled_as_the_faces_around_it_look() {
    for way in [[0.0, 1.0, 0.0], [0.0, 0.0, 1.0], [-1.0, 0.0, 0.0]] {
        let mut editor = with(Solid::Box);
        let face = choose_face(&mut editor, way);
        let points = Chosen::Faces([face].into()).points(editor.mesh());
        editor.remove();
        assert_eq!(editor.mesh().open_edges().len(), 4);
        editor.set_kind(Kind::Points);
        for point in points {
            editor.choose(Some(One::Point(point)), true);
        }
        editor.fill(&Eye::new()).expect("there are four");
        is_whole(&editor);
        assert_eq!(editor.mesh().faces.len(), 6);
    }
    // With nothing beside it, one sees it from where one is.
    let mut editor = empty();
    editor.document.change(None, |draft| {
        let square = [[0, 0, 0], [256, 256, 0], [256, 0, 0], [0, 256, 0]];
        draft.add_points(&square).expect("there is room");
    });
    editor
        .document
        .choose(Chosen::all(Kind::Points, editor.mesh()));
    editor.fill(&Eye::new()).expect("there are four");
    assert!(shape::looks(editor.mesh(), 0)[2] < 0.0);
    draws(&editor);
    let count = editor.mesh().faces.len();
    editor.document.choose(Chosen::Points([0, 1].into()));
    assert!(editor.fill(&Eye::new()).is_err());
    assert_eq!(editor.mesh().faces.len(), count);
}

#[test]
fn half_a_body_is_made_whole_by_the_mirror() {
    let mut editor = with(Solid::Box);
    // The half to the right, without the face in the mirror.
    editor.put_middle(0, 128.0);
    choose_face(&mut editor, [-1.0, 0.0, 0.0]);
    editor.remove();
    choose_face(&mut editor, [0.0, 1.0, 0.0]);
    editor.extrude().expect("there is room");
    // The wall that the extruded lid got in the mirror.
    let walls = editor.mesh().faces.iter().enumerate();
    let is_in_mirror = |face: &rivet_space::Face| {
        let mut points = face.corners.iter().map(|corner| corner.point);
        points.all(|point| editor.mesh().points[point].at[0] == 0)
    };
    let inner = walls.filter(|(_, face)| is_in_mirror(face)).map(|(n, _)| n);
    editor.document.choose(Chosen::Faces(inner.collect()));
    editor.remove();
    editor.choose(None, false);
    let count = editor.mesh().faces.len();
    editor.mirror().expect("there is room");
    is_whole(&editor);
    assert_eq!(editor.mesh().faces.len(), 2 * count);
    assert_eq!(volume(editor.mesh()), 2.5);
    // The other side is there now.
    editor.document.choose(Chosen::none(Kind::Faces));
    assert!(editor.mirror().is_err());
}

#[test]
fn points_are_joined_in_their_middle() {
    let mut editor = with(Solid::Box);
    choose_face(&mut editor, [0.0, 1.0, 0.0]);
    editor.join().expect("there are four");
    is_whole(&editor);
    // A pyramid.
    assert_eq!(
        (editor.mesh().faces.len(), editor.mesh().points.len()),
        (5, 5)
    );
    assert_eq!(editor.bounds(), Some([[0, 256, 0]; 2]));
    assert!(editor.join().is_err());
}
