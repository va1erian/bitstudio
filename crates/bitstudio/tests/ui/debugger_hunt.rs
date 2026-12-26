//! The hunt of `docs/guide/debugging.md`, step by step, with the program the
//! page prints and the values it quotes.

use crate::common::Driver;
use crate::debugger::{ENTITY_CHEVRON, ENTITY_TAB, WATCH_INPUT, watch_tab};
use crate::debugger_game::*;
use bitstudio::ui::Cmd;
use xui::backend::Event;
use xui::message::{Key, Modifiers};

/// The gutter of the editor, before and after the Debugger panel opened.
const GUTTER: i32 = 222;
const GUTTER_BESIDE_DEBUGGER: i32 = 362;

/// The chevron beside the first entity.
const FIRST_CHEVRON: (i32, i32) = (17, 517);

/// Clicks the gutter beside `line`, wherever the editor has scrolled to: a
/// first click tells where the lines are, and is undone.
fn click_gutter(d: &Driver, x: i32, line: usize) {
    let y = 300;
    let before = d.state().breakpoints;
    d.stage.click(x, y);
    let after = d.state().breakpoints;
    let changed = before.iter().chain(&after);
    let mut changed = changed.filter(|b| before.contains(b) != after.contains(b));
    let hit = changed.next().expect("a click in the gutter");
    let hit: i32 = hit.rsplit(':').next().unwrap().parse().unwrap();
    d.stage.click(x, y);
    d.stage.click(x, y + (line as i32 - hit) * 16);
}

/// The first part of the hunt: the dot, Ctrl+F5 and the first stop.
fn stop_at_the_first_point(d: &Driver) {
    let line = catch_line();
    for _ in 0..4 {
        d.stage.inject(Event::MouseWheel {
            delta: -120,
            horizontal: false,
            x: 600,
            y: 300,
            modifiers: Modifiers::NONE,
        });
    }
    click_gutter(d, GUTTER, line);
    assert_eq!(d.state().breakpoints, [format!("src/main.rv:{line}")]);
    debug(d);
    wait_stop(d, line, "(breakpoint)");
}

#[test]
fn the_hunt_of_the_guide() {
    window("dbg-hunt", &hunt(), |d| {
        let line = catch_line();
        stop_at_the_first_point(d);

        // 2. Look around.
        let score = "  score = 0".to_owned();
        assert!(d.state().debugger.variables.contains(&score));
        assert_eq!(d.state().debugger.entities.len(), 2);
        d.stage.click(ENTITY_TAB.0, ENTITY_TAB.1);
        // The second first, so that the first does not move.
        d.stage.click(ENTITY_CHEVRON.0, ENTITY_CHEVRON.1);
        d.stage.click(FIRST_CHEVRON.0, FIRST_CHEVRON.1);
        d.send(bitstudio::ui::Msg::Tick);
        let rows = d.state().debugger.entities;
        let ship = rows.iter().position(|r| r.starts_with("#0 ")).unwrap();
        let star = rows.iter().position(|r| r.starts_with("#1 ")).unwrap();
        assert!(rows[ship].contains("Player") && rows[star].contains("Falling"));
        assert!(
            rows[ship..star].contains(&"    y = 192.0".to_owned()),
            "{rows:?}"
        );
        assert!(
            rows[star..].contains(&"    y = 186.0".to_owned()),
            "{rows:?}"
        );

        // 3. Keep an eye on the star.
        watch_tab(d);
        d.stage.click(WATCH_INPUT.0, WATCH_INPUT.1);
        d.type_text("#1[Pos].y");
        d.key(Key::RETURN, true);
        wait_watch(d, "[ ] #1[Pos].y = 186.0");
        watch(d, "score");
        wait_watch(d, "[ ] score = 0");

        // 4. Step.
        system_key(d, Key::F10);
        wait_stop(d, line + 1, "(step)");
        wait_watch(d, "[ ] score = 1");
        wait_watch(d, "[ ] #1[Pos].y = 186.0");
        system_key(d, Key::F10);
        wait_watch(d, "[ ] #1[Pos].y = 178.0");

        // 5. Make sure.
        let before = frame(d);
        d.key(Key::F5, true);
        wait_stop(d, line, "(breakpoint)");
        assert_eq!(frame(d), before + 4, "four frames later");
        wait_watch(d, "[ ] #1[Pos].y = 186.0");
        wait_watch(d, "[ ] score = 1");

        // The fix.
        d.shortcut(Key::F5, false, true);
        assert_eq!(d.state().debugger.state, ["Not debugging"]);
        caret_to(d, line_of(&hunt(), "pos.y -= 8.0;"));
        d.key(Key::END, true);
        // Back over "= 8.0;", to take the "-" before it away.
        for _ in 0.."= 8.0;".len() {
            d.key(Key::LEFT, true);
        }
        d.key(Key::BACK, true);
        d.key(Key::RIGHT, true);
        d.key(Key::RIGHT, true);
        d.type_text("-");

        debug(d);
        wait_stop(d, line, "(breakpoint)");
        wait_watch(d, "[ ] score = 0");
        let first = frame(d);
        d.key(Key::F5, true);
        let second = wait_frame_after(d, first);
        wait_watch(d, "[ ] score = 1");
        wait_watch(d, "[ ] #1[Pos].y = 186.0");
        // A whole fall from the top: from -8 to 186, by 2 a frame.
        assert_eq!(second - first, 97);

        click_gutter(d, GUTTER_BESIDE_DEBUGGER, line);
        assert!(d.state().breakpoints.is_empty());
        command(d, Cmd::Continue);
        wait_told(d, "Running");
    });
}
