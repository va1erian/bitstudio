//! The settings on the screen: what is chosen and what a key does there.
//!
//! The arrows, Enter and Escape work whatever they are bound to, so that nobody is
//! locked out of a game by a wrong key.

use super::bindings::Bindings;
use super::input::Stroke;
use super::key_names;
use super::settings::Settings;
use crate::Button;
use winit::keyboard::KeyCode;

/// A line that can be chosen.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Row {
    Crt,
    Whole,
    /// The keys of both players for a button.
    Keys(Button),
    Test,
    Defaults,
    Reset,
    Close,
}

impl Row {
    /// Every row, from the top.
    pub(super) fn all() -> impl Iterator<Item = Row> + Clone {
        [Row::Crt, Row::Whole]
            .into_iter()
            .chain(Button::ALL.map(Row::Keys))
            .chain([Row::Test, Row::Defaults, Row::Reset, Row::Close])
    }

    /// The row `steps` below this one; after the last comes the first.
    fn below(self, steps: usize) -> Row {
        let after = Row::all().cycle().skip_while(|row| *row != self);
        after.skip(1).nth(steps - 1).unwrap_or(self)
    }
}

/// What the next key is for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Mode {
    /// Moving about.
    Choose,
    /// The button of the chosen row.
    Bind,
    /// Nothing: it only lights up.
    Test,
}

/// What became of a key.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Outcome {
    Taken,
    /// It means nothing here, but may to the window.
    Passed,
    /// The game is to begin again.
    Reset,
    Closed,
}

/// The open settings.
pub(super) struct Menu {
    pub(super) row: Row,
    /// Whose key is chosen in a row of keys.
    pub(super) player: usize,
    pub(super) mode: Mode,
    /// The last change could not be written to the file.
    pub(super) unsaved: bool,
}

impl Default for Menu {
    fn default() -> Menu {
        Menu {
            row: Row::Crt,
            player: 0,
            mode: Mode::Choose,
            unsaved: false,
        }
    }
}

impl Menu {
    /// Takes a key and changes `settings` as it asks.
    pub(super) fn stroke(&mut self, stroke: Stroke, settings: &mut Settings) -> Outcome {
        if !stroke.pressed || stroke.synthetic {
            return Outcome::Taken;
        }
        match self.mode {
            Mode::Choose => self.choose(stroke, settings),
            // The Enter that began it may still be held.
            _ if stroke.repeat => Outcome::Taken,
            _ if stroke.code == KeyCode::F1 => Outcome::Closed,
            _ if stroke.code == KeyCode::Escape => {
                self.mode = Mode::Choose;
                Outcome::Taken
            }
            Mode::Bind => self.bind(stroke.code, &mut settings.keys),
            Mode::Test if key_names::name(stroke.code).is_some() => Outcome::Taken,
            Mode::Test => Outcome::Passed,
        }
    }

    fn bind(&mut self, key: KeyCode, keys: &mut Bindings) -> Outcome {
        if let Row::Keys(button) = self.row
            && key_names::name(key).is_some()
        {
            keys.bind(self.player, button, key);
            self.mode = Mode::Choose;
        }
        Outcome::Taken
    }

    fn choose(&mut self, stroke: Stroke, settings: &mut Settings) -> Outcome {
        match stroke.code {
            KeyCode::ArrowDown => self.row = self.row.below(1),
            KeyCode::ArrowUp => self.row = self.row.below(Row::all().count() - 1),
            _ if stroke.repeat => {}
            KeyCode::ArrowLeft | KeyCode::ArrowRight => match self.row {
                Row::Crt | Row::Whole => return self.enter(settings),
                Row::Keys(_) => self.player = 1 - self.player,
                _ => {}
            },
            KeyCode::Enter | KeyCode::NumpadEnter => return self.enter(settings),
            KeyCode::Escape | KeyCode::F1 => return Outcome::Closed,
            _ => return Outcome::Passed,
        }
        Outcome::Taken
    }

    /// Does what the chosen row says.
    fn enter(&mut self, settings: &mut Settings) -> Outcome {
        let look = &mut settings.look;
        match self.row {
            Row::Crt => look.crt = !look.crt,
            Row::Whole => look.whole = !look.whole,
            Row::Keys(_) => self.mode = Mode::Bind,
            Row::Test => self.mode = Mode::Test,
            Row::Defaults => settings.keys = Bindings::default(),
            Row::Reset => return Outcome::Reset,
            Row::Close => return Outcome::Closed,
        }
        Outcome::Taken
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn press(menu: &mut Menu, settings: &mut Settings, code: KeyCode) -> Outcome {
        let stroke = Stroke {
            code,
            pressed: true,
            repeat: false,
            synthetic: false,
        };
        menu.stroke(stroke, settings)
    }

    fn at(row: Row) -> (Menu, Settings) {
        let menu = Menu {
            row,
            ..Menu::default()
        };
        (menu, Settings::default())
    }

    #[test]
    fn the_arrows_reach_every_row_and_go_round() {
        let (mut menu, mut settings) = at(Row::Crt);
        for row in Row::all() {
            assert_eq!(menu.row, row);
            press(&mut menu, &mut settings, KeyCode::ArrowDown);
        }
        assert_eq!(menu.row, Row::Crt);
        press(&mut menu, &mut settings, KeyCode::ArrowUp);
        assert_eq!(menu.row, Row::Close);
        assert_eq!(settings, Settings::default());
    }

    #[test]
    fn the_television_is_switched() {
        let (mut menu, mut settings) = at(Row::Crt);
        for (key, crt) in [(KeyCode::Enter, false), (KeyCode::ArrowRight, true)] {
            press(&mut menu, &mut settings, key);
            assert_eq!(settings.look.crt, crt);
        }
    }

    #[test]
    fn the_next_key_is_bound_unless_it_is_the_windows() {
        let (mut menu, mut settings) = at(Row::Keys(Button::A));
        press(&mut menu, &mut settings, KeyCode::ArrowRight);
        press(&mut menu, &mut settings, KeyCode::Enter);
        let held = Stroke {
            code: KeyCode::Enter,
            pressed: true,
            repeat: true,
            synthetic: false,
        };
        menu.stroke(held, &mut settings);
        press(&mut menu, &mut settings, KeyCode::F5);
        assert_eq!(menu.mode, Mode::Bind);
        press(&mut menu, &mut settings, KeyCode::ArrowUp);
        assert_eq!(menu.mode, Mode::Choose);
        assert_eq!(settings.keys.key(1, Button::A), Some(KeyCode::ArrowUp));
        // The arrows still move about.
        press(&mut menu, &mut settings, KeyCode::ArrowDown);
        assert_eq!(menu.row, Row::Keys(Button::B));

        menu.row = Row::Defaults;
        press(&mut menu, &mut settings, KeyCode::Enter);
        assert_eq!(settings, Settings::default());
    }

    #[test]
    fn escape_goes_back_one_step_at_a_time() {
        for row in [Row::Keys(Button::Up), Row::Test] {
            let (mut menu, mut settings) = at(row);
            press(&mut menu, &mut settings, KeyCode::Enter);
            assert_ne!(menu.mode, Mode::Choose);
            assert_eq!(
                press(&mut menu, &mut settings, KeyCode::Escape),
                Outcome::Taken
            );
            assert_eq!(
                press(&mut menu, &mut settings, KeyCode::Escape),
                Outcome::Closed
            );
            assert_eq!(settings, Settings::default());
        }
    }

    #[test]
    fn f1_closes_whatever_is_going_on() {
        for row in [Row::Crt, Row::Keys(Button::Up), Row::Test] {
            let (mut menu, mut settings) = at(row);
            press(&mut menu, &mut settings, KeyCode::Enter);
            let closed = press(&mut menu, &mut settings, KeyCode::F1);
            assert_eq!(closed, Outcome::Closed, "{row:?}");
        }
    }

    #[test]
    fn the_game_begins_again_from_its_row_and_by_its_key() {
        let (mut menu, mut settings) = at(Row::Reset);
        let asked = press(&mut menu, &mut settings, KeyCode::Enter);
        assert_eq!(asked, Outcome::Reset);
        // The key is the window's, which knows it everywhere.
        let asked = press(&mut menu, &mut settings, KeyCode::F5);
        assert_eq!(asked, Outcome::Passed);
        assert_eq!(settings, Settings::default());
    }

    #[test]
    fn a_test_only_shows_keys() {
        let (mut menu, mut settings) = at(Row::Test);
        press(&mut menu, &mut settings, KeyCode::Enter);
        for key in [KeyCode::Enter, KeyCode::ArrowDown, KeyCode::KeyZ] {
            assert_eq!(press(&mut menu, &mut settings, key), Outcome::Taken);
        }
        assert_eq!((menu.row, menu.mode), (Row::Test, Mode::Test));
        assert_eq!(
            press(&mut menu, &mut settings, KeyCode::F11),
            Outcome::Passed
        );
    }
}
