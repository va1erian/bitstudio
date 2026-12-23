//! The settings file in the user's configuration folder.

use rivet_project::Target;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::io;
use std::path::{Path, PathBuf};

/// How many recent projects are remembered.
const RECENT: usize = 8;

/// The look of the window.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ThemeChoice {
    /// Keep what the window was opened with.
    #[default]
    System,
    /// Light.
    Light,
    /// Dark.
    Dark,
}

/// What the IDE remembers between runs.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    /// Project folders, the newest first.
    pub recent: Vec<PathBuf>,
    /// The theme chosen in the View menu.
    pub theme: ThemeChoice,
    /// The machine games are run on: a `Target::id`.
    pub target: String,
    /// Whether the running game makes sound.
    pub sound: bool,
    /// The command line that opens a ROM, by `Target::id`.
    pub emulators: BTreeMap<String, String>,
}

impl Default for Settings {
    fn default() -> Settings {
        Settings {
            recent: Vec::new(),
            theme: ThemeChoice::System,
            target: Target::Pc.id().into(),
            sound: true,
            emulators: BTreeMap::new(),
        }
    }
}

impl Settings {
    /// Puts `folder` first among the recent projects.
    pub fn remember(&mut self, folder: &Path) {
        self.recent.retain(|known| known != folder);
        self.recent.insert(0, folder.to_owned());
        self.recent.truncate(RECENT);
    }
}

/// Where the settings are kept. Without a path they last only while the
/// program runs, which is what tests want.
#[derive(Clone, Debug, Default)]
pub struct SettingsStore {
    path: Option<PathBuf>,
}

impl SettingsStore {
    /// Settings kept in the file at `path`.
    pub fn at(path: impl Into<PathBuf>) -> SettingsStore {
        SettingsStore {
            path: Some(path.into()),
        }
    }

    /// The user's own settings file, or none when there is no home folder.
    pub fn user() -> SettingsStore {
        let var = |name| std::env::var_os(name).map(PathBuf::from);
        let folder = var("APPDATA")
            .or_else(|| var("XDG_CONFIG_HOME"))
            .or_else(|| var("HOME").map(|home| home.join(".config")));
        SettingsStore {
            path: folder.map(|f| f.join("mdstudio").join("settings.toml")),
        }
    }

    /// Reads the settings. A missing file gives the defaults; a broken one
    /// gives the defaults and says what is wrong.
    pub fn load(&self) -> (Settings, Option<String>) {
        let Some(path) = &self.path else {
            return (Settings::default(), None);
        };
        let problem = |e: &dyn std::fmt::Display| {
            let message = format!("cannot read the settings {}: {e}", path.display());
            (Settings::default(), Some(message))
        };
        match std::fs::read_to_string(path) {
            Ok(text) => match toml::from_str(&text) {
                Ok(settings) => (settings, None),
                Err(e) => problem(&e),
            },
            Err(e) if e.kind() == io::ErrorKind::NotFound => (Settings::default(), None),
            Err(e) => problem(&e),
        }
    }

    /// Writes the settings, creating the folder.
    ///
    /// # Errors
    ///
    /// When the file cannot be written.
    pub fn save(&self, settings: &Settings) -> io::Result<()> {
        let Some(path) = &self.path else {
            return Ok(());
        };
        if let Some(folder) = path.parent() {
            std::fs::create_dir_all(folder)?;
        }
        let text = toml::to_string(settings).map_err(io::Error::other)?;
        std::fs::write(path, text)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recent_projects_move_to_the_front_without_repeats() {
        let mut settings = Settings::default();
        for i in 0..10 {
            settings.remember(Path::new(&format!("p{i}")));
        }
        settings.remember(Path::new("p5"));
        assert_eq!(settings.recent.len(), RECENT);
        assert_eq!(settings.recent[0], Path::new("p5"));
        assert_eq!(
            settings
                .recent
                .iter()
                .filter(|p| *p == Path::new("p5"))
                .count(),
            1
        );
    }

    #[test]
    fn settings_round_trip_and_a_broken_file_is_reported() {
        let folder = crate::testing::TempFolder::new("settings");
        let store = SettingsStore::at(folder.path().join("sub/settings.toml"));
        assert_eq!(store.load(), (Settings::default(), None));
        let mut settings = Settings {
            theme: ThemeChoice::Dark,
            sound: false,
            ..Settings::default()
        };
        settings.emulators.insert("snes".into(), "emu {rom}".into());
        store.save(&settings).unwrap();
        assert_eq!(store.load(), (settings, None));
        std::fs::write(folder.path().join("sub/settings.toml"), "theme = 3").unwrap();
        let (loaded, problem) = store.load();
        assert_eq!(loaded, Settings::default());
        assert!(problem.unwrap().contains("settings.toml"));
    }
}
