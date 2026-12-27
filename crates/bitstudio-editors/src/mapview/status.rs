//! What the status bar says.

use rivet_assets::Map;
use xui_core::widget::StatusBar;

use super::state::State;
use crate::map::Tool;

pub(super) fn write_status<M: 'static>(status: &StatusBar<M>, state: &State) {
    let document = &state.editor.document;
    let map = document.map();
    let (at, tool) = match state.editor.tool {
        Tool::Things => (thing_at(state), things(state)),
        Tool::Camera => (camera(state), alive(state)),
        _ => (cell_at(state), stamp(state)),
    };
    status.set_text(0, &at);
    status.set_text(1, &format!("Map {} x {}", map.width, map.height));
    status.set_text(2, &tool);
    let dirty = if document.is_dirty() {
        "Unsaved changes"
    } else {
        ""
    };
    // "Saved" stops being true with the next change.
    let message = state
        .message
        .as_deref()
        .filter(|&message| message != "Saved" || !document.is_dirty());
    status.set_text(3, message.unwrap_or(dirty));
}

fn cell_at(state: &State) -> String {
    let document = &state.editor.document;
    let at = state
        .hover
        .and_then(|cell| document.get(cell).map(|tile| (cell, tile)));
    match at {
        Some(((x, y), Map::EMPTY)) => format!("Cell {x}, {y}: empty"),
        Some(((x, y), tile)) => format!("Cell {x}, {y}: tile {tile}"),
        None => String::new(),
    }
}

fn stamp(state: &State) -> String {
    let stamp = &state.editor.stamp;
    if (stamp.width(), stamp.height()) != (1, 1) {
        return format!("Stamp: {} x {} tiles", stamp.width(), stamp.height());
    }
    match stamp.tile(0, 0) {
        Map::EMPTY => "Stamp: empty".to_string(),
        tile => format!("Stamp: tile {tile}"),
    }
}

/// The place under the pointer, and the thing there.
fn thing_at(state: &State) -> String {
    if state.hover.is_none() {
        return String::new();
    }
    let (x, y) = state.map.spot();
    let things = &state.editor.document.map().things;
    match state.level.hover.and_then(|index| things.get(index)) {
        Some(thing) => format!("{x}, {y}: {}", thing.spec.kind),
        None => format!("{x}, {y}"),
    }
}

/// What is wrong with the thing in the fields, or how many there are.
fn things(state: &State) -> String {
    let problem = state
        .target()
        .and_then(|thing| state.level.catalog.problem(&thing.spec));
    let count = state.editor.document.map().things.len();
    problem.unwrap_or_else(|| match count {
        1 => "1 thing".to_string(),
        _ => format!("{count} things"),
    })
}

fn camera(state: &State) -> String {
    let map = state.editor.document.map();
    let (x, y) = state.level.screen(map, state.guide).at;
    format!("Camera at {x}, {y}")
}

fn alive(state: &State) -> String {
    let (there, all) = state.alive();
    format!("{there} of {all} things are there")
}
