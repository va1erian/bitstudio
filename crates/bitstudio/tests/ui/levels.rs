//! Levels and meshes of 3D projects: new ones, those with mistakes, and where problems lead.

use crate::common::{Fixture, drive};
use bitstudio::ui::{Cmd, Msg};
use rivet_project::Template;
use rivet_space::Level;
use std::path::PathBuf;
use xui::Theme;
use xui::message::Key;

const YARD: &str = "levels/yard.level";

/// The project that the template for 3D makes.
pub fn walk(fixture: &Fixture) -> PathBuf {
    let root = fixture.folder.path().join("walk");
    let template = Template::find("walk").unwrap();
    template.create(&root, "A walk").unwrap();
    root
}

#[test]
fn a_new_level_opens_in_its_editor() {
    let fixture = Fixture::new("level-new");
    let root = walk(&fixture);
    drive(Theme::light(), fixture.config(Some(&root)), |d| {
        d.checked();
        d.send(Msg::Do(Cmd::NewLevel));
        d.send(Msg::FieldText(0, "levels/cave.level".to_owned()));
        d.send(Msg::FormButton(0));
        assert_eq!(d.state().form, None);
        assert_eq!(d.state().current.as_deref(), Some("levels/cave.level"));
    });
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
    drive(Theme::light(), fixture.config(Some(&root)), move |d| {
        d.checked();
        let told = format!("{YARD}:{line}:1: ");
        let problems = d.state().problems;
        assert!(problems[0].starts_with(&told), "{problems:?}");
        d.send(Msg::Problem(0));
        let level = |dirty| Some((YARD.to_owned(), dirty));
        assert_eq!(d.state().tabs.last().cloned(), level(false));
        d.key(Key::DELETE, true);
        assert_eq!(d.state().tabs.last().cloned(), level(true), "it was chosen");
        d.shortcut(Key::Z, true, false);
        // Whoever has it open as text sees it there.
        let files = d.state().files;
        let row = files.iter().position(|name| name == YARD).unwrap();
        d.send(Msg::TreeSelect(row));
        d.send(Msg::Do(Cmd::OpenAsText));
        d.send(Msg::Problem(0));
        assert_eq!(d.state().tabs.len(), 2, "the source and the level");
        assert_eq!(d.state().caret, Some((line, 1)));
    });
}

#[test]
fn a_level_that_cannot_be_read_opens_as_text() {
    let fixture = Fixture::new("level-broken");
    let root = walk(&fixture);
    std::fs::write(root.join(YARD), "near 5\nput nothing 0 0 0\n").unwrap();
    drive(Theme::light(), fixture.config(Some(&root)), |d| {
        d.checked();
        d.open(YARD);
        assert_eq!(d.state().current.as_deref(), Some(YARD));
        assert_eq!(d.state().caret, Some((2, 1)), "at the mistake");
    });
}

#[test]
fn a_level_opens_once_in_a_tab() {
    let fixture = Fixture::new("level-tab");
    let root = walk(&fixture);
    drive(Theme::light(), fixture.config(Some(&root)), |d| {
        d.checked();
        for _ in 0..2 {
            d.open(YARD);
            assert_eq!(d.state().form, None);
            assert_eq!(d.state().tabs.len(), 2, "the source and the level");
            assert_eq!(d.state().current.as_deref(), Some(YARD));
            d.open("src/main.rv");
        }
    });
}

#[test]
fn a_new_mesh_is_empty_and_opens_in_its_editor() {
    let fixture = Fixture::new("mesh-new");
    let root = walk(&fixture);
    std::fs::write(root.join("models/crate.mesh"), "point a 0 0\n").unwrap();
    drive(Theme::light(), fixture.config(Some(&root)), |d| {
        d.checked();
        d.send(Msg::Do(Cmd::NewMesh));
        d.send(Msg::FieldText(0, "models/tree.mesh".to_owned()));
        d.send(Msg::FormButton(0));
        assert_eq!(d.state().form, None);
        assert_eq!(d.state().current.as_deref(), Some("models/tree.mesh"));
        // One that cannot be read is put right as text.
        d.open("models/crate.mesh");
        assert_eq!(d.state().current.as_deref(), Some("models/crate.mesh"));
    });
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
