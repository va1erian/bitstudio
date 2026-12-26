//! Programs to debug in the window, and what tests of the debugger do with
//! them: each drives the real debugger and waits for what the window shows.

use crate::common::{Driver, Fixture, drive};
use bitstudio::report::State;
use bitstudio::ui::{Cmd, DebuggerMsg, Msg};
use std::path::PathBuf;
use xui::Theme;
use xui::backend::Event;
use xui::message::{Key, Modifiers};

/// The page of the guide about the debugger.
const PAGE: &str = include_str!("../../../../docs/guide/debugging.md");

/// What the programs of these tests have after the page's: a function to step
/// into, an array and a count. Being at the end, it moves no line of the page's.
const MORE: &str = "
let mut board: [u8; 3] = [7, 7, 7];
let mut ticks: u16 = 0;

fn mark(at: u16) {
    board[at] = 7;
}

system keep {
    let last: u16 = 2;
    mark(last);
    ticks += 1;
}
";

/// The program the page gives, as it is printed there.
pub fn hunt() -> String {
    let page = PAGE.replace("\r\n", "\n");
    let block = page.split("```rust\n").nth(1).expect("the program");
    block
        .split("```")
        .next()
        .expect("the block ends")
        .to_owned()
}

/// The page's program with something to step into after it.
pub fn program() -> String {
    hunt() + MORE
}

/// The line of `source`, counting from 1, that has `text`.
pub fn line_of(source: &str, text: &str) -> usize {
    let found = source.lines().position(|line| line.contains(text));
    found.expect("the text is in the program") + 1
}

/// The line where points are made.
pub fn catch_line() -> usize {
    line_of(&hunt(), "score += 1;")
}

/// A starter project with `source` in it.
pub fn project(label: &str, source: &str) -> (Fixture, PathBuf) {
    let fixture = Fixture::new(label);
    let root = fixture.starter();
    std::fs::write(root.join("src/main.rv"), source).unwrap();
    (fixture, root)
}

/// Runs `step` in a window with `source` open and checked.
pub fn window(label: &str, source: &str, step: impl FnOnce(&Driver<'_, '_>) + 'static) {
    let (fixture, root) = project(label, source);
    drive(
        Theme::light(),
        fixture.config(Some(&root)),
        move |d: &Driver| {
            d.checked();
            step(d);
        },
    );
}

/// Puts the keyboard in the editor.
pub fn focus_editor(d: &Driver) {
    d.send(Msg::TabSelected(0));
    d.stage.click(560, 300);
}

/// Puts the caret of the editor on `line`.
pub fn caret_to(d: &Driver, line: usize) {
    focus_editor(d);
    for _ in 0..80 {
        d.key(Key::UP, true);
    }
    d.key(Key::HOME, true);
    for _ in 1..line {
        d.key(Key::DOWN, true);
    }
    // The status bar follows the caret on the tick.
    d.send(Msg::Tick);
}

/// Sets or takes away the breakpoint of `line`.
pub fn breakpoint(d: &Driver, line: usize) {
    caret_to(d, line);
    d.key(Key::F9, true);
}

/// The key that debugs.
pub fn debug(d: &Driver) {
    d.shortcut(Key::F5, true, false);
}

/// A key the way Windows delivers F10: as a system key.
pub fn system_key(d: &Driver, key: Key) {
    d.stage.inject(Event::KeyDown {
        key,
        modifiers: Modifiers::NONE,
        repeat: 1,
        system: true,
    });
}

pub fn panel(d: &Driver, message: DebuggerMsg) {
    d.send(Msg::Debugger(message));
}

pub fn command(d: &Driver, command: Cmd) {
    d.send(Msg::Do(command));
}

pub fn watch(d: &Driver, path: &str) {
    panel(d, DebuggerMsg::WatchTyped(path.to_owned()));
    panel(d, DebuggerMsg::WatchAdd);
}

/// The panel's lines about the state of the game, as one.
pub fn told(state: &State) -> String {
    state.debugger.state.join(" ")
}

/// Waits until the panel says `text`, among other things or alone.
pub fn wait_told(d: &Driver, text: &str) {
    d.until(text, |s| told(s).contains(text));
}

/// Waits for a stop on `line` of the main source, told with `why` after it.
pub fn wait_stop(d: &Driver, line: usize, why: &str) {
    wait_told(d, &format!("Stopped at src/main.rv:{line} {why}"));
}

/// The frame the game pane says the game is stopped at.
pub fn frame(d: &Driver) -> u64 {
    let status = d.state().game_status;
    let number = status.strip_prefix("Stopped at frame ");
    number.and_then(|n| n.parse().ok()).expect(&status)
}

/// Waits for a stop at another frame than `old`.
pub fn wait_frame_after(d: &Driver, old: u64) -> u64 {
    let old = format!("Stopped at frame {old}");
    d.until("the next stop", |s| {
        s.game_status.starts_with("Stopped at frame") && s.game_status != old
    });
    frame(d)
}

/// Waits until a row of the watches reads `row`.
pub fn wait_watch(d: &Driver, row: &str) {
    d.until(row, |s| s.debugger.watches.iter().any(|w| w == row));
}
