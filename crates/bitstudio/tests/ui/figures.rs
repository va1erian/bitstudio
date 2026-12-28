//! Figures of 3D projects: shown while they move, or as text.

use crate::common::{Fixture, drive};
use crate::levels::{asked, walk};
use bitstudio::ui::{Cmd, Msg};
use xui::Theme;

const HERO: &str = "models/hero.figure";
const TEXT: &str = "part body 0 1 0\nmove stand\npose 1\n";

#[test]
fn a_figure_is_shown_and_opens_as_text_too() {
    let fixture = Fixture::new("figure-open");
    let root = walk(&fixture);
    std::fs::write(root.join(HERO), TEXT).unwrap();
    let asked = asked(&fixture, &root, |d| {
        d.checked();
        d.open(HERO);
        assert_ne!(d.state().current.as_deref(), Some(HERO));
        d.send(Msg::Do(Cmd::OpenAsText));
        assert_eq!(d.state().current.as_deref(), Some(HERO));
    });
    assert_eq!(*asked.borrow(), [(HERO.to_owned(), None)]);
}

#[test]
fn a_figure_with_a_mistake_opens_as_text() {
    let fixture = Fixture::new("figure-broken");
    let root = walk(&fixture);
    std::fs::write(root.join(HERO), TEXT.to_owned() + "pose\n").unwrap();
    let asked = asked(&fixture, &root, |d| {
        d.checked();
        d.open(HERO);
        assert_eq!(d.state().current.as_deref(), Some(HERO));
    });
    assert_eq!(*asked.borrow(), []);
}

#[test]
fn a_figure_opens_once_in_a_window() {
    let fixture = Fixture::new("figure-window");
    let root = walk(&fixture);
    // A mesh that is not there is no mistake in the text: the window says it.
    std::fs::write(
        root.join(HERO),
        "part a models/a.mesh 0 0 0\nmove a\npose 1\n",
    )
    .unwrap();
    drive(Theme::light(), fixture.config(Some(&root)), |d| {
        d.checked();
        d.open(HERO);
        assert_eq!(d.state().form, None);
        d.open(HERO);
        assert_eq!(d.state().form.as_deref(), Some("Cannot open the file"));
    });
}
