//! The settings file in the user's configuration folder.

use super::panels::Panels;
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
    /// Where the panels of the window are, once the user moved one.
    pub panels: Option<Panels>,
}

impl Default for Settings {
    fn default() -> Settings {
        Settings {
            recent: Vec::new(),
            theme: ThemeChoice::System,
            target: Target::Pc.id().into(),
            sound: true,
            emulators: BTreeMap::new(),
            panels: None,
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

/// The settings that can be read from `bytes`, and the names of those that
/// cannot.
fn salvage(bytes: &[u8]) -> (Settings, Vec<String>) {
    let table = std::str::from_utf8(bytes)
        .ok()
        .and_then(|text| toml::from_str::<toml::Table>(text).ok());
    let Some(table) = table else {
        return (Settings::default(), vec!["anything".to_owned()]);
    };
    let mut good = toml::Table::new();
    let mut bad = Vec::new();
    for (key, value) in table {
        let mut trial = good.clone();
        trial.insert(key.clone(), value);
        if trial.clone().try_into::<Settings>().is_ok() {
            good = trial;
        } else {
            bad.push(format!("`{key}`"));
        }
    }
    (good.try_into().unwrap_or_default(), bad)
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
        if cfg!(target_arch = "wasm32") {
            // The page stores what is in this folder.
            return SettingsStore::at("/settings/settings.toml");
        }
        let var = |name| std::env::var_os(name).map(PathBuf::from);
        let folder = var("APPDATA")
            .or_else(|| var("XDG_CONFIG_HOME"))
            .or_else(|| var("HOME").map(|home| home.join(".config")));
        SettingsStore {
            path: folder.map(|f| f.join("bitstudio").join("settings.toml")),
        }
    }

    /// Whether no settings were kept yet.
    pub fn is_new(&self) -> bool {
        (self.path.as_ref()).is_some_and(|path| !rivet_files::exists(path))
    }

    /// Reads the settings. A missing file gives the defaults. A file with
    /// mistakes gives what could be read of it, is copied to `.toml.bad`
    /// before anything can overwrite it, and the text returned says so.
    pub fn load(&mut self) -> (Settings, Option<String>) {
        let Some(path) = self.path.clone() else {
            return (Settings::default(), None);
        };
        let bytes = match rivet_files::fs::read(&path) {
            Ok(bytes) => bytes,
            Err(e) if e.kind() == io::ErrorKind::NotFound => return (Settings::default(), None),
            Err(e) => {
                // Unread settings must not be overwritten.
                self.path = None;
                let message = format!("Cannot read the settings {}: {e}", path.display());
                return (Settings::default(), Some(message));
            }
        };
        let (settings, bad) = salvage(&bytes);
        if bad.is_empty() {
            return (settings, None);
        }
        let copy = path.with_extension("toml.bad");
        let kept = match rivet_files::fs::copy(&path, &copy) {
            Ok(_) => "The old file is kept beside it as settings.toml.bad.".to_owned(),
            Err(e) => {
                self.path = None;
                format!("It cannot be copied ({e}), so no settings are saved this time.")
            }
        };
        let message = format!(
            "Could not read {} in the settings file. {kept}\n{}",
            bad.join(", "),
            path.display()
        );
        (settings, Some(message))
    }

    /// Writes the settings, creating the folder. The file is replaced whole, so
    /// that a crash leaves the old settings and never a part of the new ones.
    ///
    /// # Errors
    ///
    /// When the file cannot be written.
    pub fn save(&self, settings: &Settings) -> io::Result<()> {
        let Some(path) = &self.path else {
            return Ok(());
        };
        if let Some(folder) = path.parent() {
            rivet_files::fs::create_dir_all(folder)?;
        }
        let text = toml::to_string(settings).map_err(io::Error::other)?;
        rivet_files::replace(path, text.as_bytes())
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
    fn saving_never_writes_into_the_old_file() {
        let folder = crate::testing::TempFolder::new("settings-whole");
        let file = folder.path().join("settings.toml");
        let store = SettingsStore::at(&file);
        store.save(&Settings::default()).unwrap();
        let old = std::fs::read_to_string(&file).unwrap();
        // Another name for the same file shows what becomes of the old one.
        let kept = folder.path().join("kept");
        std::fs::hard_link(&file, &kept).unwrap();
        let changed = Settings {
            sound: false,
            ..Settings::default()
        };
        store.save(&changed).unwrap();
        assert_ne!(std::fs::read_to_string(&file).unwrap(), old);
        assert_eq!(std::fs::read_to_string(&kept).unwrap(), old);
    }

    #[test]
    fn settings_round_trip_and_a_broken_file_is_reported() {
        let folder = crate::testing::TempFolder::new("settings");
        let mut store = SettingsStore::at(folder.path().join("sub/settings.toml"));
        assert_eq!(store.load(), (Settings::default(), None));
        let mut settings = Settings {
            theme: ThemeChoice::Dark,
            sound: false,
            ..Settings::default()
        };
        settings.emulators.insert("snes".into(), "emu {rom}".into());
        store.save(&settings).unwrap();
        assert_eq!(store.load(), (settings, None));
        let file = folder.path().join("sub/settings.toml");
        let broken = "theme = 3\nsound = false\nrecent = ['a']\n";
        std::fs::write(&file, broken).unwrap();
        let (loaded, problem) = store.load();
        assert_eq!(loaded.theme, ThemeChoice::System);
        assert_eq!(loaded.recent, [PathBuf::from("a")]);
        assert!(!loaded.sound);
        assert!(problem.unwrap().contains("`theme`"));
        store.save(&loaded).unwrap();
        let copy = std::fs::read_to_string(file.with_extension("toml.bad")).unwrap();
        assert_eq!(copy, broken);
        std::fs::write(&file, "not toml [").unwrap();
        assert_eq!(store.load().0, Settings::default());
    }
}
