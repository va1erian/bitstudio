//! The other ways into a project, and leaving with an editor open.

use crate::common::{Driver, Fixture, drive};
use bitstudio::assets::{AssetEditors, AssetFile};
use bitstudio::ui::{Cmd, Msg};
use bitstudio_editors::{OnMove, Picture};
use std::cell::Cell;
use std::path::Path;
use std::rc::Rc;
use xui::{Theme, Ui};

#[test]
fn the_manifest_picked_in_the_open_dialog_opens_its_project() {
    let fixture = Fixture::new("open-manifest");
    let manifest = fixture.starter().join("rivet.toml");
    let (_, state) = drive(Theme::light(), fixture.config(None), |d: &Driver| {
        d.send(Msg::Open(manifest));
        d.checked();
    });
    assert_eq!(state.project.as_deref(), Some("Star catcher"));
}

#[test]
fn recent_projects_open_and_a_vanished_one_is_reported() {
    let fixture = Fixture::new("recent");
    let root = fixture.starter();
    let mut settings = fixture.store().load().0;
    settings.remember(&root);
    settings.remember(Path::new("Z:/nowhere/at-all"));
    fixture.store().save(&settings).unwrap();
    let (_, state) = drive(Theme::light(), fixture.config(None), |d: &Driver| {
        d.send(Msg::OpenRecent(0));
        assert_eq!(d.state().form.as_deref(), Some("Cannot open the project"));
        d.send(Msg::FormButton(0));
        d.send(Msg::OpenRecent(9));
        d.send(Msg::OpenRecent(1));
        d.checked();
    });
    assert_eq!(state.project.as_deref(), Some("Star catcher"));
}

/// Editors that hold unsaved changes until they are asked to close.
struct Holding(Rc<Cell<u32>>);

impl AssetEditors for Holding {
    fn show_picture(&mut self, _: &Ui<Msg>, _: &Picture, _: OnMove) -> Result<(), String> {
        Ok(())
    }

    fn open_window(&mut self, _ui: &Ui<Msg>, _file: AssetFile) -> Result<(), String> {
        Ok(())
    }

    fn close_unsaved(&mut self) -> bool {
        self.0.set(self.0.get() + 1);
        self.0.get() == 1
    }

    fn is_open(&self, _path: &Path) -> bool {
        false
    }

    fn reload_assets(&mut self) {}
}

#[test]
fn an_editor_with_unsaved_changes_holds_the_project_open() {
    let fixture = Fixture::new("holding");
    let root = fixture.starter();
    let asked = Rc::new(Cell::new(0));
    let mut config = fixture.config(Some(&root));
    config.editors = Box::new(Holding(asked.clone()));
    // Opening the project is the first question.
    asked.set(1);
    drive(Theme::light(), config, move |d: &Driver| {
        d.checked();
        asked.set(0);
        d.send(Msg::Do(Cmd::CloseProject));
        assert_eq!(d.state().project.as_deref(), Some("Star catcher"));
        d.send(Msg::Do(Cmd::CloseProject));
        assert_eq!(d.state().project, None);
    });
}

#[test]
fn a_map_opens_once_in_a_window_and_a_picture_once_in_a_tab() {
    let fixture = Fixture::new("editors");
    let root = fixture.starter();
    std::fs::create_dir_all(root.join("maps")).unwrap();
    std::fs::write(root.join("maps/one.map"), "map 2 2\n. .\n. .\n").unwrap();
    std::fs::write(root.join("gfx/broken.png"), "not a picture").unwrap();
    let config = fixture.config(Some(&root));
    drive(Theme::light(), config, |d: &Driver| {
        d.checked();
        let open = |name: &str| {
            d.open(name);
            d.state().form
        };
        assert_eq!(open("maps/one.map"), None);
        let again = open("maps/one.map");
        assert_eq!(again.as_deref(), Some("Cannot open the file"));
        d.send(Msg::FormButton(0));
        for _ in 0..2 {
            assert_eq!(open("gfx/ship.png"), None);
            assert_eq!(d.state().tabs.len(), 2, "the source and the picture");
            assert_eq!(d.state().current.as_deref(), Some("gfx/ship.png"));
            d.send(Msg::TreeActivate(0));
            d.open("src/main.rv");
        }
        assert!(open("gfx/broken.png").is_some());
        d.send(Msg::FormButton(0));
        assert_eq!(d.state().tabs.len(), 2, "nothing is left of it");
        d.send(Msg::Do(Cmd::CloseProject));
        assert_eq!(d.state().project, None, "nothing was changed");
    });
}
