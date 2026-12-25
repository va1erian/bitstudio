//! What changes while a game is debugged: the code, the files, the breakpoints
//! and what arrives late.

use crate::common::{Driver, drive};
use crate::debugger_game::*;
use bitstudio::game::Signal;
use bitstudio::ui::{Cmd, DebuggerMsg, Msg};
use std::fmt::Write;
use std::path::Path;
use xui::Theme;
use xui::message::Key;

const OLDER: &str = "older than the code";

/// Two statements each frame.
const TWO: &str = "let mut n: u16 = 0;
system count {
    n += 1;
    log(n as i32);
}
";

/// Waits for more frames of the running game.
fn runs_on(d: &Driver) {
    let from = d.state().frames.expect("a game runs");
    d.until("frames", |s| s.frames.is_some_and(|f| f >= from + 5));
}

/// Goes on from a stop.
fn go_on(d: &Driver) {
    d.key(Key::F5, true);
}

/// Adds a line above all the others.
fn line_above(d: &Driver) {
    caret_to(d, 1);
    d.type_text("\n");
}

#[test]
fn a_breakpoint_removed_after_an_edit_leaves_the_running_game() {
    window("dbg-stale-remove", TWO, |d| {
        breakpoint(d, 3);
        caret_to(d, 4);
        d.shortcut(Key::F9, false, true);
        d.send(Msg::FieldText(0, "nothing > 0".to_owned()));
        d.send(Msg::FormButton(0));
        debug(d);
        wait_stop(d, 3, "(breakpoint)");
        line_above(d);
        wait_told(d, OLDER);
        breakpoint(d, 4);
        go_on(d);
        // The other one is still known by its own condition.
        wait_told(d, "src/main.rv:4: the condition `nothing > 0` failed");
        breakpoint(d, 5);
        go_on(d);
        wait_told(d, "Running");
        runs_on(d);
        // One that is set now is not given to the older game.
        breakpoint(d, 4);
        runs_on(d);
        assert!(told(&d.state()).ends_with("Running"), "{:?}", d.state());
    });
}

#[test]
fn the_stopped_line_moves_with_the_text() {
    window("dbg-mark", TWO, |d| {
        let marked = |d: &Driver| d.state().debugger.marked;
        let at = |line: usize| Some(format!("src/main.rv:{line}"));
        breakpoint(d, 3);
        debug(d);
        wait_stop(d, 3, "(breakpoint)");
        line_above(d);
        assert_eq!(marked(d), at(4));
        // A later stop is told in the lines of the game, and marked in ours.
        system_key(d, Key::F10);
        wait_stop(d, 4, "(step)");
        d.until("the mark", |s| s.debugger.marked == at(5));
        // Without its line there is nothing to mark.
        caret_to(d, 5);
        d.shortcut(Key::DOWN, false, true);
        d.key(Key::DELETE, true);
        assert_eq!(marked(d), None);
    });
}

/// Debugs afresh and does `change`, which is to make the game older.
fn makes_older(d: &Driver, change: impl FnOnce(&Driver)) {
    debug(d);
    wait_told(d, "Running");
    assert!(!told(&d.state()).contains(OLDER), "{:?}", d.state());
    change(d);
    wait_told(d, OLDER);
}

fn select(d: &Driver, name: &str) {
    let files = d.state().files;
    let row = files.iter().position(|f| f == name);
    d.send(Msg::TreeSelect(row.expect(name)));
}

fn rename(d: &Driver, from: &str, to: &str) {
    select(d, from);
    d.send(Msg::Do(Cmd::Rename));
    d.send(Msg::FieldText(0, to.to_owned()));
    d.send(Msg::FormButton(0));
}

fn delete(d: &Driver, name: &str) {
    select(d, name);
    d.send(Msg::Do(Cmd::Delete));
    d.send(Msg::FormButton(0));
}

fn add(root: &Path, name: &str) {
    let path = root.join(name);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, "fn unused() {}\n").unwrap();
}

#[test]
fn renaming_and_deleting_code_makes_the_game_older() {
    let (fixture, root) = project("dbg-files", TWO);
    add(&root, "one/a.rv");
    add(&root, "two/b.rv");
    add(&root, "three.rv");
    add(&root, "notes/a.txt");
    drive(Theme::light(), fixture.config(Some(&root)), |d: &Driver| {
        d.checked();
        debug(d);
        wait_told(d, "Running");
        rename(d, "notes", "more");
        runs_on(d);
        assert!(!told(&d.state()).contains(OLDER), "no code in it");
        makes_older(d, |d| rename(d, "one", "uno"));
        makes_older(d, |d| delete(d, "two/b.rv"));
        makes_older(d, |d| rename(d, "three.rv", "four.rv"));
        makes_older(d, |d| rename(d, "more/a.txt", "more/a.rv"));
    });
}

#[test]
fn a_file_read_again_from_disk_makes_the_game_older() {
    let (fixture, root) = project("dbg-reload", TWO);
    let main = root.join("src/main.rv");
    drive(
        Theme::light(),
        fixture.config(Some(&root)),
        move |d: &Driver| {
            d.checked();
            makes_older(d, |d| {
                std::fs::write(&main, format!("// theirs\n{TWO}")).unwrap();
                d.shortcut(Key::S, true, false);
            });
        },
    );
}

#[test]
fn news_of_an_earlier_run_is_dropped() {
    window("dbg-old-run", TWO, |d| {
        debug(d);
        wait_told(d, "Running");
        d.send(Msg::Game(0, Signal::Failed("of an old run".to_owned())));
        let state = d.state();
        assert!(!state.console.iter().any(|l| l == "of an old run"));
        assert_eq!(state.game_status, "Running");
    });
}

#[test]
fn a_breakpoint_set_during_the_build_reaches_the_game() {
    // Long enough to build that it is still being built at the next key.
    let mut source = "on start {\n    log(7);\n}\n".to_owned();
    for number in 0..1500 {
        let _ = writeln!(
            source,
            "fn unused{number}(a: u16) -> u16 {{ return a * 3; }}"
        );
    }
    window("dbg-building", &source, |d| {
        caret_to(d, 2);
        debug(d);
        d.key(Key::F9, true);
        assert!(d.state().building, "it was built too soon");
        // `on start` runs once: only the setup can stop in it.
        wait_stop(d, 2, "(breakpoint)");
    });
}

#[test]
fn a_renamed_file_keeps_the_stopped_line() {
    window("dbg-renamed", TWO, |d| {
        let shows = |d: &Driver, name: &str, line: usize| {
            let at = format!("{name}:{line}");
            d.until(&at, |s| s.debugger.marked.as_ref() == Some(&at));
            let state = d.state();
            assert_eq!(state.form, None, "{state:?}");
            assert_eq!(state.current.as_deref(), Some(name));
        };
        breakpoint(d, 3);
        debug(d);
        wait_stop(d, 3, "(breakpoint)");
        let first = frame(d);
        rename(d, "src/main.rv", "src/game.rv");
        shows(d, "src/game.rv", 3);
        go_on(d);
        let second = wait_frame_after(d, first);
        shows(d, "src/game.rv", 3);
        rename(d, "src", "code");
        line_above(d);
        go_on(d);
        wait_frame_after(d, second);
        shows(d, "code/game.rv", 4);
        // A call is gone to in the file and on the line as they are now.
        caret_to(d, 1);
        panel(d, DebuggerMsg::CallChosen(0));
        d.send(Msg::Tick);
        assert_eq!(d.state().caret, Some((4, 1)));
        // A file that is gone is not asked for.
        let third = frame(d);
        delete(d, "code/game.rv");
        system_key(d, Key::F10);
        wait_stop(d, 4, "(step)");
        panel(d, DebuggerMsg::CallChosen(0));
        assert_eq!(d.state().form, None, "at {third}: {:?}", d.state());
    });
}

#[test]
fn debugging_again_forgets_how_lines_moved() {
    window("dbg-again", TWO, |d| {
        breakpoint(d, 3);
        debug(d);
        wait_stop(d, 3, "(breakpoint)");
        line_above(d);
        debug(d);
        wait_stop(d, 4, "(breakpoint)");
        assert_eq!(d.state().debugger.marked.as_deref(), Some("src/main.rv:4"));
    });
}
