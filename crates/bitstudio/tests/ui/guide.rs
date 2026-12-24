//! Reading the guide.

use crate::common::{Driver, Fixture, drive, save};
use bitstudio::model::guide::{SECTIONS, pages};
use bitstudio::ui::{Cmd, GuideMsg, Msg};
use xui::Theme;
use xui::message::Key;

fn page(d: &Driver) -> Option<String> {
    d.state().guide
}

fn follow(d: &Driver, link: &str) {
    d.send(Msg::Guide(GuideMsg::Link(link.to_owned())));
}

#[test]
fn the_guide_opens_without_a_project_and_leads_through_its_pages() {
    let fixture = Fixture::new("guide-start");
    let (_, state) = drive(Theme::light(), fixture.config(None), |d: &Driver| {
        assert_eq!(page(d), None);
        d.key(Key::F1, true);
        assert_eq!(page(d).as_deref(), Some("Welcome"));
        follow(d, "../cookbook/index.md");
        follow(d, "platformer.md");
        assert_eq!(page(d).as_deref(), Some("Walls and jumping"));
        follow(d, "../language.md#the-screen");
        assert_eq!(page(d).as_deref(), Some("The Rivet language"));
        d.send(Msg::Guide(GuideMsg::Back));
        assert_eq!(page(d).as_deref(), Some("Walls and jumping"));
        // Closing and opening it again returns to the page.
        d.send(Msg::Do(Cmd::CloseTab));
        assert_eq!((page(d), d.state().tabs.len()), (None, 0));
        d.key(Key::F1, true);
        assert_eq!(page(d).as_deref(), Some("Walls and jumping"));
        for _ in 0..5 {
            d.send(Msg::Guide(GuideMsg::Back));
        }
        assert_eq!(page(d).as_deref(), Some("Welcome"));
        // Row 0 is the heading of the first section, row 2 its second page.
        d.send(Msg::Guide(GuideMsg::Row(2)));
        d.send(Msg::Guide(GuideMsg::Row(0)));
        d.send(Msg::Guide(GuideMsg::Row(999)));
    });
    assert_eq!(state.guide.as_deref(), Some(SECTIONS[0].pages[1].title));
    assert_eq!(state.project, None);
}

#[test]
fn the_guide_is_a_tab_beside_the_files() {
    let fixture = Fixture::new("guide-tab");
    let root = fixture.starter();
    let clipboard = fixture.clipboard.clone();
    let config = fixture.config(Some(&root));
    let (_, state) = drive(Theme::light(), config, move |d: &Driver| {
        d.checked();
        d.type_text("x");
        d.key(Key::F1, true);
        d.key(Key::F1, true);
        assert_eq!(d.state().tabs.len(), 2, "one guide is enough");
        // Nothing here can be changed or saved, and nothing breaks.
        d.type_text("abc");
        for command in [Cmd::Save, Cmd::SaveAll, Cmd::Paste, Cmd::Undo] {
            d.send(Msg::Do(command));
        }
        for command in [Cmd::Cut, Cmd::SwitchFace, Cmd::FindNext] {
            d.send(Msg::Do(command));
        }
        assert_eq!(d.state().form, None);
        assert_eq!(clipboard.borrow().as_str(), "");
        d.shortcut(Key::A, true, false);
        d.shortcut(Key::C, true, false);
        let copied = d.stage.ui().clipboard_text().unwrap_or_default();
        assert!(copied.contains("Welcome to Rivet"), "{copied:?}");
        follow(d, "ide.md");
        d.send(Msg::Do(Cmd::SelectAll));
        d.send(Msg::Do(Cmd::Copy));
        let copied = d.stage.ui().clipboard_text().unwrap_or_default();
        assert!(copied.contains("Working in BitStudio"), "{copied:?}");
        d.send(Msg::Do(Cmd::CloseProject));
    });
    assert_eq!(state.project, None);
    assert!(state.tabs.is_empty());
}

#[test]
fn pictures_of_the_guide() {
    for (name, theme) in [("light", Theme::light()), ("dark", Theme::dark())] {
        let fixture = Fixture::new("shot-guide");
        let root = fixture.starter();
        for (shot, link) in [
            ("index", "index.md"),
            ("recipe", "../cookbook/platformer.md"),
        ] {
            let config = fixture.config(Some(&root));
            let (image, _) = drive(theme, config, move |d: &Driver| {
                d.checked();
                d.send(Msg::Do(Cmd::Guide));
                follow(d, link);
            });
            save(&image, &format!("ide-guide-{shot}-{name}"));
        }
    }
}

#[test]
fn every_page_can_be_shown() {
    let fixture = Fixture::new("guide-pages");
    drive(Theme::light(), fixture.config(None), |d: &Driver| {
        d.send(Msg::Do(Cmd::Guide));
        for wanted in pages() {
            // From the top of the repository, whatever page is shown now.
            let from = d.state().guide.unwrap();
            let now = pages().find(|p| p.title == from).unwrap();
            let up = "../".repeat(now.path.matches('/').count());
            follow(d, &format!("{up}{}", wanted.path));
            assert_eq!(page(d).as_deref(), Some(wanted.title));
        }
    });
}

#[test]
fn a_picture_of_the_guide_without_a_project() {
    let fixture = Fixture::new("shot-guide-start");
    let (image, _) = drive(Theme::light(), fixture.config(None), |d: &Driver| {
        d.send(Msg::Do(Cmd::Guide));
    });
    save(&image, "ide-guide-start-light");
}
