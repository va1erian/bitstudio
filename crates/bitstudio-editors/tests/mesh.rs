//! The mesh editor: a model made with it from an empty file, and what else one does there.

mod common;

use std::fs;
use std::path::Path;

use bitstudio_editors::mesh::{Chosen, Kind, Solid};
use bitstudio_editors::{MeshMsg, MeshView, PanelMsg, Pointer};
use common::driver::{Driver, drive_mesh};
use common::{Scratch, write_picture};
use rivet_space::Mesh;
use xui_core::backend::Event;
use xui_core::message::{Key, Modifiers, MouseButton};

const PATH: &str = "models/house.mesh";

type Hands<'a, 'b> = Driver<'a, 'b, MeshView>;

/// A project with a picture and this mesh.
fn project(name: &str, text: &str) -> Scratch {
    let scratch = Scratch::new(name);
    fs::create_dir_all(scratch.0.join("models")).unwrap();
    fs::write(scratch.0.join(PATH), text).unwrap();
    let brick = |x: u32, y: u32| {
        let is_gap = y.is_multiple_of(8) || (x + y / 8 * 8).is_multiple_of(16);
        if is_gap {
            [90, 80, 80, 255]
        } else {
            [190, 90, 70, 255]
        }
    };
    write_picture(&scratch.0.join("gfx/brick.png"), 32, 32, brick);
    scratch
}

fn read(root: &Path) -> Mesh {
    Mesh::parse(&fs::read_to_string(root.join(PATH)).unwrap()).unwrap()
}

/// A click that chooses beside what is chosen.
fn click_too(driver: &Hands<'_, '_>, (x, y): (i32, i32)) {
    let modifiers = Modifiers {
        shift: true,
        ..Modifiers::NONE
    };
    let button = MouseButton::Left;
    driver.stage.inject(Event::MouseDown {
        x,
        y,
        button,
        modifiers,
    });
    driver.stage.inject(Event::MouseUp {
        x,
        y,
        button,
        modifiers,
    });
}

fn count(driver: &Hands<'_, '_>) -> usize {
    driver.view(|view| view.chosen().len())
}

fn problem(driver: &Hands<'_, '_>) -> String {
    driver.view(|view| view.problem())
}

/// A click on a colour, by how far to the right and down it is.
fn paint(driver: &Hands<'_, '_>, column: i32, row: i32) {
    let msg = MeshMsg::Panel(PanelMsg::Swatches(Pointer::Up));
    let middle = driver.view(|view| view.field_point(driver.stage.ui(), msg, 0));
    let (x, y) = middle.expect("it is there");
    // Twelve beside and four below each other, on 264 by 68 pixels.
    driver.click((x + (column - 6) * 22 + 11, y + (row - 2) * 17 + 8));
}

#[test]
fn a_house_is_made_from_an_empty_file() {
    let scratch = project("house", "");
    let shot = Some("mesh-made.png".to_owned());
    let saves = drive_mesh(&scratch.0, PATH, shot, |d| {
        d.send(MeshMsg::Add(Solid::Box));
        assert_eq!(count(d), 6);
        d.write(MeshMsg::Panel(PanelMsg::Long), 0, "2");
        d.send(MeshMsg::Panel(PanelMsg::Texture(1)));
        // The lid is cut from front to back, and the new edge there is the ridge.
        d.key(Key::DIGIT2, false);
        d.key(Key::F, false);
        d.click(d.at([0.0, 1.0, -0.5]));
        assert_eq!(count(d), 1);
        d.key(Key::C, false);
        assert_eq!(count(d), 4);
        d.click(d.at([0.0, 1.0, 0.0]));
        assert_eq!(count(d), 1);
        d.key(Key::UP, false);
        d.key(Key::UP, false);
        // Both slopes of the roof, which one sees from higher up.
        d.drag(MouseButton::Right, (700, 300), (700, 400));
        d.key(Key::DIGIT3, false);
        d.key(Key::ESCAPE, false);
        d.click(d.at([-0.5, 1.25, -0.1]));
        click_too(d, d.at([0.5, 1.25, -0.1]));
        assert_eq!(count(d), 2);
        d.send(MeshMsg::Panel(PanelMsg::Texture(0)));
        paint(d, 1, 2);
        assert_eq!(problem(d), "");
        d.key(Key::S, true);
        d.key(Key::ESCAPE, false);
        d.click(d.at([-0.5, 0.5, 0.5]));
    });
    assert_eq!(saves, [scratch.0.join(PATH)]);
    let mesh = read(&scratch.0);
    let flaws = mesh.flaws();
    assert!(flaws.open.is_empty() && flaws.crossing.is_empty());
    assert_eq!((mesh.points.len(), mesh.faces.len()), (12, 10));
    let high = mesh.points.iter().map(|point| point.at[1]).max();
    assert_eq!(high, Some(384));
    let roof = mesh.faces.iter().filter(|face| face.texture.is_none());
    let roof: Vec<_> = roof.collect();
    assert_eq!(roof.len(), 2);
    for face in roof {
        assert_eq!(face.corners[0].color, [0x96, 0x28, 0x23]);
        let is_low = |point: usize| mesh.points[point].at[1] < 256;
        assert!(!face.corners.iter().any(|corner| is_low(corner.point)));
    }
}

#[test]
fn a_box_around_points_chooses_those_one_sees() {
    let scratch = project("boxed", "");
    drive_mesh(&scratch.0, PATH, None, |d| {
        d.send(MeshMsg::Add(Solid::Box));
        d.key(Key::DIGIT1, false);
        d.key(Key::ESCAPE, false);
        d.key(Key::V, false);
        // Along an axis, one sees the four points of the side that figures look to.
        let (a, b) = (d.at([-0.5, 1.0, 0.5]), d.at([0.5, 0.0, 0.5]));
        let (left, right) = (a.0.min(b.0) - 30, a.0.max(b.0) + 30);
        let (top, bottom) = (a.1.min(b.1) - 30, a.1.max(b.1) + 30);
        d.drag(MouseButton::Left, (left, top), (right, bottom));
        assert_eq!(count(d), 4);
        d.send(MeshMsg::Through(true));
        d.drag(MouseButton::Left, (left, top), (right, bottom));
        assert_eq!(count(d), 8);
        // A click beside it chooses nothing.
        d.click((left, top));
        assert_eq!(count(d), 0);
    });
}

#[test]
fn a_face_is_dragged_and_the_drag_undone_at_once() {
    let scratch = project("dragged", "");
    drive_mesh(&scratch.0, PATH, None, |d| {
        d.send(MeshMsg::Add(Solid::Box));
        d.key(Key::ESCAPE, false);
        let mesh = |d: &Hands<'_, '_>| d.view(|view| view.mesh());
        let before = mesh(d);
        let top = d.at([0.0, 1.0, 0.0]);
        d.drag(MouseButton::Left, top, (top.0, top.1 - 60));
        assert_eq!(count(d), 1);
        let high = |mesh: &Mesh| mesh.points.iter().map(|point| point.at[1]).max();
        assert!(high(&mesh(d)) > Some(256));
        d.key(Key::Z, true);
        assert_eq!(mesh(d), before);
        // The other buttons move the camera and nothing else.
        d.drag(MouseButton::Right, top, (top.0 + 90, top.1 + 40));
        d.drag(MouseButton::Middle, top, (top.0 + 90, top.1 + 40));
        assert_eq!(mesh(d), before);
    });
}

#[test]
fn corners_are_dragged_over_the_texture() {
    let scratch = project("laid", "");
    drive_mesh(&scratch.0, PATH, None, |d| {
        d.send(MeshMsg::Add(Solid::Square));
        d.send(MeshMsg::Panel(PanelMsg::Texture(1)));
        let at = |pixel: [f64; 2]| {
            let point = d.view(|view| view.sheet_point(d.stage.ui(), pixel));
            point.expect("the texture is shown")
        };
        // It is painted once it is shown.
        d.stage.ui().capture().unwrap();
        d.drag(MouseButton::Left, at([32.0, 32.0]), at([16.0, 20.0]));
        let mesh = d.view(|view| view.mesh());
        let places: Vec<_> = mesh.faces[0].corners.iter().map(|c| c.place).collect();
        assert!(places.contains(&[16, 20]), "{places:?}");
        assert!(!places.contains(&[32, 32]));
        d.key(Key::ESCAPE, false);
        assert_eq!(
            d.view(|view| view.sheet_point(d.stage.ui(), [0.0; 2])),
            None
        );
    });
}

#[test]
fn what_is_wrong_is_said_and_nothing_is_lost_by_it() {
    let text = "# A sheet with a missing picture.\ntexture t gfx/none.png\npoint a 0 0 0\n\
                point b 0 1 0\npoint c 1 1 0\npoint d 0 2 0\nface a:0,0 b:0,8 c:8,8 texture=t\n\
                face a b d # no area\n";
    let scratch = project("wrong", text);
    let saves = drive_mesh(&scratch.0, PATH, None, |d| {
        assert!(problem(d).contains("gfx/none.png"), "{}", problem(d));
        d.key(Key::E, false);
        let message = d.view(|view| view.message());
        assert_eq!(message, Some("choose faces or edges to extrude".to_owned()));
        d.send(MeshMsg::ShowLine(8));
        assert_eq!(d.view(|view| view.chosen()), Chosen::Faces([1].into()));
        d.key(Key::DELETE, false);
        d.send(MeshMsg::Kind(Kind::Points));
        d.key(Key::A, true);
        assert_eq!(count(d), 3);
        d.write(MeshMsg::Panel(PanelMsg::Middle), 2, "1.5");
        d.key(Key::S, true);
    });
    assert_eq!(saves.len(), 1);
    let saved = fs::read_to_string(scratch.0.join(PATH)).unwrap();
    assert!(saved.starts_with("# A sheet with a missing picture.\ntexture t gfx/none.png\n"));
    let mesh = read(&scratch.0);
    assert_eq!((mesh.points.len(), mesh.faces.len()), (3, 1));
    assert!(mesh.points.iter().all(|point| point.at[2] == 384));
}

#[test]
fn what_another_program_writes_is_taken_up_unless_something_would_be_lost() {
    let square = "point a 0 0 0\npoint b 0 1 0\npoint c 1 1 0\nface a b c\n";
    let scratch = project("written", square);
    let path = scratch.0.join(PATH);
    let theirs = square.replace("1 1 0", "2 1 0");
    let last = theirs.clone();
    let saves = drive_mesh(&scratch.0, PATH, None, move |d| {
        let far = |d: &Hands<'_, '_>| d.view(|view| view.mesh().points[2].at[0]);
        fs::write(&path, &theirs).unwrap();
        d.send(MeshMsg::Reload);
        assert_eq!(far(d), 512);
        // What came before is no step to undo.
        d.key(Key::Z, true);
        assert_eq!(far(d), 512);
        d.key(Key::A, true);
        d.key(Key::UP, false);
        fs::write(&path, theirs.replace("2 1 0", "3 1 0")).unwrap();
        d.send(MeshMsg::Reload);
        assert_eq!(far(d), 512);
        fs::write(&path, &theirs).unwrap();
        d.key(Key::Z, true);
        d.key(Key::S, true);
        assert_eq!(d.view(|view| view.message()), Some("Saved".to_owned()));
    });
    assert_eq!(saves.len(), 1);
    assert_eq!(fs::read_to_string(scratch.0.join(PATH)).unwrap(), last);
}

#[test]
fn open_edges_and_faces_through_each_other_are_shown() {
    let scratch = project("flaws", "");
    let shot = Some("mesh-flaws.png".to_owned());
    drive_mesh(&scratch.0, PATH, shot, |d| {
        d.send(MeshMsg::Add(Solid::Cylinder));
        d.send(MeshMsg::Add(Solid::Square));
        d.write(MeshMsg::Panel(PanelMsg::Middle), 1, "0.5");
        d.write(MeshMsg::Panel(PanelMsg::Long), 0, "2");
        let told = problem(d);
        assert!(told.starts_with("4 open edges, "), "{told}");
        assert!(
            told.ends_with("pairs of faces go through each other"),
            "{told}"
        );
    });
}

#[test]
fn a_jump_to_a_face_shows_its_texture() {
    let text = "texture t gfx/brick.png\npoint a 0 0 0\npoint b 0 1 0\npoint c 1 1 0\n\
                face a:0,0 b:0,8 c:8,8 texture=t\n";
    let scratch = project("jump", text);
    drive_mesh(&scratch.0, PATH, None, |d| {
        let is_shown = || d.view(|view| view.sheet_point(d.stage.ui(), [0.0; 2]).is_some());
        assert!(!is_shown());
        d.send(MeshMsg::ShowLine(5));
        assert_eq!(count(d), 1);
        assert!(is_shown());
    });
}

#[test]
fn it_says_when_light_cannot_be_smooth() {
    // Roofs with a round ridge. All their corners count twice, as the gables are flat.
    let mut text = String::new();
    for n in 0..120 {
        for (names, end) in [("abc", "1"), ("def", "8")] {
            for (name, at) in names.chars().zip(["-1 0", "0 0.5", "1 0"]) {
                text += &format!("point {name}{n} {at} {n}.{end}\n");
            }
        }
        text += &format!("face a{n} d{n} e{n} b{n}\nface b{n} e{n} f{n} c{n}\n");
        text += &format!("face a{n} b{n} c{n}\nface f{n} e{n} d{n}\n");
    }
    let scratch = project("sharp", &text);
    drive_mesh(&scratch.0, PATH, None, |d| {
        assert!(!problem(d).contains("smooth"), "{}", problem(d));
        d.send(MeshMsg::Panel(PanelMsg::HasSmooth(true)));
        assert!(
            problem(d).starts_with("with smooth light"),
            "{}",
            problem(d)
        );
    });
}

#[test]
fn a_picture_that_was_made_smaller_is_laid_as_it_is() {
    let scratch = project("smaller", "");
    let picture = scratch.0.join("gfx/brick.png");
    drive_mesh(&scratch.0, PATH, None, move |d| {
        d.send(MeshMsg::Add(Solid::Square));
        d.send(MeshMsg::Panel(PanelMsg::Texture(1)));
        write_picture(&picture, 16, 16, |_, _| [1, 2, 3, 255]);
        d.send(MeshMsg::Panel(PanelMsg::Lay));
        assert!(!problem(d).contains("texture"), "{}", problem(d));
        let mesh = d.view(|view| view.mesh());
        let far = mesh.faces[0].corners.iter().map(|c| c.place[0]).max();
        assert_eq!(far, Some(16));
    });
}

#[test]
fn the_first_click_on_an_arrow_counts_after_one_on_the_mesh() {
    let scratch = project("arrow", "");
    drive_mesh(&scratch.0, PATH, None, |d| {
        d.send(MeshMsg::Add(Solid::Box));
        d.key(Key::ESCAPE, false);
        d.click(d.at([0.0, 1.0, 0.0]));
        assert_eq!(count(d), 1);
        let msg = MeshMsg::Panel(PanelMsg::Middle);
        let middle = d.view(|view| view.field_point(d.stage.ui(), msg, 1));
        let (x, y) = middle.expect("it is there");
        // The upper one, at the right end of the field.
        d.click((x + 27, y - 6));
        let high = d.view(|view| view.mesh().points.iter().map(|p| p.at[1]).max());
        assert_eq!(high, Some(320));
    });
}
