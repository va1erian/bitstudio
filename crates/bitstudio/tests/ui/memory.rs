//! The page with the sizes of the game on the consoles.

use crate::common::{Driver, Fixture, drive, save};
use bitstudio::report::State;
use bitstudio::ui::{Cmd, Msg};
use xui::Theme;

fn arrays(state: &State) -> Vec<String> {
    let rows = state.memory.iter();
    let arrays = rows.filter(|row| row[0].trim() == "Arrays and components");
    arrays.map(|row| row[1].clone()).collect()
}

#[test]
fn the_memory_page_follows_what_is_typed() {
    let fixture = Fixture::new("memory");
    let root = fixture.starter();
    let config = fixture.config(Some(&root));
    let (image, state) = drive(Theme::light(), config, |d: &Driver| {
        d.checked();
        d.until("the sizes", |s| !s.memory.is_empty());
        let before = arrays(&d.state());
        assert_eq!(before.len(), 2, "{:?}", d.state().memory);
        d.type_text("let mut more: [i32; 1024];\n");
        d.until("problems", |s| !s.problems.is_empty());
        assert_eq!(arrays(&d.state()), before, "the sizes from before stay");
        d.send(Msg::Do(Cmd::Memory));
    });
    assert!(state.memory[0][0].starts_with("Mega Drive"));
    save(&image, "memory-light");
}
