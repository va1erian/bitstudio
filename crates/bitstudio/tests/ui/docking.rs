//! Tabs and panels, handled with the mouse.

use crate::common::{Driver, Fixture, drive, drive_in, save};
use bitstudio::model::panels::Panels;
use bitstudio::ui::{Cmd, Msg};
use xui::backend::Event;
use xui::message::{Modifiers, MouseButton};
use xui::xui_canvas::snapshot::Snapshot;
use xui::{Dip, Theme};

/// Where the first tab's title and the explorer's title are in the window.
const FIRST_TAB: (i32, i32) = (247, 85);
const EXPLORER_TITLE: (i32, i32) = (90, 82);
/// The cross in the explorer's title.
const EXPLORER_CLOSE: (i32, i32) = (197, 82);

fn press(d: &Driver, (x, y): (i32, i32), button: MouseButton) {
    let modifiers = Modifiers::NONE;
    d.stage.inject(Event::MouseDown {
        x,
        y,
        button,
        modifiers,
    });
}

fn release(d: &Driver, (x, y): (i32, i32), button: MouseButton) {
    let modifiers = Modifiers::NONE;
    d.stage.inject(Event::MouseUp {
        x,
        y,
        button,
        modifiers,
    });
}

fn middle_click(d: &Driver, at: (i32, i32)) {
    press(d, at, MouseButton::Middle);
    release(d, at, MouseButton::Middle);
}

fn drag(d: &Driver, from: (i32, i32), to: (i32, i32)) {
    press(d, from, MouseButton::Left);
    for step in 1..=8 {
        let between = |a: i32, b: i32| a + (b - a) * step / 8;
        d.stage.hover(between(from.0, to.0), between(from.1, to.1));
    }
    release(d, to, MouseButton::Left);
}

#[test]
fn a_middle_click_closes_the_tab_under_it() {
    let fixture = Fixture::new("middle");
    let root = fixture.starter();
    std::fs::write(root.join("a.txt"), "a").unwrap();
    std::fs::write(root.join("b.txt"), "b").unwrap();
    drive(Theme::light(), fixture.config(Some(&root)), |d: &Driver| {
        d.checked();
        d.send(Msg::Do(Cmd::CloseTab));
        d.open("a.txt");
        d.open("b.txt");
        middle_click(d, FIRST_TAB);
        assert_eq!(d.state().tabs, [("b.txt".to_owned(), false)]);
        assert_eq!(d.state().current.as_deref(), Some("b.txt"));
        middle_click(d, FIRST_TAB);
        assert!(d.state().tabs.is_empty());
        middle_click(d, FIRST_TAB);
    });
}

#[test]
fn a_middle_click_on_unsaved_changes_shows_them_and_asks() {
    let fixture = Fixture::new("middle-unsaved");
    let root = fixture.starter();
    std::fs::write(root.join("a.txt"), "a").unwrap();
    drive(Theme::light(), fixture.config(Some(&root)), |d: &Driver| {
        d.checked();
        d.type_text("x");
        d.open("a.txt");
        middle_click(d, FIRST_TAB);
        assert_eq!(d.state().form.as_deref(), Some("Unsaved changes"));
        assert_eq!(d.state().current.as_deref(), Some("src/main.rv"));
        middle_click(d, FIRST_TAB);
        d.send(Msg::FormButton(2));
        assert_eq!(d.state().tabs.len(), 2, "kept");
        middle_click(d, FIRST_TAB);
        d.send(Msg::FormButton(1));
        assert_eq!(d.state().tabs, [("a.txt".to_owned(), false)]);
    });
}

fn panels(fixture: &Fixture) -> Option<Panels> {
    fixture.store().load().0.panels
}

#[test]
fn panels_close_open_and_are_remembered() {
    let fixture = Fixture::new("panels");
    let root = fixture.starter();
    let config = fixture.config(Some(&root));
    let (_, state) = drive(Theme::light(), config, |d: &Driver| {
        d.checked();
        assert_eq!(d.state().panels, ["explorer", "game"]);
        d.stage.click(EXPLORER_CLOSE.0, EXPLORER_CLOSE.1);
        assert_eq!(d.state().panels, ["game"]);
        d.send(Msg::Do(Cmd::ShowGame));
        assert!(d.state().panels.is_empty());
        d.type_text("x");
        assert!(d.state().tabs[0].1, "the editor has the keyboard");
        d.send(Msg::Do(Cmd::Undo));
        d.send(Msg::Do(Cmd::Run));
        d.until("the game", |s| s.frames.is_some());
    });
    assert_eq!(state.panels, ["game"], "a game shows itself");
    let (_, state) = drive(Theme::light(), fixture.config(Some(&root)), |d: &Driver| {
        assert_eq!(d.state().panels, ["game"], "as it was left");
        d.send(Msg::Do(Cmd::ResetPanels));
    });
    assert_eq!(state.panels, ["explorer", "game"]);
    assert_eq!(panels(&fixture), None);
}

#[test]
fn a_panel_dragged_to_the_middle_floats_under_an_open_form() {
    for (name, theme) in [("light", Theme::light()), ("dark", Theme::dark())] {
        let fixture = Fixture::new("float");
        let root = fixture.starter();
        let config = fixture.config(Some(&root));
        let (image, _) = drive(theme, config, |d: &Driver| {
            d.checked();
            drag(d, EXPLORER_TITLE, (520, 330));
            d.type_text("x");
            assert!(d.state().tabs[0].1, "the editor has the keyboard again");
        });
        save(&image, &format!("panel-floating-{name}"));
        let kept = panels(&fixture).expect("the arrangement is kept");
        let explorer = kept.places.iter().find(|p| p.key == "explorer").unwrap();
        assert!(explorer.floating && explorer.open, "{kept:?}");
        let config = fixture.config(Some(&root));
        let (image, _) = drive(theme, config, |d: &Driver| {
            d.send(Msg::Do(Cmd::ProjectSettings));
            d.checked();
            d.type_text("y");
            assert!(!d.state().tabs[0].1, "the form keeps the keys");
        });
        save(&image, &format!("panel-under-form-{name}"));
    }
}

#[test]
fn a_nonsense_arrangement_is_no_problem() {
    let fixture = Fixture::new("nonsense");
    let root = fixture.starter();
    let path = fixture.folder.path().join("settings.toml");
    let place = "open = true\nfloating = true\nside = \"left\"\nlength = \"fit\"";
    let text = format!(
        "sound = false\n[panels]\nleft = -5.0\nright = nan\n\
         [[panels.places]]\nkey = \"nobody\"\n{place}\nfloat = [1.0, 1.0, 1.0, 1.0]\n\
         [[panels.places]]\nkey = \"explorer\"\n{place}\nfloat = [9e9, nan, -3.0, inf]\n"
    );
    std::fs::write(path, text).unwrap();
    let (_, state) = drive(Theme::light(), fixture.config(Some(&root)), |d: &Driver| {
        d.checked();
    });
    assert!(state.panels.contains(&"explorer".to_owned()));
}

#[test]
fn the_editors_get_what_a_large_window_has_to_spare() {
    // A 4K display at 125 %, and a small laptop.
    for (name, width, height, dpi) in [("4k", 3072.0, 1728.0, 120), ("laptop", 1280.0, 720.0, 96)] {
        let fixture = Fixture::new("large");
        let root = fixture.starter();
        let snapshot = Snapshot::new(Dip(width), Dip(height));
        let snapshot = snapshot.theme(Theme::dark()).dpi(dpi);
        let config = fixture.config(Some(&root));
        let (image, state) = drive_in(snapshot, config, |d: &Driver| d.checked());
        save(&image, &format!("window-{name}"));
        // The menu, the toolbar, the status bar and the part below take the rest.
        let rest = height - state.editors_height;
        assert!((290.0..310.0).contains(&rest), "{name}: {rest}");
    }
}

#[test]
fn the_part_under_the_editors_can_be_made_lower_and_is_reset() {
    let fixture = Fixture::new("bottom");
    let root = fixture.starter();
    drive(Theme::light(), fixture.config(Some(&root)), |d: &Driver| {
        d.checked();
        let first = d.state().editors_height;
        // The menu and the toolbar are 70 high, and the divider is 5.
        let divider = |height: f32| (500, 72 + height as i32);
        drag(d, divider(first), (500, 890));
        let low = d.state().editors_height;
        // From 200 with the divider to the least, 80 without it.
        assert_eq!(low, first + 115.0);
        drag(d, divider(low), divider(300.0));
        assert_eq!(d.state().editors_height, 300.0);
        d.send(Msg::Do(Cmd::ResetPanels));
        assert_eq!(d.state().editors_height, first);
    });
}
