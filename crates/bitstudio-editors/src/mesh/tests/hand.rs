//! What the pointer and the keys do: choose, drag, paint and lay on a texture.

use super::*;

#[test]
fn a_drag_goes_in_the_plane_before_the_camera_and_snaps() {
    let mut editor = with(Solid::Box);
    choose_face(&mut editor, [0.0, 0.0, -1.0]);
    let eye = before();
    let ray = |x: f64, y: f64| Ray {
        from: eye.at,
        way: [x, y - 0.5, 3.5],
    };
    editor.hold([0.0, 0.5, -0.5], &ray(0.0, 0.5), &eye);
    editor.drag_to(&ray(0.3, 0.9));
    assert_eq!(editor.bounds(), Some([[-64, 128, -128], [192, 384, -128]]));
    editor.drag_to(&ray(1.0, 0.5));
    assert_eq!(editor.bounds(), Some([[128, 0, -128], [384, 256, -128]]));
    editor.let_go();
    // All of the drag is one step.
    editor.back(false);
    assert_eq!(editor.bounds(), Some([[-128, 0, -128], [128, 256, -128]]));
    editor.back(true);
    assert_eq!(editor.bounds(), Some([[128, 0, -128], [384, 256, -128]]));
}

#[test]
fn nothing_goes_where_a_file_has_no_places() {
    let mut editor = with(Solid::Box);
    editor.put_middle(0, 1e9);
    assert_eq!(editor.bounds(), Some([[32511, 0, -128], [32767, 256, 128]]));
    editor.put_middle(0, -1e9);
    editor.stretch(1, 1e9);
    draws(&editor);
    assert_eq!(
        editor.bounds(),
        Some([[-32767, -32767, -128], [-32511, 32767, 128]])
    );
}

#[test]
fn keys_move_as_the_camera_sees_it() {
    let mut editor = with(Solid::Square);
    let mut eye = Eye::new();
    editor.nudge([1, 0, 0], &eye);
    assert_eq!(editor.bounds().map(|[low, _]| low), Some([-64, 0, -128]));
    // From the right side, away is to the left.
    eye.look(-0x4000, 0);
    editor.nudge([1, 0, 1], &eye);
    assert_eq!(editor.bounds().map(|[low, _]| low), Some([-128, 0, -64]));
}

#[test]
fn a_texture_is_laid_as_one_sees_the_faces() {
    let mut editor = with(Solid::Box);
    editor
        .put_texture("gfx/wood.png", SIZE)
        .expect("they are chosen");
    draws(&editor);
    let mesh = editor.mesh();
    for face in &mesh.faces {
        assert_eq!(face.corners.iter().map(|c| c.color).max(), Some([0xFF; 3]));
        // Upright and not mirrored: right on the picture is to the right of who looks at it.
        let at = |corner: usize| face.corners[corner].place.map(i32::from);
        let [a, b, c] = [at(0), at(1), at(2)];
        let turn = (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0]);
        assert_eq!(turn, 32 * 32, "{face:?}");
        let look = shape::normal(&corners(mesh, face));
        for corner in face.corners.iter().filter(|_| look[1] == 0.0) {
            let is_high = mesh.points[corner.point].at[1] > 0;
            assert_eq!(corner.place[1], if is_high { 0 } else { 32 });
        }
    }
    // What is pulled out has as many pixels for each unit at its sides.
    editor.sizes = vec![Some(SIZE)];
    choose_face(&mut editor, [0.0, 1.0, 0.0]);
    editor.extrude().expect("there is room");
    draws(&editor);
    for face in &editor.mesh().faces[6..] {
        let places = face.corners.iter().map(|corner| corner.place);
        let most = places.fold([0; 2], |most, at| [most[0].max(at[0]), most[1].max(at[1])]);
        assert_eq!(most, [32, 8]);
    }
}

#[test]
fn colours_go_to_the_corners_that_are_chosen() {
    let mut editor = with(Solid::Box);
    editor.set_kind(Kind::Points);
    editor.choose(Some(One::Point(0)), false);
    editor.set_paint([1, 2, 3]);
    let painted = |mesh: &Mesh| {
        let corners = mesh.faces.iter().flat_map(|face| &face.corners);
        corners.filter(|corner| corner.color == [1, 2, 3]).count()
    };
    assert_eq!(painted(editor.mesh()), 3);
    editor.back(false);
    editor.set_kind(Kind::Edges);
    let one = edges(editor.mesh()).first().copied();
    editor.choose(one.map(One::Edge), false);
    editor.set_paint([1, 2, 3]);
    // Both corners of both faces at the edge.
    assert_eq!(painted(editor.mesh()), 4);
}

fn picked(sight: &Sight<'_>, kind: Kind, at: [f64; 2], reach: f64) -> Option<One> {
    sight.pick(kind, at, reach).map(|(one, _)| one)
}

#[test]
fn one_chooses_what_one_sees() {
    let editor = with(Solid::Box);
    let eye = before();
    let view = View::new(eye, 320, 240);
    let mesh = editor.mesh();
    let front = facing(mesh, [0.0, 0.0, -1.0]);
    let sight = Sight::new(mesh, view, false);
    assert_eq!(sight.points().len(), 4);
    assert_eq!(sight.edges().len(), 4);
    assert_eq!(
        picked(&sight, Kind::Faces, [160.0, 120.0], 0.0),
        Some(One::Face(front))
    );
    let all = [[0.0, 0.0], [320.0, 240.0]];
    assert_eq!(sight.within(Kind::Points, all).len(), 4);
    assert_eq!(sight.within(Kind::Edges, all).len(), 4);
    assert_eq!(
        sight.within(Kind::Faces, all),
        Chosen::Faces([front].into())
    );
    let point = mesh.faces[front].corners[0].point;
    let [x, y] = view.pixel(spot(mesh.points[point].at)).expect("it is seen");
    assert_eq!(
        picked(&sight, Kind::Points, [x + 3.0, y], 5.0),
        Some(One::Point(point))
    );
    assert_eq!(picked(&sight, Kind::Points, [x + 9.0, y], 5.0), None);
    let next = mesh.faces[front].corners[1].point;
    let [other, _] = view.pixel(spot(mesh.points[next].at)).expect("it is seen");
    let middle = [(x + other) / 2.0, y + 1.0];
    let there = picked(&sight, Kind::Edges, middle, 5.0);
    assert_eq!(there, Some(One::Edge(edge([point, next]))));
    // With all to be seen, those behind are chosen too.
    let sight = Sight::new(mesh, view, true);
    assert_eq!(sight.within(Kind::Points, all).len(), 8);
    assert_eq!(sight.within(Kind::Faces, all).len(), 6);
}

#[test]
fn corners_move_over_the_texture_by_whole_pixels() {
    let mut editor = with(Solid::Box);
    editor
        .put_texture("gfx/wood.png", SIZE)
        .expect("they are chosen");
    editor.sizes = vec![Some(SIZE)];
    let face = choose_face(&mut editor, [0.0, 0.0, -1.0]);
    let places = |editor: &Editor| {
        let corners = editor.mesh().faces[face].corners.iter();
        corners.map(|corner| corner.place).collect::<Vec<_>>()
    };
    let before = places(&editor);
    let corner = before.iter().position(|place| *place == [32, 32]);
    let corner = corner.expect("it is on all of it");
    assert!(editor.hold_on_sheet([30.0, 31.0], 4.0));
    editor.drag_on_sheet([14.4, 15.2]);
    assert_eq!(places(&editor)[corner], [16, 16]);
    editor.drag_on_sheet([99.0, -99.0]);
    assert_eq!(places(&editor)[corner], [32, 0]);
    editor.back(false);
    assert_eq!(places(&editor), before);
    // The whole face has no room to go, until it is smaller.
    assert!(editor.hold_on_sheet([16.0, 16.0], 4.0));
    editor.drag_on_sheet([20.0, 20.0]);
    assert_eq!(places(&editor), before);
    editor.stretch(0, 128.0);
    let (picture, size) = ("gfx/wood.png", SIZE);
    editor.put_texture(picture, size).expect("it is chosen");
    assert!(editor.hold_on_sheet([8.0, 16.0], 4.0));
    editor.drag_on_sheet([13.0, 16.0]);
    let left = places(&editor).iter().map(|place| place[0]).min();
    assert_eq!(left, Some(5));
    draws(&editor);
    editor.choose(None, false);
    assert!(!editor.hold_on_sheet([8.0, 16.0], 4.0));
}

#[test]
fn faces_that_cannot_be_drawn_do_not_hide_the_others() {
    let mut editor = with(Solid::Box);
    choose_face(&mut editor, [0.0, 1.0, 0.0]);
    let flat = [[0, 0, 0], [0, 256, 0], [0, 512, 0]];
    editor.document.change(None, |draft| {
        let points = draft.add_points(&flat).expect("there is room");
        let mut face = draft.mesh().faces[0].clone();
        face.corners.truncate(3);
        for (corner, point) in face.corners.iter_mut().zip(points) {
            corner.point = point;
        }
        draft.add_faces(vec![face]).expect("there is room");
    });
    editor
        .put_texture("gfx/none.png", SIZE)
        .expect("one is chosen");
    let Look { mesh, refused, .. } = look(editor.mesh(), &[None]);
    assert_eq!(mesh.faces.len(), 6);
    assert_eq!(refused.len(), 1);
    assert_eq!(refused[0].0, 6);
    assert!(refused[0].1.contains("no area"));
}
