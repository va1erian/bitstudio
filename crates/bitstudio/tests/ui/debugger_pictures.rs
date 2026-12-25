//! Pictures of the Debugger panel: each tab stopped in code, and an error.

use crate::common::{Driver, drive, save};
use crate::debugger::{
    BOARD_CHEVRON, CATCH_ROW, ENTITY_CHEVRON, ENTITY_TAB, SYSTEM_TAB, focus_editor, panel, project,
    watch_tab,
};
use crate::debugger_game::{caught, running, snapshot, stopped};
use bitstudio::game::debug::Snapshot;
use bitstudio::ui::{Cmd, DebuggerMsg, Msg};
use rivet_machine::MachineError;
use rivet_pc::debug::Reason;
use xui::Theme;
use xui::message::Key;

#[test]
fn every_tab_stopped_in_code() {
    for (name, theme) in [("light", Theme::light()), ("dark", Theme::dark())] {
        for tab in ["variables", "watches", "entities", "systems", "error"] {
            let (fixture, root) = project("dbg-shot");
            let (image, state) = drive(theme, fixture.config(Some(&root)), move |d: &Driver| {
                d.checked();
                d.send(Msg::Do(Cmd::Run));
                d.until("the game", |s| s.frames.is_some_and(|f| f > 80));
                d.send(Msg::Do(Cmd::Debug));
                focus_editor(d);
                d.send(Msg::Snapshot(running()));
                for text in ["score", "#1[Pos].y", "board", "hp"] {
                    panel(d, DebuggerMsg::WatchTyped(text.to_owned()));
                    panel(d, DebuggerMsg::WatchAdd);
                }
                d.send(Msg::Snapshot(stopped(36, 0)));
                panel(d, DebuggerMsg::WatchTicked(0, true));
                for _ in 0..35 {
                    d.key(Key::UP, true);
                }
                d.send(Msg::Snapshot(running()));
                d.send(Msg::Snapshot(caught()));
                match tab {
                    "variables" => {
                        d.stage.click(BOARD_CHEVRON.0, BOARD_CHEVRON.1);
                    }
                    "watches" => watch_tab(d),
                    "entities" => {
                        d.stage.click(ENTITY_TAB.0, ENTITY_TAB.1);
                        d.stage.click(ENTITY_CHEVRON.0, ENTITY_CHEVRON.1);
                    }
                    "systems" => {
                        d.stage.click(SYSTEM_TAB.0, SYSTEM_TAB.1);
                        d.send(Msg::Snapshot(snapshot_with_break()));
                        d.stage.click(CATCH_ROW.0, CATCH_ROW.1);
                    }
                    _ => {
                        focus_editor(d);
                        d.type_text(" ");
                        d.send(Msg::Snapshot(failed()));
                    }
                }
            });
            assert!(state.problems.is_empty(), "{:?}", state.problems);
            save(&image, &format!("debugger-{tab}-{name}"));
        }
    }
}

pub fn failed() -> Box<Snapshot> {
    let mut snapshot = snapshot(caught());
    let error = "index 9 is out of range for `board`, which has 3 elements";
    snapshot.stopped = Some(Reason::Failed(MachineError(error.to_owned())));
    Box::new(snapshot)
}

fn snapshot_with_break() -> Box<Snapshot> {
    let mut snapshot = snapshot(caught());
    snapshot.systems[1].breaks = true;
    Box::new(snapshot)
}
