//! A debugged game from end to end: what stops it, the buttons under it, and
//! what ends it.

use crate::common::{Driver, drive};
use crate::debugger::{CATCH_ROW, SYSTEM_BOX, SYSTEM_TAB};
use crate::debugger_game::*;
use bitstudio::ui::{Cmd, DebuggerMsg, Msg};
use std::cell::Cell;
use std::rc::Rc;
use std::time::{Duration, Instant};
use xui::Theme;
use xui::message::Key;

/// Counts frames and logs when it starts.
const COUNTER: &str = "let mut n: u16 = 0;
on start {
    log(7);
}
system count {
    n += 1;
}
";

/// Fails in its sixtieth frame.
const FAILS: &str = "let mut board: [u8; 3] = [0; 3];
let mut n: u16 = 0;
system boom {
    n += 1;
    if n == 60 {
        board[n] = 1;
    }
}
";

/// Waits for `more` frames of the game.
fn run_on(d: &Driver, more: u64) {
    let from = d.state().frames.expect("a game runs");
    d.until("frames", |s| s.frames.is_some_and(|f| f >= from + more));
}

#[test]
fn a_condition_stops_only_when_it_holds() {
    window("dbg-if", &hunt(), |d| {
        caret_to(d, catch_line());
        d.shortcut(Key::F9, false, true);
        d.send(Msg::FieldText(0, "score == 3".to_owned()));
        d.send(Msg::FormButton(0));
        watch(d, "score");
        debug(d);
        wait_stop(d, catch_line(), "(breakpoint)");
        wait_watch(d, "[ ] score = 3");
    });
}

#[test]
fn a_ticked_watch_stops_after_the_change() {
    window("dbg-change", &hunt(), |d| {
        watch(d, "score");
        panel(d, DebuggerMsg::WatchTicked(0, true));
        debug(d);
        let after = catch_line() + 1;
        let told = format!("score changed from 0 to 1. Stopped at src/main.rv:{after}");
        wait_told(d, &told);
    });
}

#[test]
fn a_ticked_system_stops_and_is_kept_by_name() {
    window("dbg-system", &hunt(), |d| {
        debug(d);
        d.until("the systems", |s| !s.debugger.systems.is_empty());
        d.stage.click(SYSTEM_TAB.0, SYSTEM_TAB.1);
        d.stage.click(CATCH_ROW.0, CATCH_ROW.1);
        d.stage.click(SYSTEM_BOX.0, SYSTEM_BOX.1);
        wait_told(d, "(`catch` begins)");
        command(d, Cmd::Stop);
        debug(d);
        wait_told(d, "(`catch` begins)");
        assert!(frame(d) <= 1, "at the very start: {:?}", d.state());
        assert!(d.state().debugger.systems[1].starts_with("*catch|"));
    });
}

#[test]
fn a_failed_program_is_shown_and_reset_starts_it_again() {
    window("dbg-fails", FAILS, |d| {
        let line = line_of(FAILS, "board[n] = 1;");
        debug(d);
        let error = format!("Error at src/main.rv:{line}: index 60 is out of range");
        wait_told(d, &error);
        let state = d.state();
        assert_eq!(state.debugger.marked, Some(format!("src/main.rv:{line}")));
        let again = "Stopped on an error; press Reset to start again";
        assert_eq!(state.game_status, again);
        assert!(state.console.iter().any(|l| l.contains("out of range")));
        command(d, Cmd::Reset);
        wait_told(d, "Running");
        let state = d.state();
        assert_eq!(state.debugger.marked, None);
        assert_eq!(state.game_status, "Running");
        wait_told(d, &error);
        debug(d);
        wait_told(d, "Running");
        wait_told(d, &error);
    });
}

#[test]
fn the_buttons_under_the_game_order_the_debugger() {
    let (fixture, root) = project("dbg-buttons", COUNTER);
    let shots = root.join("build/screenshots");
    drive(Theme::light(), fixture.config(Some(&root)), |d: &Driver| {
        d.checked();
        debug(d);
        wait_told(d, "Running");
        assert!(d.state().console.contains(&"7".to_owned()));
        // Far enough that the frames after a reset are fewer for a while.
        run_on(d, 60);
        command(d, Cmd::Pause);
        wait_told(d, "(paused)");
        assert_eq!(d.state().pause_button, "Resume");
        let paused = frame(d);
        command(d, Cmd::Step);
        assert_eq!(wait_frame_after(d, paused), paused + 1);
        command(d, Cmd::Screenshot);
        d.until("the picture", |s| {
            s.console.iter().any(|l| l.starts_with("Saved "))
        });
        command(d, Cmd::Reset);
        wait_told(d, "Running");
        let state = d.state();
        assert!(state.frames.unwrap() < paused, "{state:?}");
        assert_eq!(state.pause_button, "Pause");
        run_on(d, 5);
        command(d, Cmd::Pause);
        wait_told(d, "(paused)");
        command(d, Cmd::Pause);
        wait_told(d, "Running");
        // Ended while it runs.
        d.shortcut(Key::F5, false, true);
        let state = d.state();
        assert_eq!(state.debugger.state, ["Not debugging"]);
        assert_eq!(
            (state.frames, state.game_status.as_str()),
            (None, "Stopped")
        );
    });
    assert_eq!(std::fs::read_dir(shots).unwrap().count(), 1);
}

#[test]
fn a_breakpoint_beside_the_code_says_where_it_stops() {
    window("dbg-placed", COUNTER, |d| {
        breakpoint(d, 5);
        debug(d);
        wait_stop(d, 6, "(breakpoint)");
        let placed = "The breakpoint at src/main.rv:5 stops at line 6";
        assert_eq!(d.state().status, placed);
    });
}

#[test]
fn a_build_is_cancelled_and_a_broken_program_is_not_started() {
    window("dbg-cancel", COUNTER, |d| {
        debug(d);
        d.shortcut(Key::F5, false, true);
        // The build may have just ended: then the game it started is stopped.
        let status = d.state().status;
        let ended = ["Debugging cancelled", "Stopped", "Build finished"];
        assert!(ended.contains(&status.as_str()), "{status}");
        assert_eq!(d.state().debugger.state, ["Not debugging"]);
        d.until("the build", |s| !s.building);
        assert_eq!(d.state().frames, None);
        caret_to(d, 2);
        d.type_text("}");
        debug(d);
        d.until("the problems", |s| !s.building);
        let state = d.state();
        assert_eq!(state.status, "Build failed");
        assert!(!state.problems.is_empty(), "{state:?}");
        assert_eq!(state.debugger.state, ["Not debugging"]);
        assert_eq!(state.frames, None);
    });
}

#[test]
fn run_and_debug_take_each_others_place() {
    window("dbg-run", COUNTER, |d| {
        let running_plain = |d: &Driver| {
            d.until("a normal run", |s| s.game_status.contains(" fps, "));
            assert_eq!(d.state().debugger.state, ["Not debugging"]);
        };
        command(d, Cmd::Run);
        running_plain(d);
        debug(d);
        wait_told(d, "Running");
        // F5 while the debugged game is not stopped: a normal run.
        d.key(Key::F5, true);
        running_plain(d);
        breakpoint(d, 6);
        debug(d);
        wait_stop(d, 6, "(breakpoint)");
        d.shortcut(Key::F5, false, true);
        let state = d.state();
        assert_eq!((state.frames, state.pause_button.as_str()), (None, "Pause"));
        command(d, Cmd::Run);
        running_plain(d);
    });
}

#[test]
fn closing_the_project_or_the_window_while_stopped_is_prompt() {
    let (fixture, root) = project("dbg-close", COUNTER);
    let closing = Rc::new(Cell::new(None));
    let from = closing.clone();
    drive(
        Theme::light(),
        fixture.config(Some(&root)),
        move |d: &Driver| {
            d.checked();
            breakpoint(d, 6);
            debug(d);
            wait_stop(d, 6, "(breakpoint)");
            let start = Instant::now();
            command(d, Cmd::CloseProject);
            assert!(start.elapsed() < Duration::from_secs(2));
            let state = d.state();
            assert_eq!((state.project, state.frames), (None, None));
            assert_eq!(state.debugger.state, ["Not debugging"]);
        },
    );
    drive(
        Theme::light(),
        fixture.config(Some(&root)),
        move |d: &Driver| {
            d.checked();
            breakpoint(d, 6);
            debug(d);
            wait_stop(d, 6, "(breakpoint)");
            from.set(Some(Instant::now()));
        },
    );
    let closing = closing.get().expect("it was stopped");
    assert!(closing.elapsed() < Duration::from_secs(5));
}
