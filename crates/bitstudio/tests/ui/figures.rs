//! Figures of 3D projects: shown while they move, or as text.

use crate::common::{Fixture, drive};
use crate::levels::walk;
use bitstudio::ui::{Cmd, Msg};
use xui::Theme;

const HERO: &str = "models/hero.figure";
const TEXT: &str = "part body 0 1 0\nmove stand\npose 1\n";

#[test]
fn a_figure_is_shown_and_opens_as_text_too() {
    let fixture = Fixture::new("figure-open");
    let root = walk(&fixture);
    std::fs::write(root.join(HERO), TEXT).unwrap();
    drive(Theme::light(), fixture.config(Some(&root)), |d| {
        d.checked();
        for as_text in [false, true, false] {
            if as_text {
                d.send(Msg::Do(Cmd::OpenAsText));
            } else {
                d.open(HERO);
            }
            assert_eq!(d.state().current.as_deref(), Some(HERO));
            assert_eq!(d.state().caret.is_some(), as_text);
            assert_eq!(d.state().tabs.len(), 2, "one tab for it");
        }
    });
}

#[test]
fn a_figure_with_a_mistake_opens_as_text() {
    let fixture = Fixture::new("figure-broken");
    let root = walk(&fixture);
    std::fs::write(root.join(HERO), TEXT.to_owned() + "pose\n").unwrap();
    drive(Theme::light(), fixture.config(Some(&root)), |d| {
        d.checked();
        d.open(HERO);
        assert_eq!(d.state().current.as_deref(), Some(HERO));
        assert!(d.state().caret.is_some(), "as text");
    });
}

#[test]
fn a_figure_of_a_missing_mesh_is_shown_and_says_so() {
    let fixture = Fixture::new("figure-mesh");
    let root = walk(&fixture);
    // That is no mistake in the text: the tab says it.
    let text = "part a models/a.mesh 0 0 0\nmove a\npose 1\n";
    std::fs::write(root.join(HERO), text).unwrap();
    drive(Theme::light(), fixture.config(Some(&root)), |d| {
        d.checked();
        for _ in 0..2 {
            d.open(HERO);
            assert_eq!(d.state().form, None);
            assert_eq!(d.state().tabs.len(), 2, "the source and the figure");
        }
        assert_eq!(d.state().caret, None, "not as text");
    });
}
