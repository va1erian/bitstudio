//! `rivet.toml`, the file that makes a folder a project.

use rivet_compiler::MAX_ENTITIES;
use serde::{Deserialize, Serialize};

/// The settings of a project.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Manifest {
    /// The game's title. It is also the name of the built files.
    pub title: String,
    /// Who made it.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub author: String,
    /// How many entities can exist at once.
    #[serde(default = "default_entities")]
    pub entities: u16,
}

/// Titles can be longer than the names file systems allow.
const MAX_FILE_NAME: usize = 64;

fn default_entities() -> u16 {
    128
}

impl Manifest {
    /// The settings of a new project.
    pub fn new(title: &str) -> Manifest {
        Manifest {
            title: title.to_owned(),
            author: String::new(),
            entities: default_entities(),
        }
    }

    /// Reads the text of a `rivet.toml`.
    ///
    /// # Errors
    ///
    /// What is wrong with it, for people.
    pub fn parse(text: &str) -> Result<Manifest, String> {
        let manifest: Manifest = toml::from_str(text).map_err(|e| e.to_string())?;
        if manifest.title.trim().is_empty() {
            return Err("`title` is empty".into());
        }
        if !(1..=MAX_ENTITIES).contains(&manifest.entities) {
            return Err(format!("`entities` goes from 1 to {MAX_ENTITIES}"));
        }
        Ok(manifest)
    }

    /// The text of the `rivet.toml` with these settings.
    pub fn to_text(&self) -> String {
        let text = toml::to_string(self);
        text.expect("strings and numbers can always be written")
    }

    /// The name of the built files: the title in lower case, with a `-` for
    /// everything that is not a letter or a digit.
    pub fn file_name(&self) -> String {
        let lower = self.title.to_lowercase();
        let words = lower.split(|c: char| !c.is_ascii_alphanumeric());
        let words: Vec<&str> = words.filter(|w| !w.is_empty()).collect();
        let name: String = words.join("-").chars().take(MAX_FILE_NAME).collect();
        if name.is_empty() { "game".into() } else { name }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn manifests_round_trip() {
        let mut manifest = Manifest::new("Brick \"Storm\" 2!");
        manifest.author = "Someone".into();
        assert_eq!(Manifest::parse(&manifest.to_text()), Ok(manifest.clone()));
        assert_eq!(manifest.file_name(), "brick-storm-2");
        assert_eq!(Manifest::new("é").file_name(), "game");
        assert_eq!(Manifest::new(&"A".repeat(300)).file_name().len(), 64);
    }

    #[test]
    fn mistakes_are_reported() {
        for (text, part) in [
            ("", "title"),
            ("title = ' '", "empty"),
            ("title = 'A'\nentities = 0", "from 1"),
            ("title = 'A'\nentities = 513", "from 1"),
            ("title = 'A'\nspeed = 1", "speed"),
        ] {
            let problem = Manifest::parse(text).expect_err(text);
            assert!(problem.contains(part), "{text}: {problem}");
        }
    }
}
