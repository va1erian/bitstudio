//! A problem in a map leads to the map, not to the code.

use crate::common::{Fixture, drive};
use bitstudio::report::State;
use bitstudio::ui::Msg;
use xui::Theme;
use xui::message::Key;

#[test]
fn a_problem_of_a_thing_opens_its_map_at_its_line() {
    let fixture = Fixture::new("map-problem");
    let root = fixture.starter();
    let main = root.join("src/main.rv");
    let code = std::fs::read_to_string(&main).unwrap() + "let BAD = map(\"maps/bad.map\");\n";
    std::fs::write(&main, code).unwrap();
    std::fs::create_dir_all(root.join("maps")).unwrap();
    std::fs::write(root.join("maps/bad.map"), "map 1 1\n.\nthing nope 1 1\n").unwrap();
    let map = root.join("maps/bad.map");
    drive(Theme::light(), fixture.config(Some(&root)), move |d| {
        d.checked();
        let problems = d.state().problems;
        let told = "maps/bad.map:3:1: there is no thing `nope`";
        assert_eq!(problems, [told]);
        d.send(Msg::Problem(0));
        d.checked();
        assert_eq!(d.state().current.as_deref(), Some("maps/bad.map"));
        // It is chosen, and the keyboard is there.
        d.key(Key::DELETE, true);
        d.shortcut(Key::S, true, false);
        assert!(!std::fs::read_to_string(&map).unwrap().contains("nope"));
        let named = |s: &State| s.problems.iter().any(|told| told.contains("nope"));
        d.until("the check", |s| !named(s));
    });
}
