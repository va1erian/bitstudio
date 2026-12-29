//! The panels docked around the editors, and keeping where the user puts them.

use super::chrome::menu_id;
use super::msg::Cmd;
use super::sound::Faces;
use super::state::Studio;
use super::tab::Page;
use crate::model::panels::{Length, PanelPlace, Panels, Side};
use xui::Dip;
use xui::widget::{DockLength, DockPanelState, DockSide, DockState};

/// The panel with the project's files.
pub(super) const EXPLORER: &str = "explorer";
/// The panel with the running game.
pub(super) const GAME: &str = "game";
/// The panel of the debugger.
pub(super) const DEBUGGER: &str = "debugger";
/// The narrowest side on which the debugger's tabs are all whole.
const DEBUGGER_WIDTH: Dip = Dip(300.0);

impl Studio {
    /// Puts the panels where the settings say.
    pub(super) fn restore_panels(&mut self) {
        if let Some(panels) = &self.settings.panels {
            self.widgets.dock.get().restore(&to_dock(panels));
        }
        self.sync_panels();
    }

    pub(super) fn toggle_panel(&mut self, key: &str) {
        let dock = self.widgets.dock.get();
        dock.set_open(key, !dock.is_open(key));
        if key == DEBUGGER && dock.is_open(key) {
            self.widen_for_debugger();
        }
        self.panels_moved();
    }

    /// Widens the side the debugger is docked on, if a width the user chose
    /// for what was there before would cut it off.
    fn widen_for_debugger(&self) {
        let dock = self.widgets.dock.get();
        let mut state = dock.state();
        let docked = state.panels.iter().find(|panel| panel.key == DEBUGGER);
        let Some(side) = docked.filter(|panel| !panel.floating).map(|p| p.side) else {
            return;
        };
        // In the order of `DockState::extents`.
        let index = match side {
            DockSide::Left => 0,
            DockSide::Right => 1,
            DockSide::Top | DockSide::Bottom => return,
        };
        let extent = &mut state.extents[index];
        if extent.is_some_and(|width| width.value() < DEBUGGER_WIDTH.value()) {
            *extent = Some(DEBUGGER_WIDTH);
            dock.restore(&state);
        }
    }

    /// Opens a panel that has something to show.
    pub(super) fn open_panel(&mut self, key: &str) {
        if !self.widgets.dock.get().is_open(key) {
            self.toggle_panel(key);
        }
    }

    pub(super) fn reset_panels(&mut self) {
        self.widgets.dock.get().reset();
        self.widgets.center.get().reset();
        self.settings.panels = None;
        self.keep_settings();
        self.sync_panels();
    }

    /// Keeps the arrangement after it changed.
    pub(super) fn panels_moved(&mut self) {
        self.settings.panels = Some(from_dock(&self.widgets.dock.get().state()));
        self.keep_settings();
        self.sync_panels();
        // The state of a debugged game is wrapped to the panel's width.
        self.draw_debugger();
    }

    /// The keys of the open panels.
    pub(super) fn open_panels(&self) -> Vec<String> {
        let panels = self.widgets.dock.get().state().panels;
        let open = panels.into_iter().filter(|panel| panel.open);
        open.map(|panel| panel.key).collect()
    }

    /// Shows in the menu which panels are open.
    fn sync_panels(&self) {
        let (menu, dock) = (self.widgets.menu.get(), self.widgets.dock.get());
        menu.set_checked(menu_id(Cmd::ShowExplorer), dock.is_open(EXPLORER));
        menu.set_checked(menu_id(Cmd::ShowGame), dock.is_open(GAME));
        menu.set_checked(menu_id(Cmd::ShowDebugger), dock.is_open(DEBUGGER));
    }

    /// Has the current editor get the keyboard back when the user is done
    /// dragging a panel or a divider.
    pub(super) fn return_focus_from_panels(&self) {
        let home = match self.current_tab().map(|tab| &tab.page) {
            Some(Page::Text(text)) if !text.faces.as_ref().is_some_and(Faces::open) => {
                Some(text.editor.get().id())
            }
            Some(Page::Library(library)) => Some(library.editor.get().id()),
            Some(Page::Wave(wave)) => Some(wave.view.id()),
            Some(Page::Guide(guide)) => Some(guide.id()),
            _ => None,
        };
        if let Some(home) = home {
            self.widgets.dock.get().set_focus_home(home);
        }
    }
}

fn from_dock(state: &DockState) -> Panels {
    let [left, right, top, bottom] = state.extents.map(|extent| extent.map(Dip::value));
    let places = state.panels.iter().map(|panel| PanelPlace {
        key: panel.key.clone(),
        open: panel.open,
        floating: panel.floating,
        side: match panel.side {
            DockSide::Left => Side::Left,
            DockSide::Right => Side::Right,
            DockSide::Top => Side::Top,
            DockSide::Bottom => Side::Bottom,
        },
        length: match panel.length {
            DockLength::Fit => Length::Fit,
            DockLength::Fixed(length) => Length::Fixed(length.value()),
            DockLength::Fill(weight) => Length::Fill(weight),
        },
        float: panel.float.map(Dip::value),
    });
    Panels {
        left,
        right,
        top,
        bottom,
        places: places.collect(),
    }
}

/// The settings file may say anything: the area leaves out what it cannot use.
fn to_dock(panels: &Panels) -> DockState {
    let places = panels.places.iter().map(|place| DockPanelState {
        key: place.key.clone(),
        open: place.open,
        floating: place.floating,
        side: match place.side {
            Side::Left => DockSide::Left,
            Side::Right => DockSide::Right,
            Side::Top => DockSide::Top,
            Side::Bottom => DockSide::Bottom,
        },
        length: match place.length {
            Length::Fit => DockLength::Fit,
            Length::Fixed(length) => DockLength::Fixed(Dip(length)),
            Length::Fill(weight) => DockLength::Fill(weight),
        },
        float: place.float.map(Dip),
    });
    DockState {
        panels: places.collect(),
        extents: [panels.left, panels.right, panels.top, panels.bottom]
            .map(|extent| extent.map(Dip)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_arrangement_survives_the_settings_file() {
        let panel = |key: &str, side, length| DockPanelState {
            key: key.to_owned(),
            open: key == EXPLORER,
            floating: key == GAME,
            side,
            length,
            float: [Dip(1.0), Dip(2.5), Dip(300.0), Dip(200.0)],
        };
        let state = DockState {
            panels: vec![
                panel(GAME, DockSide::Bottom, DockLength::Fixed(Dip(120.0))),
                panel(EXPLORER, DockSide::Right, DockLength::Fill(0.5)),
                panel("x", DockSide::Top, DockLength::Fit),
            ],
            extents: [None, Some(Dip(333.0)), None, Some(Dip(90.0))],
        };
        let text = toml::to_string(&from_dock(&state)).unwrap();
        let read: Panels = toml::from_str(&text).unwrap();
        assert_eq!(to_dock(&read), state, "{text}");
    }
}
