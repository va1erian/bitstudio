//! A problem in a map leads to the map, not to the code.

use crate::common::{Fixture, drive};
use bitstudio::assets::{AssetEditors, AssetFile};
use bitstudio::ui::Msg;
use bitstudio_editors::{OnMove, Picture};
use std::cell::RefCell;
use std::path::Path;
use std::rc::Rc;
use xui::{Theme, Ui};

/// What was asked to be opened: the file and the line in it.
pub type Asked = Rc<RefCell<Vec<(String, Option<usize>)>>>;

pub struct Recording(pub Asked);

impl AssetEditors for Recording {
    fn show_picture(&mut self, _: &Ui<Msg>, _: &Picture, _: OnMove) -> Result<(), String> {
        Ok(())
    }

    fn open_window(&mut self, _: &Ui<Msg>, file: AssetFile) -> Result<(), String> {
        self.0.borrow_mut().push((file.name, file.line));
        Ok(())
    }

    fn close_unsaved(&mut self) -> bool {
        false
    }

    fn is_open(&self, _: &Path) -> bool {
        false
    }

    fn reload_assets(&mut self) {}
}

#[test]
fn a_problem_of_a_thing_opens_its_map_at_its_line() {
    let fixture = Fixture::new("map-problem");
    let root = fixture.starter();
    let main = root.join("src/main.rv");
    let code = std::fs::read_to_string(&main).unwrap() + "let BAD = map(\"maps/bad.map\");\n";
    std::fs::write(&main, code).unwrap();
    std::fs::create_dir_all(root.join("maps")).unwrap();
    std::fs::write(root.join("maps/bad.map"), "map 1 1\n.\nthing nope 1 1\n").unwrap();
    let asked = Asked::default();
    let mut config = fixture.config(Some(&root));
    config.editors = Box::new(Recording(asked.clone()));
    drive(Theme::light(), config, |d| {
        d.checked();
        let problems = d.state().problems;
        let told = "maps/bad.map:3:1: there is no thing `nope`";
        assert_eq!(problems, [told]);
        d.send(Msg::Problem(0));
        d.checked();
    });
    assert_eq!(*asked.borrow(), [("maps/bad.map".to_owned(), Some(3))]);
}
