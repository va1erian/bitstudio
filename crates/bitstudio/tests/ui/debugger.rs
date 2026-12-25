//! The Debugger panel, driven with made-up snapshots of a game.

use crate::common::{Driver, Fixture, drive, save};
use crate::debugger_game::{HUNT, caught, running, snapshot, stopped};
use crate::debugger_pictures::failed;
use bitstudio::model::settings::Settings;
use bitstudio::ui::{Cmd, DebuggerMsg, Msg};
use rivet_pc::debug::Entity;
use std::path::PathBuf;
use xui::Theme;
use xui::backend::Event;
use xui::message::{Key, Modifiers};

/// A starter project with the game of [`HUNT`] in it.
pub fn project(label: &str) -> (Fixture, PathBuf) {
    let fixture = Fixture::new(label);
    let root = fixture.starter();
    std::fs::write(root.join("src/main.rv"), HUNT).unwrap();
    (fixture, root)
}

/// Runs `step` in a window that debugs the project.
pub fn debugging(label: &str, step: impl FnOnce(&Driver<'_, '_>) + 'static) {
    let (fixture, root) = project(label);
    drive(
        Theme::light(),
        fixture.config(Some(&root)),
        move |d: &Driver| {
            d.checked();
            d.send(Msg::Do(Cmd::Debug));
            step(d);
        },
    );
}

pub fn panel(d: &Driver, message: DebuggerMsg) {
    d.send(Msg::Debugger(message));
}

fn sent(d: &Driver) -> Vec<String> {
    d.state().debugger.sent
}

fn last_sent(d: &Driver) -> String {
    sent(d).last().cloned().unwrap_or_default()
}

/// A key the way Windows delivers F10: as a system key.
fn system_key(d: &Driver, key: Key) {
    d.stage.inject(Event::KeyDown {
        key,
        modifiers: Modifiers::NONE,
        repeat: 1,
        system: true,
    });
}

/// The line the caret is on, told by setting a breakpoint there.
fn caret_line(d: &Driver) -> String {
    d.key(Key::F9, true);
    let breakpoints = d.state().breakpoints;
    d.key(Key::F9, true);
    breakpoints.join(", ")
}

/// Puts the keyboard in the editor.
pub fn focus_editor(d: &Driver) {
    d.send(Msg::TabSelected(0));
    d.stage.click(560, 300);
}

#[test]
fn each_stop_is_told_marked_and_gone_to() {
    debugging("dbg-stop", |d| {
        assert!(d.state().panels.contains(&"debugger".to_owned()));
        assert_eq!(d.state().debugger.state, ["Starting…"]);
        d.send(Msg::Snapshot(running()));
        assert_eq!(d.state().debugger.state, ["Running"]);
        assert_eq!(d.state().debugger.marked, None);
        d.send(Msg::Snapshot(caught()));
        let debugger = d.state().debugger;
        assert_eq!(debugger.state, ["Stopped at src/main.rv:36 (breakpoint)"]);
        assert_eq!(debugger.marked.as_deref(), Some("src/main.rv:36"));
        assert_eq!(caret_line(d), "src/main.rv:36");
        d.send(Msg::Snapshot(running()));
        assert_eq!(d.state().debugger.marked, None);
        d.send(Msg::Do(Cmd::Stop));
        assert_eq!(d.state().debugger.state, ["Not debugging"]);
        d.send(Msg::Snapshot(caught()));
        assert_eq!(d.state().debugger.marked, None, "the run has ended");
    });
}

#[test]
fn the_same_stop_again_is_gone_to_only_after_going_on() {
    debugging("dbg-again", |d| {
        d.send(Msg::Snapshot(caught()));
        d.key(Key::UP, true);
        d.send(Msg::Snapshot(caught()));
        assert_eq!(caret_line(d), "src/main.rv:35", "nothing new");
        system_key(d, Key::F10);
        d.send(Msg::Snapshot(caught()));
        assert_eq!(caret_line(d), "src/main.rv:36");
    });
}

#[test]
fn variables_stay_open_and_calls_go_to_their_lines() {
    debugging("dbg-variables", |d| {
        d.send(Msg::Snapshot(caught()));
        let debugger = d.state().debugger;
        assert_eq!(
            debugger.calls,
            ["system catch main.rv:36", "fall main.rv:27"]
        );
        assert_eq!(debugger.call, Some(0));
        assert_eq!(
            debugger.variables,
            [
                "Locals",
                "  ship = #0",
                "  star = #1",
                "Globals",
                "  board  (3 elements)",
                "  score = 0",
            ]
        );
        let board = debugger.variables.iter().position(|r| r.contains("board"));
        panel(d, DebuggerMsg::VariableToggled(board.unwrap(), true));
        assert_eq!(d.state().debugger.variables.len(), 9);
        d.send(Msg::Snapshot(stopped(36, 1)));
        let rows = d.state().debugger.variables;
        assert_eq!(rows.len(), 9, "still open: {rows:?}");
        assert_eq!(rows[8], "  score = 1");
        panel(d, DebuggerMsg::CallChosen(1));
        assert_eq!(last_sent(d), "Select(1)");
        assert_eq!(caret_line(d), "src/main.rv:27");
        let mut caller = snapshot(stopped(36, 1));
        caller.selected = 1;
        d.send(Msg::Snapshot(Box::new(caller)));
        assert_eq!(d.state().debugger.call, Some(1));
    });
}

#[test]
fn watches_are_added_explained_ticked_and_removed() {
    debugging("dbg-watches", |d| {
        d.send(Msg::Snapshot(running()));
        let watch = |text: &str| {
            panel(d, DebuggerMsg::WatchTyped(text.to_owned()));
            panel(d, DebuggerMsg::WatchAdd);
        };
        watch("score");
        assert_eq!(d.state().debugger.watches, ["[ ] score"]);
        assert_eq!(
            last_sent(d),
            r#"Watches([Watch { path: Name("score"), stop: false }])"#
        );
        watch("score +");
        assert!(d.state().debugger.problem.contains("is not expected"));
        watch("score");
        assert_eq!(d.state().debugger.problem, "`score` is watched already");
        watch("#1[Pos].y");
        assert_eq!(d.state().debugger.problem, "");
        watch("board");
        watch("hp");
        d.send(Msg::Snapshot(stopped(37, 1)));
        assert_eq!(
            d.state().debugger.watches,
            [
                "[ ] score = 1",
                "[ ] #1[Pos].y = 186.0",
                "[ ] board = [7, 7, 7]",
                "[ ] hp: there is no `hp`"
            ]
        );
        panel(d, DebuggerMsg::WatchTicked(0, true));
        assert!(last_sent(d).contains(r#"Name("score"), stop: true"#));
        assert_eq!(d.state().debugger.watches[0], "[x] score = 1");
        panel(d, DebuggerMsg::WatchRemove);
        assert_eq!(d.state().debugger.watches.len(), 4, "none is selected");
        // The second row is clicked, and only that one goes.
        watch_tab(d);
        d.stage.click(SECOND_WATCH.0, SECOND_WATCH.1);
        panel(d, DebuggerMsg::WatchRemove);
        assert_eq!(
            d.state().debugger.watches,
            [
                "[x] score = 1",
                "[ ] board = [7, 7, 7]",
                "[ ] hp: there is no `hp`"
            ]
        );
        assert!(!last_sent(d).contains("Pos"), "{}", last_sent(d));
        panel(d, DebuggerMsg::WatchRemoveAll);
        assert!(d.state().debugger.watches.is_empty());
        assert_eq!(last_sent(d), "Watches([])");
    });
}

#[test]
fn entities_are_filtered_and_keep_what_was_opened() {
    debugging("dbg-entities", |d| {
        d.send(Msg::Snapshot(caught()));
        assert_eq!(
            d.state().debugger.entities,
            ["#0   Player, Pos", "#1   Pos, Falling"]
        );
        panel(d, DebuggerMsg::EntityToggled(5, true));
        let open = d.state().debugger.entities;
        assert_eq!(open[2..4], ["  Pos", "    x = 156.0"]);
        d.send(Msg::Snapshot(stopped(36, 1)));
        assert_eq!(d.state().debugger.entities, open);
        // Components are numbered Falling, Player, Pos after "All".
        panel(d, DebuggerMsg::EntityFilter(2));
        assert_eq!(d.state().debugger.entities, ["#0   Player, Pos"]);
        d.send(Msg::Snapshot(running()));
        assert_eq!(d.state().debugger.entities, ["#0   Player, Pos"]);
        panel(d, DebuggerMsg::EntityFilter(0));
        assert_eq!(d.state().debugger.entities, open);
    });
}

#[test]
fn systems_are_listed_and_stopped_at() {
    debugging("dbg-systems", |d| {
        d.send(Msg::Snapshot(running()));
        assert_eq!(
            d.state().debugger.systems,
            [
                "fall|(mut Pos, Falling)|1|24",
                "catch|(Player)|1|61",
                "|(mut Pos, Falling)|1|",
                "show|–||12"
            ]
        );
        panel(d, DebuggerMsg::SystemChosen(2));
        assert_eq!(caret_line(d), "src/main.rv:34");
    });
}

#[test]
fn the_form_says_what_is_wrong_with_a_condition() {
    let (fixture, root) = project("dbg-condition");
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
    debugging("dbg-breakpoints", |d| {
        assert_eq!(sent(d), ["Breakpoints([])", "Watches([])"]);
        d.send(Msg::Snapshot(running()));
        focus_editor(d);
        d.key(Key::F9, true);
        assert!(last_sent(d).starts_with("Breakpoints([Breakpoint { file: \"src/main.rv\""));
        d.send(Msg::Do(Cmd::RemoveBreakpoints));
        assert_eq!(last_sent(d), "Breakpoints([])");
    });
}

#[test]
fn keys_step_from_the_editor_and_from_the_game() {
    debugging("dbg-keys", |d| {
        d.send(Msg::Snapshot(caught()));
        let go = |step: &str| format!("Go({step})");
        for focus in ["editor", "game"] {
            match focus {
                "editor" => focus_editor(d),
                _ => d.send(Msg::FocusGame),
            }
            system_key(d, Key::F10);
            assert_eq!(last_sent(d), go("Over"), "{focus}");
            d.key(Key::F11, true);
            assert_eq!(last_sent(d), go("Into"), "{focus}");
            d.shortcut(Key::F11, false, true);
            assert_eq!(last_sent(d), go("Out"), "{focus}");
            d.key(Key::F5, true);
            assert_eq!(last_sent(d), go("Continue"), "{focus}");
        }
        assert!(!d.state().building, "F5 went on instead of building");
        d.send(Msg::Do(Cmd::Step));
        assert_eq!(last_sent(d), "NextFrame");
        d.send(Msg::Snapshot(running()));
        let before = sent(d).len();
        system_key(d, Key::F10);
        assert_eq!(sent(d).len(), before, "a running game cannot step");
        d.send(Msg::Do(Cmd::Pause));
        assert_eq!(last_sent(d), go("Pause"));
        d.key(Key::F5, true);
        assert!(d.state().building, "F5 runs as before");
        assert_eq!(d.state().debugger.state, ["Not debugging"]);
    });
}

#[test]
fn a_stop_leaves_the_keyboard_where_it_is() {
    debugging("dbg-focus", |d| {
        d.send(Msg::Snapshot(running()));
        d.send(Msg::TabSelected(0));
        watch_tab(d);
        d.stage.click(WATCH_INPUT.0, WATCH_INPUT.1);
        d.send(Msg::Snapshot(caught()));
        d.type_text("score");
        assert!(!d.state().tabs[0].1, "the editor got nothing");
        d.key(Key::RETURN, true);
        assert_eq!(d.state().debugger.watches, ["[ ] score = 0"]);
        // From the game view too.
        d.send(Msg::FocusGame);
        d.send(Msg::Snapshot(stopped(37, 1)));
        d.type_text("x");
        assert!(!d.state().tabs[0].1);
    });
}

#[test]
fn edited_code_makes_the_running_game_older() {
    debugging("dbg-stale", |d| {
        d.send(Msg::Snapshot(running()));
        focus_editor(d);
        d.type_text("x");
        let breakpoints = sent(d);
        d.key(Key::F9, true);
        assert_eq!(sent(d), breakpoints, "its lines are no longer the code's");
        let state = d.state().debugger.state.join(" ");
        assert!(
            state.contains("The running game is older than the code: debug"),
            "{state}"
        );
        d.send(Msg::Do(Cmd::Debug));
        assert_eq!(d.state().debugger.state, ["Starting…"]);
    });
}

#[test]
fn another_target_asks_for_the_pc() {
    let (fixture, root) = project("dbg-target");
    drive(Theme::light(), fixture.config(Some(&root)), |d: &Driver| {
        d.checked();
        d.send(Msg::Do(Cmd::TargetSnes));
        d.shortcut(Key::F5, true, false);
        assert_eq!(d.state().form.as_deref(), Some("Debug"));
        assert_eq!(d.state().debugger.state, ["Not debugging"]);
        d.send(Msg::FormButton(0));
        d.send(Msg::Do(Cmd::TargetPc));
        d.shortcut(Key::F5, true, false);
        assert_eq!(d.state().debugger.state, ["Starting…"]);
    });
}

#[test]
fn settings_without_the_debugger_still_open() {
    let (fixture, root) = project("dbg-old");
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
        d.send(Msg::Do(Cmd::Debug));
        d.send(Msg::Snapshot(failed()));
        let state = d.state().debugger.state;
        let narrow = state.iter().all(|line| line.chars().count() <= 43);
        assert!(narrow, "{state:?}");
    });
    // A side too narrow for the panel's tabs was widened just enough.
    save(&image, "debugger-old-settings");
}

/// Where the Watches tab and its input are.
pub const WATCH_TAB: (i32, i32) = (116, 455);
const WATCH_INPUT: (i32, i32) = (100, 481);
pub const ENTITY_TAB: (i32, i32) = (185, 455);
pub const SYSTEM_TAB: (i32, i32) = (252, 455);
/// The row of the system `catch` in its table.
pub const CATCH_ROW: (i32, i32) = (130, 529);
/// The box under the table of systems.
const SYSTEM_BOX: (i32, i32) = (14, 857);
/// The box of the first watch.
const FIRST_TICK: (i32, i32) = (33, 555);
/// The label of the second watch.
const SECOND_WATCH: (i32, i32) = (100, 577);
/// The button "Step over".
const STEP_OVER: (i32, i32) = (289, 318);
/// A row near the top of the tree of entities.
const ENTITY_ROW: (i32, i32) = (100, 561);
/// The chevron beside the second entity.
pub const ENTITY_CHEVRON: (i32, i32) = (17, 535);
/// The chevron beside `board` while the variables of [`caught`] are shown.
pub const BOARD_CHEVRON: (i32, i32) = (33, 691);

pub fn watch_tab(d: &Driver) {
    d.stage.click(WATCH_TAB.0, WATCH_TAB.1);
}

#[test]
fn the_widgets_are_wired_to_their_commands() {
    debugging("dbg-widgets", |d| {
        d.send(Msg::Snapshot(caught()));
        d.stage.click(STEP_OVER.0, STEP_OVER.1);
        assert_eq!(last_sent(d), "Go(Over)");
        // Opened by a click, and still open in the next snapshot.
        d.stage.click(BOARD_CHEVRON.0, BOARD_CHEVRON.1);
        d.send(Msg::Snapshot(stopped(37, 1)));
        assert_eq!(d.state().debugger.variables.len(), 9);
        watch_tab(d);
        panel(d, DebuggerMsg::WatchTyped("score".to_owned()));
        panel(d, DebuggerMsg::WatchAdd);
        d.stage.click(FIRST_TICK.0, FIRST_TICK.1);
        assert!(last_sent(d).contains("stop: true"), "{}", last_sent(d));
        assert_eq!(d.state().debugger.watches, ["[x] score = 1"]);
        d.stage.click(SYSTEM_TAB.0, SYSTEM_TAB.1);
        d.stage.click(CATCH_ROW.0, CATCH_ROW.1);
        d.stage.click(SYSTEM_BOX.0, SYSTEM_BOX.1);
        assert_eq!(last_sent(d), "BreakOnSystem(1, true)");
        assert_eq!(d.state().debugger.systems[1], "*catch|(Player)|1|61");
    });
}

/// A game with `count` entities after the ship and the star.
fn crowded(count: u16) -> Box<bitstudio::game::debug::Snapshot> {
    let mut snapshot = snapshot(running());
    let star = snapshot.entities[1].components.clone();
    snapshot.entities.extend((2..count).map(|slot| Entity {
        slot,
        components: star.clone(),
    }));
    Box::new(snapshot)
}

#[test]
fn a_long_list_keeps_its_place_and_selection() {
    debugging("dbg-scroll", |d| {
        d.send(Msg::Snapshot(crowded(80)));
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
        assert!(!chosen.starts_with("#2 "), "scrolled: {chosen}");
        d.send(Msg::Snapshot(crowded(90)));
        assert_eq!(d.state().debugger.entity.as_ref(), Some(&chosen));
        d.stage.click(ENTITY_ROW.0, ENTITY_ROW.1);
        d.send(Msg::Tick);
        assert_eq!(d.state().debugger.entity.as_ref(), Some(&chosen));
    });
}
