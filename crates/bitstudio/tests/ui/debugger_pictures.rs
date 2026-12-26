//! Pictures of the Debugger panel over the guide's program, stopped where the
//! page stops it: each tab, and an error.

use crate::common::{Driver, drive, save};
use crate::debugger::{
    CATCH_ROW, ENTITY_CHEVRON, ENTITY_TAB, FIRST_TICK, SYSTEM_BOX, SYSTEM_TAB, failing, watch_tab,
};
use crate::debugger_game::*;
use xui::Theme;

/// The chevron beside `board` when the program of [`program`] is stopped where
/// points are made.
const BOARD_CHEVRON: (i32, i32) = (33, 735);

/// Takes the picture `name` in both themes, of `source` debugged with a
/// breakpoint where points are made, after `step`.
fn picture(name: &str, source: String, step: fn(&Driver)) {
    for (theme_name, theme) in [("light", Theme::light()), ("dark", Theme::dark())] {
        let (fixture, root) = project(&format!("dbg-shot-{name}-{theme_name}"), &source);
        let (image, state) = drive(theme, fixture.config(Some(&root)), move |d: &Driver| {
            d.checked();
            breakpoint(d, catch_line());
            debug(d);
            d.until("a stop", |s| s.game_status.starts_with("Stopped "));
            step(d);
        });
        assert!(state.problems.is_empty(), "{:?}", state.problems);
        save(&image, &format!("debugger-{name}-{theme_name}"));
    }
}

#[test]
fn variables() {
    picture("variables", program(), |d| {
        d.stage.click(BOARD_CHEVRON.0, BOARD_CHEVRON.1);
    });
}

#[test]
fn watches() {
    picture("watches", program(), |d| {
        for path in ["score", "#1[Pos].y", "board", "hp"] {
            watch(d, path);
        }
        wait_watch(d, "[ ] hp: there is no `hp` here");
        watch_tab(d);
        // A click, so that the tree ticks its box.
        d.stage.click(FIRST_TICK.0, FIRST_TICK.1);
    });
}

#[test]
fn entities() {
    picture("entities", hunt(), |d| {
        d.stage.click(ENTITY_TAB.0, ENTITY_TAB.1);
        d.stage.click(ENTITY_CHEVRON.0, ENTITY_CHEVRON.1);
    });
}

#[test]
fn systems() {
    picture("systems", hunt(), |d| {
        d.stage.click(SYSTEM_TAB.0, SYSTEM_TAB.1);
        d.stage.click(CATCH_ROW.0, CATCH_ROW.1);
        d.stage.click(SYSTEM_BOX.0, SYSTEM_BOX.1);
    });
}

#[test]
fn error() {
    picture("error", failing(), |d| wait_told(d, "Error at"));
}
