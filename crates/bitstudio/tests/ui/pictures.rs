//! Pictures in the tabs, and moved out of them and back.

use crate::common::{Driver, Fixture, drive, save};
use bitstudio::assets::AssetEditors;
use bitstudio::ui::{Cmd, Msg};
use bitstudio_editors::{Asset, OnMove};
use std::cell::RefCell;
use std::path::Path;
use std::rc::Rc;
use xui::message::Key;
use xui::{Theme, Ui};

const SHIP: &str = "gfx/ship.png";

/// The middle of the picture, in the window.
const MIDDLE: (i32, i32) = (480, 330);

/// Whether the tab of the ship is open, and if so whether it has changes.
fn ship(d: &Driver) -> Option<bool> {
    let tabs = d.state().tabs;
    tabs.iter()
        .find(|(name, _)| name == SHIP)
        .map(|(_, dirty)| *dirty)
}

/// Opens the ship in a tab and draws a dot on it.
fn draw(d: &Driver) {
    d.checked();
    d.open(SHIP);
    assert_eq!(ship(d), Some(false));
    d.stage.click(MIDDLE.0, MIDDLE.1);
    assert_eq!(ship(d), Some(true), "the dot is an unsaved change");
}

#[test]
fn a_picture_is_drawn_saved_and_closed_in_its_tab() {
    for (theme, name) in [(Theme::light(), "light"), (Theme::dark(), "dark")] {
        let fixture = Fixture::new("picture-tab");
        let root = fixture.starter();
        let file = root.join(SHIP);
        let before = std::fs::read(&file).unwrap();
        let config = fixture.config(Some(&root));
        let (image, state) = drive(theme, config, move |d| {
            draw(d);
            d.shortcut(Key::Z, true, false);
            assert_eq!(ship(d), Some(false), "undone in the picture");
            d.send(Msg::Do(Cmd::Redo));
            assert_eq!(ship(d), Some(true), "redone from the menu");
            assert_eq!(std::fs::read(&file).unwrap(), before);
            d.shortcut(Key::S, true, false);
            assert_eq!(ship(d), Some(false));
            assert_ne!(std::fs::read(&file).unwrap(), before);
            d.stage.click(MIDDLE.0 + 60, MIDDLE.1);
            // The shortcut is the IDE's: its form asks, and Escape cancels.
            d.shortcut(Key::W, true, false);
            assert_eq!(d.state().form.as_deref(), Some("Unsaved changes"));
            d.key(Key::ESCAPE, true);
            assert_eq!(ship(d), Some(true));
            d.shortcut(Key::W, true, false);
            d.send(Msg::FormButton(0));
            assert_eq!(ship(d), None, "saved and closed");
            d.open(SHIP);
        });
        assert_eq!(state.current.as_deref(), Some(SHIP));
        save(&image, &format!("studio-picture-{name}"));
    }
}

#[test]
fn the_picture_closes_its_tab_from_its_own_menu() {
    let fixture = Fixture::new("picture-quit");
    let root = fixture.starter();
    drive(Theme::light(), fixture.config(Some(&root)), |d| {
        d.checked();
        d.open(SHIP);
        d.shortcut(Key::Q, true, false);
        assert_eq!(ship(d), None);
        assert_eq!(d.state().project.as_deref(), Some("Star catcher"));
    });
}

#[test]
fn layers_that_a_file_cannot_keep_are_asked_about() {
    let fixture = Fixture::new("picture-layers");
    let root = fixture.starter();
    drive(Theme::light(), fixture.config(Some(&root)), |d| {
        draw(d);
        d.shortcut(Key::N, true, true); // Add New Layer
        d.shortcut(Key::S, true, false);
        d.shortcut(Key::W, true, false);
        assert_eq!(d.state().form.as_deref(), Some("Drop the layers?"));
        d.key(Key::ESCAPE, true);
        assert!(ship(d).is_some());
        d.send(Msg::Do(Cmd::CloseProject));
        assert_eq!(d.state().form.as_deref(), Some("Drop the layers?"));
        d.key(Key::ESCAPE, true);
        d.shortcut(Key::W, true, false);
        d.send(Msg::FormButton(0));
        assert_eq!(ship(d), None);
    });
}

#[test]
fn leaving_the_project_asks_about_the_picture() {
    let fixture = Fixture::new("picture-leave");
    let root = fixture.starter();
    let file = root.join(SHIP);
    let before = std::fs::read(&file).unwrap();
    let (_, state) = drive(Theme::light(), fixture.config(Some(&root)), move |d| {
        draw(d);
        d.send(Msg::Do(Cmd::CloseProject));
        assert_eq!(d.state().form.as_deref(), Some("Unsaved changes"));
        d.send(Msg::FormButton(0));
        assert_ne!(std::fs::read(&file).unwrap(), before, "saved on the way");
    });
    assert_eq!((state.project, state.tabs.len()), (None, 0));
}

#[test]
fn a_picture_changed_on_disk_is_asked_about_in_its_tab() {
    let fixture = Fixture::new("picture-clash");
    let root = fixture.starter();
    let file = root.join(SHIP);
    drive(Theme::light(), fixture.config(Some(&root)), move |d| {
        draw(d);
        let mut other = std::fs::read(&file).unwrap();
        other.extend(b"more");
        std::fs::write(&file, &other).unwrap();
        d.open("src/main.rv");
        d.send(Msg::Do(Cmd::SaveAll));
        assert_eq!(
            d.state().current.as_deref(),
            Some(SHIP),
            "it has a question"
        );
        assert_eq!(ship(d), Some(true));
        assert_eq!(std::fs::read(&file).unwrap(), other, "nothing overwritten");
    });
}

#[test]
fn a_renamed_or_deleted_file_does_not_leave_its_picture_behind() {
    let fixture = Fixture::new("picture-files");
    let root = fixture.starter();
    let folder = root.clone();
    drive(Theme::light(), fixture.config(Some(&root)), move |d| {
        d.checked();
        d.open(SHIP);
        for name in [SHIP, "gfx"] {
            let row = d.state().files.iter().position(|f| f == name).unwrap();
            d.send(Msg::TreeSelect(row));
            d.send(Msg::Do(Cmd::Rename));
            d.send(Msg::FieldText(0, "moved".to_owned()));
            d.send(Msg::FormButton(0));
            assert_eq!(d.state().form.as_deref(), Some("Rename"), "{name} is open");
            d.key(Key::ESCAPE, true);
        }
        let row = d.state().files.iter().position(|f| f == SHIP).unwrap();
        d.send(Msg::TreeSelect(row));
        d.send(Msg::Do(Cmd::Delete));
        d.send(Msg::FormButton(0));
        assert_eq!(ship(d), None);
        assert!(!folder.join(SHIP).exists());
    });
}

/// Keeps the pictures it should show, or refuses them.
#[derive(Clone, Default)]
pub struct Shelf {
    pub shown: Rc<RefCell<Vec<(Asset, OnMove)>>>,
    pub refuses: bool,
}

impl AssetEditors for Shelf {
    fn show(&mut self, _: &Ui<Msg>, picture: &Asset, back: OnMove) -> Result<(), String> {
        if self.refuses {
            return Err("no window".to_owned());
        }
        self.shown.borrow_mut().push((picture.clone(), back));
        Ok(())
    }

    fn show_line(&self, _: &Path, _: usize) {}

    fn close_unsaved(&mut self) -> bool {
        false
    }

    fn is_open(&self, path: &Path) -> bool {
        let shown = self.shown.borrow();
        shown.iter().any(|(picture, _)| picture.path() == path)
    }

    fn reload_assets(&mut self) {}
}

#[test]
fn a_detached_picture_comes_back_with_its_changes() {
    let fixture = Fixture::new("picture-detach");
    let root = fixture.starter();
    let file = root.join(SHIP);
    let before = std::fs::read(&file).unwrap();
    let shelf = Shelf::default();
    let shown = Rc::clone(&shelf.shown);
    let mut config = fixture.config(Some(&root));
    config.editors = Box::new(shelf);
    drive(Theme::light(), config, move |d| {
        draw(d);
        d.send(Msg::Do(Cmd::DetachTab));
        assert_eq!((ship(d), shown.borrow().len()), (None, 1));
        assert_eq!(d.state().form, None, "nothing is lost, so nothing is asked");
        d.open(SHIP);
        assert_eq!(d.state().form.as_deref(), Some("Cannot open the file"));
        d.send(Msg::FormButton(0));

        let (picture, back) = shown.borrow_mut().pop().unwrap();
        back(picture);
        d.send(Msg::Tick);
        assert_eq!(ship(d), Some(true), "still unsaved");
        d.shortcut(Key::Z, true, false);
        assert_eq!(ship(d), Some(false), "the dot can still be undone");
        d.shortcut(Key::Y, true, false);
        assert_eq!(std::fs::read(&file).unwrap(), before);
        d.shortcut(Key::S, true, false);
        assert_eq!(ship(d), Some(false));
        assert_ne!(std::fs::read(&file).unwrap(), before, "the dot is saved");
    });
}

#[test]
fn a_picture_that_cannot_be_detached_stays_in_its_tab() {
    let fixture = Fixture::new("picture-refused");
    let root = fixture.starter();
    let mut config = fixture.config(Some(&root));
    config.editors = Box::new(Shelf {
        refuses: true,
        ..Shelf::default()
    });
    drive(Theme::light(), config, |d| {
        draw(d);
        // Dragged out of the strip.
        d.send(Msg::TabPulled(1));
        assert_eq!(d.state().form.as_deref(), Some("Cannot move the editor"));
        assert_eq!(ship(d), Some(true), "with its changes");
        d.send(Msg::FormButton(0));
        // A source file stays where it is.
        d.send(Msg::TabPulled(0));
        assert_eq!(d.state().tabs.len(), 2);
    });
}

#[test]
fn a_detached_picture_gets_a_real_window() {
    let fixture = Fixture::new("picture-window");
    let root = fixture.starter();
    drive(Theme::light(), fixture.config(Some(&root)), |d| {
        draw(d);
        d.send(Msg::Do(Cmd::DetachTab));
        assert_eq!(ship(d), None);
        d.send(Msg::Do(Cmd::CloseProject));
        assert!(
            d.state().project.is_some(),
            "the window has changes to ask about"
        );
    });
}
