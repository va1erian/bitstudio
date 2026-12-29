//! Levels and meshes of 3D projects: new ones, those with mistakes, and where problems lead.

use crate::common::{Driver, Fixture, drive};
use crate::maps::{Asked, Recording};
use bitstudio::ui::{Cmd, Msg};
use rivet_project::Template;
use rivet_space::Level;
use std::path::{Path, PathBuf};
use xui::Theme;

const YARD: &str = "levels/yard.level";

/// The project that the template for 3D makes.
pub fn walk(fixture: &Fixture) -> PathBuf {
    let root = fixture.folder.path().join("walk");
    let template = Template::find("walk").unwrap();
    template.create(&root, "A walk").unwrap();
    root
}

/// Runs `script` on the project, and says what was opened in windows.
pub fn asked(fixture: &Fixture, root: &Path, script: impl FnOnce(&Driver) + 'static) -> Asked {
    let asked = Asked::default();
    let mut config = fixture.config(Some(root));
    config.editors = Box::new(Recording(asked.clone()));
    drive(Theme::light(), config, script);
    asked
}

#[test]
fn a_new_level_opens_in_its_editor() {
    let fixture = Fixture::new("level-new");
    let root = walk(&fixture);
    let asked = asked(&fixture, &root, |d| {
        d.checked();
        d.send(Msg::Do(Cmd::NewLevel));
        d.send(Msg::FieldText(0, "levels/cave.level".to_owned()));
        d.send(Msg::FormButton(0));
        assert_eq!(d.state().form, None);
    });
    assert_eq!(*asked.borrow(), [("levels/cave.level".to_owned(), None)]);
    let text = std::fs::read_to_string(root.join("levels/cave.level")).unwrap();
    assert_eq!(text, Level::begun().to_text());
}

#[test]
fn a_flat_project_has_no_levels() {
    let fixture = Fixture::new("level-flat");
    let root = fixture.starter();
    drive(Theme::light(), fixture.config(Some(&root)), |d| {
        d.checked();
        d.send(Msg::Do(Cmd::NewLevel));
        assert_eq!(d.state().form.as_deref(), Some("No level here"));
    });
}

#[test]
fn a_problem_of_a_level_leads_to_its_line() {
    let fixture = Fixture::new("level-problem");
    let root = walk(&fixture);
    let path = root.join(YARD);
    let text = std::fs::read_to_string(&path).unwrap();
    let line = text.lines().count() + 1;
    std::fs::write(&path, text + "thing nobody 0 0 0\n").unwrap();
    let asked = asked(&fixture, &root, move |d| {
        d.checked();
        let told = format!("{YARD}:{line}:1: ");
        let problems = d.state().problems;
        assert!(problems[0].starts_with(&told), "{problems:?}");
        d.send(Msg::Problem(0));
        // Whoever has it open as text sees it there.
        let files = d.state().files;
        let row = files.iter().position(|name| name == YARD).unwrap();
        d.send(Msg::TreeSelect(row));
        d.send(Msg::Do(Cmd::OpenAsText));
        d.send(Msg::Problem(0));
        assert_eq!(d.state().current.as_deref(), Some(YARD));
    });
    assert_eq!(*asked.borrow(), [(YARD.to_owned(), Some(line))]);
}

#[test]
fn a_level_that_cannot_be_read_opens_as_text() {
    let fixture = Fixture::new("level-broken");
    let root = walk(&fixture);
    std::fs::write(root.join(YARD), "near 5\nput nothing 0 0 0\n").unwrap();
    let asked = asked(&fixture, &root, |d| {
        d.checked();
        d.open(YARD);
        assert_eq!(d.state().current.as_deref(), Some(YARD));
    });
    assert_eq!(*asked.borrow(), []);
}

#[test]
fn a_level_opens_once_in_a_window() {
    let fixture = Fixture::new("level-window");
    let root = walk(&fixture);
    drive(Theme::light(), fixture.config(Some(&root)), |d| {
        d.checked();
        d.open(YARD);
        assert_eq!(d.state().form, None);
        d.open(YARD);
        assert_eq!(d.state().form.as_deref(), Some("Cannot open the file"));
    });
}

#[test]
fn a_new_mesh_is_empty_and_opens_in_its_editor() {
    let fixture = Fixture::new("mesh-new");
    let root = walk(&fixture);
    std::fs::write(root.join("models/crate.mesh"), "point a 0 0\n").unwrap();
    let asked = asked(&fixture, &root, |d| {
        d.checked();
        d.send(Msg::Do(Cmd::NewMesh));
        d.send(Msg::FieldText(0, "models/tree.mesh".to_owned()));
        d.send(Msg::FormButton(0));
        assert_eq!(d.state().form, None);
        // One that cannot be read is put right as text.
        d.open("models/crate.mesh");
        assert_eq!(d.state().current.as_deref(), Some("models/crate.mesh"));
    });
    assert_eq!(*asked.borrow(), [("models/tree.mesh".to_owned(), None)]);
    assert_eq!(std::fs::read(root.join("models/tree.mesh")).unwrap(), b"");
}

#[test]
fn a_flat_project_has_no_meshes() {
    let fixture = Fixture::new("mesh-flat");
    let root = fixture.starter();
    drive(Theme::light(), fixture.config(Some(&root)), |d| {
        d.checked();
        d.send(Msg::Do(Cmd::NewMesh));
        assert_eq!(d.state().form.as_deref(), Some("No mesh here"));
    });
}

#[test]
fn a_mesh_opens_in_a_window() {
    let fixture = Fixture::new("mesh-window");
    let root = walk(&fixture);
    drive(Theme::light(), fixture.config(Some(&root)), |d| {
        d.checked();
        d.open("models/crate.mesh");
        assert_eq!(d.state().form, None);
        d.open("models/crate.mesh");
        assert_eq!(d.state().form.as_deref(), Some("Cannot open the file"));
    });
}
