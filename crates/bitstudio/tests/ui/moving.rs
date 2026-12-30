//! Maps, levels, meshes and figures in the tabs, and moved out of them and back.

use crate::common::{Driver, Fixture, drive, save};
use crate::levels::walk;
use crate::pictures::Shelf;
use bitstudio::ui::{Cmd, Msg};
use std::path::Path;
use std::rc::Rc;
use xui::Theme;
use xui::message::Key;

const MAP: &str = "maps/one.map";
const LEVEL: &str = "levels/yard.level";
const MESH: &str = "models/square.mesh";
const FIGURE: &str = "models/hero.figure";

/// A 3D project with a map too, and with a mesh and a figure that are right.
fn project(fixture: &Fixture) -> std::path::PathBuf {
    let root = walk(fixture);
    std::fs::create_dir_all(root.join("maps")).unwrap();
    std::fs::write(root.join(MAP), "map 2 2\n. .\n. .\n").unwrap();
    let square = "point a 0 0 0\npoint b 0 1 0\npoint c 1 1 0\npoint d 1 0 0\n\
                  face a b c d #ff0000\n";
    std::fs::write(root.join(MESH), square).unwrap();
    let hero = format!("part a {MESH} 0 0 0\nmove a\npose 1\n");
    std::fs::write(root.join(FIGURE), hero).unwrap();
    root
}

/// Whether the tab of the file is open, and if so whether it has changes.
fn tab(d: &Driver, name: &str) -> Option<bool> {
    let tabs = d.state().tabs;
    let tab = tabs.iter().find(|(tab, _)| tab == name);
    tab.map(|(_, dirty)| *dirty)
}

/// The place in the list of the problem on that line.
fn problem_at(d: &Driver, name: &str, line: usize) -> usize {
    let place = format!("{name}:{line}:");
    let problems = d.state().problems;
    let found = problems.iter().position(|told| told.starts_with(&place));
    found.unwrap_or_else(|| panic!("nothing at {place} {problems:?}"))
}

fn saved(root: &Path, name: &str) -> String {
    std::fs::read_to_string(root.join(name)).unwrap()
}

#[test]
fn each_editor_is_a_tab() {
    for (theme, shade) in [(Theme::light(), "light"), (Theme::dark(), "dark")] {
        for (name, kind) in [
            (MAP, "map"),
            (LEVEL, "level"),
            (MESH, "mesh"),
            (FIGURE, "figure"),
        ] {
            let fixture = Fixture::new("asset-tab");
            let root = project(&fixture);
            let config = fixture.config(Some(&root));
            let (image, state) = drive(theme, config, |d| {
                d.checked();
                d.open(name);
                assert_eq!(tab(d, name), Some(false));
            });
            assert_eq!(state.current.as_deref(), Some(name));
            save(&image, &format!("studio-{kind}-{shade}"));
        }
    }
}

#[test]
fn an_editor_comes_back_from_a_window_with_its_changes() {
    for name in [LEVEL, MESH] {
        let fixture = Fixture::new("asset-detach");
        let root = project(&fixture);
        let is_level = name == LEVEL;
        // In a level, a mistake is what one can choose from here.
        let wrong = if is_level { "thing nope 0 0 0\n" } else { "" };
        let before = saved(&root, name) + wrong;
        std::fs::write(root.join(name), &before).unwrap();
        let line = before.lines().count();
        let shelf = Shelf::default();
        let shown = Rc::clone(&shelf.shown);
        let mut config = fixture.config(Some(&root));
        config.editors = Box::new(shelf);
        drive(Theme::light(), config, move |d| {
            d.checked();
            if is_level {
                d.send(Msg::Problem(problem_at(d, name, line)));
            } else {
                d.open(name);
                d.send(Msg::Do(Cmd::SelectAll));
            }
            d.key(Key::DELETE, true);
            assert_eq!(tab(d, name), Some(true));
            d.send(Msg::Do(Cmd::DetachTab));
            assert_eq!((tab(d, name), shown.borrow().len()), (None, 1));
            assert_eq!(d.state().form, None, "nothing is lost, so nothing is asked");

            let (asset, back) = shown.borrow_mut().pop().unwrap();
            back(asset);
            d.send(Msg::Tick);
            assert_eq!(tab(d, name), Some(true), "still unsaved");
            d.shortcut(Key::Z, true, false);
            assert_eq!(tab(d, name), Some(false), "it can still be undone");
            d.shortcut(Key::Y, true, false);
            assert_eq!(saved(&root, name), before);
            d.shortcut(Key::S, true, false);
            assert_eq!(tab(d, name), Some(false));
            assert_ne!(saved(&root, name), before);
        });
    }
}

#[test]
fn a_file_in_a_window_can_be_a_text_too() {
    let fixture = Fixture::new("asset-both");
    let root = project(&fixture);
    let shelf = Shelf::default();
    let shown = Rc::clone(&shelf.shown);
    let mut config = fixture.config(Some(&root));
    config.editors = Box::new(shelf);
    drive(Theme::light(), config, move |d| {
        d.checked();
        d.open(FIGURE);
        d.send(Msg::Do(Cmd::DetachTab));
        assert_eq!(tab(d, FIGURE), None);
        d.send(Msg::Do(Cmd::OpenAsText));
        assert_eq!(d.state().caret, Some((1, 1)));
        let (asset, back) = shown.borrow_mut().pop().unwrap();
        back(asset);
        d.send(Msg::Tick);
        assert_eq!(d.state().tabs.len(), 3, "both are to be seen");
        assert_eq!(d.state().caret, None, "the figure is");
        for _ in 0..2 {
            d.send(Msg::Do(Cmd::OpenAsText));
            assert_eq!(d.state().caret, Some((1, 1)));
            assert_eq!(d.state().tabs.len(), 3, "no other text");
        }
    });
}

#[test]
fn of_two_tabs_of_a_file_the_asked_one_closes() {
    for (button, saves) in [(0, true), (1, false)] {
        let fixture = Fixture::new("asset-two-tabs");
        let root = project(&fixture);
        let before = saved(&root, MESH);
        let shelf = Shelf::default();
        let shown = Rc::clone(&shelf.shown);
        let mut config = fixture.config(Some(&root));
        config.editors = Box::new(shelf);
        drive(Theme::light(), config, move |d| {
            d.checked();
            d.open(MESH);
            d.send(Msg::Do(Cmd::SelectAll));
            d.key(Key::DELETE, true);
            d.send(Msg::Do(Cmd::DetachTab));
            d.send(Msg::Do(Cmd::OpenAsText));
            d.type_text("#");
            let (asset, back) = shown.borrow_mut().pop().unwrap();
            back(asset);
            d.send(Msg::Tick);
            assert_eq!(d.state().tabs.len(), 3, "the source, the text and the mesh");

            d.send(Msg::Do(Cmd::CloseTab));
            assert_eq!(d.state().form.as_deref(), Some("Unsaved changes"));
            d.send(Msg::FormButton(button));
            assert_eq!(d.state().form, None);
            assert_eq!(d.state().tabs.len(), 2);
            assert_eq!(tab(d, MESH), Some(true), "the text is still there, unsaved");
            assert_eq!(d.state().caret, Some((1, 2)));
            assert_eq!(saved(&root, MESH) != before, saves);
        });
    }
}

#[test]
fn unsaved_changes_stay_when_the_other_editor_is_asked_for() {
    let fixture = Fixture::new("asset-unsaved");
    let root = project(&fixture);
    drive(Theme::light(), fixture.config(Some(&root)), |d| {
        d.checked();
        d.open(MESH);
        d.send(Msg::Do(Cmd::SelectAll));
        d.key(Key::DELETE, true);
        d.send(Msg::Do(Cmd::OpenAsText));
        assert_eq!(d.state().caret, None, "still the mesh");
        assert_eq!(tab(d, MESH), Some(true));
        d.shortcut(Key::Z, true, false);
        d.send(Msg::Do(Cmd::OpenAsText));
        d.type_text("#");
        assert_eq!(tab(d, MESH), Some(true));
        d.open(MESH);
        assert_eq!(d.state().caret, Some((1, 2)), "still the text");
        assert_eq!(d.state().tabs.len(), 2);
    });
}

#[test]
fn a_map_in_a_tab_shows_a_picture_that_was_drawn_anew() {
    let shown = |drawn: bool| {
        let fixture = Fixture::new("asset-reload");
        let root = project(&fixture);
        let map = "map 2 2\n# tiles gfx/crate.png\n0 1\n2 3\n";
        std::fs::write(root.join(MAP), map).unwrap();
        let (image, _) = drive(Theme::light(), fixture.config(Some(&root)), move |d| {
            d.checked();
            d.open(MAP);
            std::fs::copy(root.join("gfx/grass.png"), root.join("gfx/crate.png")).unwrap();
            if drawn {
                d.send(Msg::AssetSaved);
                d.checked();
            }
        });
        // The tab, without the line below that names the folder.
        let row = |y| (215..775).map(move |x| (x, y));
        let places = (100..650).flat_map(row);
        places.map(|(x, y)| image.pixel(x, y)).collect::<Vec<_>>()
    };
    assert!(shown(true) != shown(false));
}

#[test]
fn a_number_that_is_being_typed_is_not_lost_with_the_tab() {
    let fixture = Fixture::new("asset-typing");
    let root = project(&fixture);
    drive(Theme::light(), fixture.config(Some(&root)), |d| {
        d.checked();
        d.open(MESH);
        d.send(Msg::Do(Cmd::SelectAll));
        // The first number of where it is.
        d.stage.click(255, 325);
        d.type_text("5");
        assert_eq!(tab(d, MESH), Some(false), "not a change yet");
        d.send(Msg::Do(Cmd::CloseTab));
        assert_eq!(d.state().form.as_deref(), Some("Unsaved changes"));
        assert_eq!(tab(d, MESH), Some(true));
    });
}
