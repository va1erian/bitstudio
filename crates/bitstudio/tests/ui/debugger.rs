//! The Debugger panel over a real program under the real debugger.

use crate::common::{Driver, drive, save};
use crate::debugger_game::*;
use bitstudio::model::settings::Settings;
use bitstudio::ui::{Cmd, DebuggerMsg, Msg};
use xui::Theme;
use xui::backend::Event;
use xui::message::{Key, Modifiers};

/// Runs `step` in a window that has stopped where points are made.
fn caught(label: &str, step: impl FnOnce(&Driver<'_, '_>) + 'static) {
    window(label, &program(), |d| {
        breakpoint(d, catch_line());
        debug(d);
        wait_stop(d, catch_line(), "(breakpoint)");
        step(d);
    });
}

#[test]
fn each_stop_is_told_marked_and_gone_to() {
    window("dbg-stop", &program(), |d| {
        let line = catch_line();
        breakpoint(d, line);
        debug(d);
        assert!(d.state().panels.contains(&"debugger".to_owned()));
        assert_ne!(told(&d.state()), "Not debugging");
        wait_stop(d, line, "(breakpoint)");
        let state = d.state();
        let mark = format!("src/main.rv:{line}");
        assert_eq!(state.debugger.marked.as_ref(), Some(&mark));
        assert_eq!(state.caret, Some((line, 1)));
        assert_eq!(state.pause_button, "Resume");
        breakpoint(d, line);
        command(d, Cmd::Pause);
        wait_told(d, "Running");
        let state = d.state();
        assert_eq!(state.debugger.marked, None);
        assert_eq!(state.game_status, "Running");
        assert_eq!(state.pause_button, "Pause");
        command(d, Cmd::Pause);
        wait_told(d, "(paused)");
        command(d, Cmd::Stop);
        let state = d.state();
        assert_eq!(state.debugger.state, ["Not debugging"]);
        assert_eq!(state.debugger.marked, None);
        assert_eq!((state.frames, state.pause_button.as_str()), (None, "Pause"));
    });
}

#[test]
fn the_same_stop_again_is_gone_to_only_after_going_on() {
    let source = "on start {\n    log(1);\n}\n";
    window("dbg-again", source, |d| {
        breakpoint(d, 2);
        debug(d);
        wait_stop(d, 2, "(breakpoint)");
        focus_editor(d);
        caret_to(d, 1);
        // The same stop told again, with a watch beside it.
        watch(d, "nothing");
        wait_watch(d, "[ ] nothing: there is no `nothing` here");
        assert_eq!(d.state().caret, Some((1, 1)), "nothing new");
        command(d, Cmd::Reset);
        d.until("the stop again", |s| s.caret == Some((2, 1)));
    });
}

#[test]
fn variables_stay_open_and_calls_go_to_their_lines() {
    window("dbg-variables", &program(), |d| {
        let inner = line_of(&program(), "board[at] = 7;");
        let outer = line_of(&program(), "mark(last);");
        breakpoint(d, inner);
        debug(d);
        wait_stop(d, inner, "(breakpoint)");
        let debugger = d.state().debugger;
        let calls = [
            format!("mark main.rv:{inner}"),
            format!("system keep main.rv:{outer}"),
        ];
        assert_eq!(debugger.calls, calls);
        assert_eq!(debugger.call, Some(0));
        let rows = debugger.variables;
        assert!(rows.contains(&"  at = 2".to_owned()), "{rows:?}");
        let board = rows.iter().position(|r| r.contains("board"));
        panel(d, DebuggerMsg::VariableToggled(board.unwrap(), true));
        let open = d.state().debugger.variables;
        assert_eq!(open.len(), rows.len() + 3, "{open:?}");
        // The next frame: the count has changed, what was open still is.
        command(d, Cmd::Continue);
        d.until("the next frame", |s| {
            s.debugger.variables.contains(&"  ticks = 1".to_owned())
        });
        let next = d.state().debugger.variables;
        assert_eq!(next.len(), open.len(), "{next:?}, not {open:?}");
        panel(d, DebuggerMsg::CallChosen(1));
        assert_eq!(d.state().caret, Some((outer, 1)));
        d.until("the caller", |s| {
            s.debugger.call == Some(1) && s.debugger.variables.contains(&"  last = 2".to_owned())
        });
    });
}

#[test]
fn watches_are_added_explained_ticked_and_removed() {
    caught("dbg-watches", |d| {
        watch(d, "score");
        wait_watch(d, "[ ] score = 0");
        watch(d, "score +");
        assert!(d.state().debugger.problem.contains("is not expected"));
        watch(d, "score");
        assert_eq!(d.state().debugger.problem, "`score` is watched already");
        watch(d, "#1[Pos].y");
        assert_eq!(d.state().debugger.problem, "");
        watch(d, "board");
        watch(d, "hp");
        wait_watch(d, "[ ] hp: there is no `hp` here");
        let all = [
            "[ ] score = 0",
            "[ ] #1[Pos].y = 186.0",
            "[ ] board = [7, 7, 7]",
            "[ ] hp: there is no `hp` here",
        ];
        assert_eq!(d.state().debugger.watches, all);
        panel(d, DebuggerMsg::WatchTicked(0, true));
        assert_eq!(d.state().debugger.watches[0], "[x] score = 0");
        panel(d, DebuggerMsg::WatchRemove);
        assert_eq!(d.state().debugger.watches.len(), 4, "none is selected");
        // The second row is clicked, and only that one goes.
        watch_tab(d);
        d.stage.click(SECOND_WATCH.0, SECOND_WATCH.1);
        panel(d, DebuggerMsg::WatchRemove);
        let left = ["[x] score = 0", all[2], all[3]];
        assert_eq!(d.state().debugger.watches, left);
        panel(d, DebuggerMsg::WatchRemoveAll);
        assert!(d.state().debugger.watches.is_empty());
    });
}

#[test]
fn entities_are_filtered_and_keep_what_was_opened() {
    caught("dbg-entities", |d| {
        let shut = d.state().debugger.entities;
        assert_eq!(shut.len(), 2, "{shut:?}");
        assert!(shut[1].starts_with("#1 ") && shut[1].contains("Falling"));
        d.stage.click(ENTITY_TAB.0, ENTITY_TAB.1);
        d.stage.click(ENTITY_CHEVRON.0, ENTITY_CHEVRON.1);
        let open = d.state().debugger.entities;
        d.send(Msg::Tick);
        let open = if open == shut {
            d.state().debugger.entities
        } else {
            open
        };
        assert!(open.contains(&"    y = 186.0".to_owned()), "{open:?}");
        command(d, Cmd::StepOver);
        wait_stop(d, catch_line() + 1, "(step)");
        assert_eq!(d.state().debugger.entities, open);
        // Each component in turn: one of them is the ship's alone.
        let ship = (1..=8).find(|&row| {
            panel(d, DebuggerMsg::EntityFilter(row));
            let rows = d.state().debugger.entities;
            rows.len() == 1 && rows[0].contains("Player")
        });
        assert!(ship.is_some(), "a chooser with Player in it");
        panel(d, DebuggerMsg::EntityFilter(0));
        assert_eq!(d.state().debugger.entities, open);
    });
}

#[test]
fn systems_are_listed_and_stopped_at() {
    caught("dbg-systems", |d| {
        let rows = d.state().debugger.systems;
        let names: Vec<&str> = rows.iter().map(|r| r.split('|').next().unwrap()).collect();
        assert_eq!(names, ["fall", "catch", "", "show", "keep"]);
        assert!(rows[2].starts_with("|(mut Pos, Falling)|1|"), "{rows:?}");
        panel(d, DebuggerMsg::SystemChosen(2));
        let query = line_of(&program(), "for (star: Entity");
        assert_eq!(d.state().caret, Some((query, 1)));
    });
}

#[test]
fn the_form_says_what_is_wrong_with_a_condition() {
    let (fixture, root) = project("dbg-condition", &hunt());
    drive(Theme::light(), fixture.config(Some(&root)), |d: &Driver| {
        d.checked();
        d.shortcut(Key::F9, false, true);
        d.send(Msg::FieldText(0, "score ==".to_owned()));
        d.send(Msg::FormButton(0));
        let state = d.state();
        assert_eq!(state.form.as_deref(), Some("Breakpoint condition"));
        assert!(state.form_error.is_some(), "{state:?}");
        assert!(state.breakpoints.is_empty());
        d.send(Msg::FieldText(0, "score == 1".to_owned()));
        d.send(Msg::FormButton(0));
        assert_eq!(d.state().form, None);
        assert_eq!(d.state().breakpoints, ["src/main.rv:1 if score == 1"]);
    });
}

#[test]
fn breakpoints_go_to_the_game_as_they_change() {
    window("dbg-breakpoints", &program(), |d| {
        debug(d);
        wait_told(d, "Running");
        breakpoint(d, catch_line());
        wait_stop(d, catch_line(), "(breakpoint)");
        command(d, Cmd::RemoveBreakpoints);
        command(d, Cmd::Continue);
        wait_told(d, "Running");
        let from = d.state().frames.unwrap_or_default();
        d.until("frames", |s| s.frames.is_some_and(|f| f > from + 20));
        assert_eq!(told(&d.state()), "Running");
    });
}

#[test]
fn keys_step_from_the_editor_and_from_the_game() {
    window("dbg-keys", &program(), |d| {
        let call = line_of(&program(), "mark(last);");
        let inner = line_of(&program(), "board[at] = 7;");
        breakpoint(d, call);
        debug(d);
        wait_stop(d, call, "(breakpoint)");
        for focus in ["editor", "game"] {
            match focus {
                "editor" => focus_editor(d),
                _ => d.send(Msg::FocusGame),
            }
            d.key(Key::F11, true);
            wait_stop(d, inner, "(step)");
            d.shortcut(Key::F11, false, true);
            wait_stop(d, call + 1, "(step)");
            // Past the last system, and into the next frame.
            let before = frame(d);
            system_key(d, Key::F10);
            wait_frame_after(d, before);
            d.key(Key::F5, true);
            wait_stop(d, call, "(breakpoint)");
        }
        assert!(!d.state().building, "F5 went on instead of building");
        let before = frame(d);
        command(d, Cmd::Step);
        assert!(wait_frame_after(d, before) == before + 1);
        command(d, Cmd::RemoveBreakpoints);
        d.key(Key::F5, true);
        wait_told(d, "Running");
        system_key(d, Key::F10);
        assert_eq!(
            d.state().status,
            "The game is not stopped where it can go on"
        );
    });
}

#[test]
fn a_stop_leaves_the_keyboard_where_it_is() {
    window("dbg-focus", &program(), |d| {
        breakpoint(d, catch_line());
        debug(d);
        wait_told(d, "Running");
        watch_tab(d);
        d.stage.click(WATCH_INPUT.0, WATCH_INPUT.1);
        wait_stop(d, catch_line(), "(breakpoint)");
        d.type_text("score");
        assert!(!d.state().tabs[0].1, "the editor got nothing");
        d.key(Key::RETURN, true);
        wait_watch(d, "[ ] score = 0");
        // From the game view too.
        d.send(Msg::FocusGame);
        let before = frame(d);
        d.key(Key::F5, true);
        wait_frame_after(d, before);
        d.type_text("x");
        assert!(!d.state().tabs[0].1);
    });
}

#[test]
fn edited_code_makes_the_running_game_older() {
    window("dbg-stale", &program(), |d| {
        debug(d);
        wait_told(d, "Running");
        caret_to(d, catch_line());
        d.type_text(" ");
        // Its lines are no longer the code's, so the game is not given this.
        d.key(Key::F9, true);
        let older = "The running game is older than the code: debug";
        assert!(told(&d.state()).contains(older), "{:?}", d.state());
        let from = d.state().frames.unwrap_or_default();
        d.until("frames", |s| s.frames.is_some_and(|f| f > from + 120));
        assert!(told(&d.state()).ends_with("Running"), "{:?}", d.state());
        debug(d);
        assert_ne!(told(&d.state()), "Not debugging");
        wait_stop(d, catch_line(), "(breakpoint)");
    });
}

#[test]
fn another_target_asks_for_the_pc() {
    let (fixture, root) = project("dbg-target", &hunt());
    drive(Theme::light(), fixture.config(Some(&root)), |d: &Driver| {
        d.checked();
        d.send(Msg::Do(Cmd::TargetSnes));
        d.shortcut(Key::F5, true, false);
        assert_eq!(d.state().form.as_deref(), Some("Debug"));
        assert_eq!(d.state().debugger.state, ["Not debugging"]);
        d.send(Msg::FormButton(0));
        d.send(Msg::Do(Cmd::TargetPc));
        d.shortcut(Key::F5, true, false);
        assert_ne!(told(&d.state()), "Not debugging");
    });
}

#[test]
fn settings_without_the_debugger_still_open() {
    let (fixture, root) = project("dbg-old", &failing());
    let path = fixture.folder.path().join("settings.toml");
    let place = |key: &str, side: &str| {
        format!(
            "[[panels.places]]\nkey = \"{key}\"\nopen = true\nfloating = false\n\
             side = \"{side}\"\nlength = {{ fill = 1.0 }}\nfloat = [1.0, 1.0, 300.0, 300.0]\n"
        )
    };
    let text = format!(
        "sound = false\n[panels]\nleft = 240.0\n{}{}",
        place("explorer", "left"),
        place("game", "right")
    );
    std::fs::write(path, text).unwrap();
    let mut store = fixture.store();
    let Settings { panels, .. } = store.load().0;
    assert_eq!(panels.map(|p| p.places.len()), Some(2), "they are read");
    let (image, _) = drive(Theme::light(), fixture.config(Some(&root)), |d: &Driver| {
        d.checked();
        assert_eq!(d.state().panels, ["explorer", "game"]);
        d.send(Msg::Do(Cmd::ShowDebugger));
        assert_eq!(d.state().panels, ["explorer", "game", "debugger"]);
        debug(d);
        wait_told(d, "Error at");
        let state = d.state().debugger.state;
        let narrow = state.iter().all(|line| line.chars().count() <= 43);
        assert!(narrow, "{state:?}");
    });
    // A side too narrow for the panel's tabs was widened just enough.
    save(&image, "debugger-old-settings");
}

/// The program with a system that fails in its first frame.
pub fn failing() -> String {
    program() + "\nsystem boom {\n    board[ticks + 8] = 1;\n}\n"
}

/// Where the Watches tab and its input are.
pub const WATCH_TAB: (i32, i32) = (116, 455);
pub const WATCH_INPUT: (i32, i32) = (100, 481);
pub const ENTITY_TAB: (i32, i32) = (185, 455);
pub const SYSTEM_TAB: (i32, i32) = (252, 455);
/// The row of the system `catch` in its table.
pub const CATCH_ROW: (i32, i32) = (130, 529);
/// The box under the table of systems.
pub const SYSTEM_BOX: (i32, i32) = (14, 857);
/// The box of the first watch.
pub const FIRST_TICK: (i32, i32) = (33, 555);
/// The label of the second watch.
const SECOND_WATCH: (i32, i32) = (100, 577);
/// The button "Step over".
const STEP_OVER: (i32, i32) = (289, 318);
/// A row near the top of the tree of entities.
const ENTITY_ROW: (i32, i32) = (100, 561);
/// The chevron beside the second entity.
pub const ENTITY_CHEVRON: (i32, i32) = (17, 535);
/// The chevron beside `board` while the variables of [`caught`] are shown.
pub const BOARD_CHEVRON: (i32, i32) = (33, 735);

pub fn watch_tab(d: &Driver) {
    d.stage.click(WATCH_TAB.0, WATCH_TAB.1);
}

#[test]
fn the_widgets_are_wired_to_their_commands() {
    caught("dbg-widgets", |d| {
        d.stage.click(STEP_OVER.0, STEP_OVER.1);
        wait_stop(d, catch_line() + 1, "(step)");
        let rows = d.state().debugger.variables;
        // Opened by a click, and still open in the next snapshot.
        d.stage.click(BOARD_CHEVRON.0, BOARD_CHEVRON.1);
        d.send(Msg::Tick);
        watch_tab(d);
        watch(d, "score");
        wait_watch(d, "[ ] score = 1");
        assert_eq!(d.state().debugger.variables.len(), rows.len() + 3);
        d.stage.click(FIRST_TICK.0, FIRST_TICK.1);
        assert_eq!(d.state().debugger.watches, ["[x] score = 1"]);
        d.stage.click(SYSTEM_TAB.0, SYSTEM_TAB.1);
        d.stage.click(CATCH_ROW.0, CATCH_ROW.1);
        d.stage.click(SYSTEM_BOX.0, SYSTEM_BOX.1);
        assert!(d.state().debugger.systems[1].starts_with("*catch|"));
    });
}

/// A program with many entities, and one more at each stop.
const CROWD: &str = "struct Tag;
on start {
    for i in 0..80 {
        spawn(Tag);
    }
}
system grow {
    spawn(Tag);
}
";

#[test]
fn a_long_list_keeps_its_place_and_selection() {
    window("dbg-scroll", CROWD, |d| {
        breakpoint(d, 8);
        debug(d);
        wait_stop(d, 8, "(breakpoint)");
        d.stage.click(ENTITY_TAB.0, ENTITY_TAB.1);
        for _ in 0..5 {
            d.stage.inject(Event::MouseWheel {
                delta: -120,
                horizontal: false,
                x: ENTITY_ROW.0,
                y: ENTITY_ROW.1,
                modifiers: Modifiers::NONE,
            });
        }
        d.stage.click(ENTITY_ROW.0, ENTITY_ROW.1);
        // A click in a tree tells the window nothing; a tick has it report.
        d.send(Msg::Tick);
        let chosen = d.state().debugger.entity.expect("a row is selected");
        assert!(!chosen.starts_with("#0 "), "scrolled: {chosen}");
        let count = d.state().debugger.entities.len();
        command(d, Cmd::Continue);
        d.until("one more", |s| s.debugger.entities.len() == count + 1);
        assert_eq!(d.state().debugger.entity.as_ref(), Some(&chosen));
        d.stage.click(ENTITY_ROW.0, ENTITY_ROW.1);
        d.send(Msg::Tick);
        assert_eq!(d.state().debugger.entity.as_ref(), Some(&chosen));
    });
}
