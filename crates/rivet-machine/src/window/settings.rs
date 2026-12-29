//! What the player chose, and the file that keeps it.
//!
//! The file has a line `name = value` for each choice. Lines that make no sense
//! are passed over: a player who edits the file loses only what is wrong in it.

use super::bindings::Bindings;
use super::key_names;
use crate::Button;
use crate::saved::{missing, places_beside, replace};
use rivet_screen::Look;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

/// The value of a button without a key.
const NO_KEY: &str = "none";

/// How a game is played and shown.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct Settings {
    pub(super) keys: Bindings,
    pub(super) look: Look,
}

impl Settings {
    fn to_text(&self) -> String {
        let on = |value| if value { "on" } else { "off" };
        let mut text = format!(
            "crt = {}\nwhole = {}\n",
            on(self.look.crt),
            on(self.look.whole)
        );
        for player in [0, 1] {
            for button in Button::ALL {
                let key = self.keys.key(player, button).and_then(key_names::name);
                let (name, key) = (button.name(), key.unwrap_or(NO_KEY));
                text += &format!("player{}.{name} = {key}\n", player + 1);
            }
        }
        text
    }

    fn from_text(text: &str) -> Settings {
        let mut settings = Settings::default();
        for line in text.lines() {
            if let Some((name, value)) = line.split_once('=') {
                settings.take(name.trim(), value.trim());
            }
        }
        settings
    }

    fn take(&mut self, name: &str, value: &str) {
        let switch = match name {
            "crt" => &mut self.look.crt,
            "whole" => &mut self.look.whole,
            _ => return self.take_key(name, value),
        };
        match value {
            "on" => *switch = true,
            "off" => *switch = false,
            _ => {}
        }
    }

    fn take_key(&mut self, name: &str, value: &str) {
        let (player, button) = match name.split_once('.') {
            Some(("player1", button)) => (0, button),
            Some(("player2", button)) => (1, button),
            _ => return,
        };
        let key = key_names::named(value);
        if let Some(button) = Button::from_name(button)
            && (key.is_some() || value == NO_KEY)
        {
            self.keys.set(player, button, key);
        }
    }
}

/// The file with the settings of a game, in the first of some places that takes it.
#[derive(Clone, Debug)]
pub struct SettingsFile {
    places: Vec<PathBuf>,
}

impl SettingsFile {
    /// The file `path`.
    pub fn at(path: impl Into<PathBuf>) -> SettingsFile {
        SettingsFile {
            places: vec![path.into()],
        }
    }

    /// `<program>.settings` beside a program, or in the user's folder for the data
    /// of programs when that cannot be written.
    pub fn beside(program: &Path) -> SettingsFile {
        SettingsFile {
            places: places_beside(program, "settings"),
        }
    }

    /// What was written last. Without a file that can be read all is as usual: a
    /// game is not held back for that.
    pub(super) fn read(&self) -> Settings {
        let written = |place: &&PathBuf| {
            let data = rivet_files::fs::metadata(place).ok()?;
            Some(data.modified().unwrap_or(SystemTime::UNIX_EPOCH))
        };
        let there = self.places.iter().filter(|place| written(place).is_some());
        // Of two as old, the one of the earlier place.
        let Some(place) = there.rev().max_by_key(written) else {
            return Settings::default();
        };
        match rivet_files::fs::read(place) {
            Ok(bytes) => Settings::from_text(&String::from_utf8_lossy(&bytes)),
            Err(e) => {
                if !missing(&e) {
                    eprintln!("cannot read the settings {}: {e}", place.display());
                }
                Settings::default()
            }
        }
    }

    /// Keeps `settings` for the next time.
    ///
    /// # Errors
    ///
    /// When no place takes them, for people.
    pub(super) fn write(&self, settings: &Settings) -> Result<(), String> {
        let text = settings.to_text();
        let mut problem = Ok(());
        for place in &self.places {
            match replace(place, text.as_bytes()) {
                Ok(()) => return Ok(()),
                Err(e) => {
                    problem = Err(format!("cannot save settings to {}: {e}", place.display()));
                }
            }
        }
        problem
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use winit::keyboard::KeyCode;

    fn changed() -> Settings {
        let mut settings = Settings::default();
        settings.look.crt = false;
        settings.keys.bind(0, Button::A, KeyCode::Space);
        // Player two has no key for Start, so now Q is on nothing.
        settings.keys.bind(1, Button::Start, KeyCode::KeyQ);
        settings
    }

    #[test]
    fn settings_come_back_from_the_first_place_that_takes_them() {
        let root = std::env::temp_dir().join(format!("rivet-settings-{}", std::process::id()));
        std::fs::create_dir_all(&root).unwrap();
        // A file where a folder should be: nothing can be written in there.
        std::fs::write(root.join("blocked"), "").unwrap();
        let blocked = root.join("blocked/game.settings");
        let file = SettingsFile {
            places: vec![blocked.clone(), root.join("own/game.settings")],
        };
        assert_eq!(file.read(), Settings::default());
        assert_eq!(file.write(&changed()), Ok(()));
        assert_eq!(file.read(), changed());
        let problem = SettingsFile::at(blocked).write(&changed()).unwrap_err();
        assert!(problem.contains("game.settings"), "{problem}");
        std::fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn lines_that_make_no_sense_are_passed_over() {
        let text = "crt = maybe\n= =\nplayer3.a = X\nplayer1.jump = X\nplayer1.b = Escape\n\
                    \u{fffd}\nwhole=off\r\nplayer1.a = K";
        let mut wanted = Settings::default();
        wanted.look.whole = false;
        wanted.keys.bind(0, Button::A, KeyCode::KeyK);
        assert_eq!(Settings::from_text(text), wanted);
    }
}
