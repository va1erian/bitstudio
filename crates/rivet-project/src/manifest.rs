//! `rivet.toml`, the file that makes a folder a project.

use crate::targets::{self, Targets};
use rivet_compiler::{Canvas, Font, MAX_ENTITIES, Rate};
use rivet_mir::{Kind, Target};
use serde::{Deserialize, Serialize};
use std::ops::Range;
use toml::Spanned;
use toml_edit::{DocumentMut, Item, Value};

/// The settings of a project.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Manifest {
    /// The game's title. It is also the name of the built files.
    pub title: String,
    /// Who made it.
    pub author: String,
    /// Whether it is a 2D or a 3D project, and the machines it is for.
    pub targets: Targets,
    /// How many entities can exist at once.
    pub entities: u16,
    /// How often there is a new picture. Only 3D projects can choose.
    pub rate: Rate,
    /// Whether consoles keep the pictures packed. Only 2D projects can choose.
    pub pack_pictures: bool,
    /// The letters.
    pub font: Font,
    /// The bitmap to draw into. Only 2D projects have one.
    pub canvas: Option<Canvas>,
}

/// The settings as the file has them.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Written {
    title: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    author: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    kind: Option<Spanned<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    targets: Option<Spanned<Vec<Spanned<String>>>>,
    #[serde(default = "default_entities")]
    entities: u16,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    rate: Option<Spanned<Rate>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pack_pictures: Option<Spanned<bool>>,
    #[serde(default, skip_serializing_if = "is_default")]
    font: Font,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    canvas: Option<Spanned<Canvas>>,
}

impl Written {
    /// The kind of the project and its machines, or a mistake with its place.
    fn targets(&self) -> Result<Targets, (Range<usize>, String)> {
        let kind = match &self.kind {
            Some(id) => Kind::from_id(id.get_ref())
                .ok_or_else(|| (id.span(), "`kind` is \"2d\" or \"3d\"".to_owned()))?,
            None => Kind::default(),
        };
        let Some(written) = &self.targets else {
            return Ok(Targets::all(kind));
        };
        let machine = |id: &Spanned<String>| {
            let wrong = || {
                let (id, kind_id) = (id.get_ref(), kind.id());
                let known = targets::ids(kind.targets());
                format!("`{id}` is no target of a {kind_id} project; there are {known}")
            };
            kind.target(id.get_ref())
                .ok_or_else(|| (id.span(), wrong()))
        };
        let wanted: Vec<Target> = written
            .get_ref()
            .iter()
            .map(machine)
            .collect::<Result<_, _>>()?;
        Targets::only(kind, &wanted).ok_or_else(|| (written.span(), "`targets` is empty".into()))
    }

    fn manifest(self) -> Result<Manifest, (Range<usize>, String)> {
        let targets = self.targets()?;
        let wrong = match (targets.kind(), &self.canvas, &self.rate) {
            (Kind::Space, Some(canvas), _) => {
                Some((canvas.span(), "a 3D project has no `[canvas]`"))
            }
            (Kind::Flat, _, Some(rate)) => Some((rate.span(), "a 2D project has no `rate`")),
            _ => None,
        };
        let wrong = wrong.or_else(|| {
            let pack = self.pack_pictures.as_ref();
            let pack = pack.filter(|_| targets.kind() == Kind::Space)?;
            Some((pack.span(), "a 3D project has no `pack_pictures`"))
        });
        if let Some((place, message)) = wrong {
            return Err((place, message.into()));
        }
        Ok(Manifest {
            title: self.title,
            author: self.author,
            targets,
            entities: self.entities,
            rate: self.rate.map(Spanned::into_inner).unwrap_or_default(),
            pack_pictures: self.pack_pictures.is_some_and(Spanned::into_inner),
            font: self.font,
            canvas: self.canvas.map(Spanned::into_inner),
        })
    }
}

/// What is wrong with a `rivet.toml`.
pub(crate) struct Mistake {
    /// The bytes it is about, when they are known.
    pub place: Option<Range<usize>>,
    pub message: String,
}

impl Mistake {
    fn of_all(message: String) -> Mistake {
        Mistake {
            place: None,
            message,
        }
    }
}

/// A value that is written, which has no place yet.
fn unplaced<T>(value: T) -> Spanned<T> {
    Spanned::new(0..0, value)
}

/// Titles can be longer than the names file systems allow.
const MAX_FILE_NAME: usize = 64;

fn default_entities() -> u16 {
    128
}

fn is_default(font: &Font) -> bool {
    *font == Font::default()
}

impl Manifest {
    /// The settings of a new project. One in 3D has 30 pictures a second on consoles, which
    /// leaves them time for twice as much in each.
    pub fn new(title: &str, kind: Kind) -> Manifest {
        Manifest {
            title: title.to_owned(),
            author: String::new(),
            targets: Targets::all(kind),
            entities: default_entities(),
            rate: match kind {
                Kind::Flat => Rate::default(),
                Kind::Space => Rate::Half,
            },
            pack_pictures: false,
            font: Font::default(),
            canvas: None,
        }
    }

    /// Reads the text of a `rivet.toml`.
    ///
    /// # Errors
    ///
    /// What is wrong with it, for people.
    pub fn parse(text: &str) -> Result<Manifest, String> {
        Manifest::read(text).map_err(|mistake| match mistake.place {
            Some(place) => {
                let line = text[..place.start].matches('\n').count() + 1;
                format!("line {line}: {}", mistake.message)
            }
            None => mistake.message,
        })
    }

    /// The same, with the place of a mistake apart from what it is.
    pub(crate) fn read(text: &str) -> Result<Manifest, Mistake> {
        let written: Written = toml::from_str(text).map_err(|e| {
            // One that is not there is missing at the beginning.
            let place = e.span().unwrap_or(0..0);
            let mut message = e.message().to_owned();
            // One about a value does not name its setting.
            if message.starts_with("invalid") {
                let line = text[..place.start].matches('\n').count();
                let line = text.lines().nth(line).unwrap_or_default().trim();
                message = format!("{message} in `{line}`");
            }
            Mistake {
                place: Some(place),
                message,
            }
        })?;
        let manifest = written.manifest().map_err(|(place, message)| Mistake {
            place: Some(place),
            message,
        })?;
        if manifest.title.trim().is_empty() {
            return Err(Mistake::of_all("`title` is empty".into()));
        }
        if !(1..=MAX_ENTITIES).contains(&manifest.entities) {
            let message = format!("`entities` goes from 1 to {MAX_ENTITIES}");
            return Err(Mistake::of_all(message));
        }
        Ok(manifest)
    }

    /// The text of the `rivet.toml` with these settings.
    pub fn to_text(&self) -> String {
        let text = toml::to_string(&self.written());
        text.expect("strings and numbers can always be written")
    }

    /// What the file says. What goes without saying is left out.
    fn written(&self) -> Written {
        let kind = self.targets.kind();
        let ids = || {
            let targets = self.targets.list().iter();
            targets.map(|t| unplaced(t.id().to_owned())).collect()
        };
        Written {
            title: self.title.clone(),
            author: self.author.clone(),
            kind: (kind != Kind::default()).then(|| unplaced(kind.id().to_owned())),
            targets: (!self.targets.are_all()).then(|| unplaced(ids())),
            entities: self.entities,
            rate: (self.rate != Rate::default()).then(|| unplaced(self.rate)),
            pack_pictures: self.pack_pictures.then(|| unplaced(true)),
            font: self.font.clone(),
            canvas: self.canvas.clone().map(unplaced),
        }
    }

    /// `old`, a `rivet.toml`, with these settings put into it: its comments
    /// and layout stay.
    ///
    /// # Errors
    ///
    /// When `old` is not TOML.
    pub fn edit(&self, old: &str) -> Result<String, String> {
        let mut document: DocumentMut = old.parse().map_err(|e| format!("{e}"))?;
        set(&mut document, "title", self.title.as_str().into());
        if !self.author.is_empty() || document.contains_key("author") {
            set(&mut document, "author", self.author.as_str().into());
        }
        if self.entities != default_entities() || document.contains_key("entities") {
            set(&mut document, "entities", i64::from(self.entities).into());
        }
        // The rest is only written anew if it changed, so that the notes inside it
        // stay.
        let before = Manifest::parse(old).ok();
        let same_rate = before.as_ref().map(|m| m.rate) == Some(self.rate);
        let same_pack = before.as_ref().map(|m| m.pack_pictures) == Some(self.pack_pictures);
        let same_font = before.as_ref().map(|m| &m.font) == Some(&self.font);
        let same_canvas = before.as_ref().map(|m| &m.canvas) == Some(&self.canvas);
        let same_targets = before.as_ref().map(|m| &m.targets) == Some(&self.targets);
        let new: DocumentMut = self.to_text().parse().map_err(|e| format!("{e}"))?;
        for (key, same) in [
            ("kind", same_targets),
            ("targets", same_targets),
            ("rate", same_rate),
            ("pack_pictures", same_pack),
            ("font", same_font),
            ("canvas", same_canvas),
        ] {
            match new.get(key) {
                _ if same => {}
                Some(item) => document[key] = item.clone(),
                None => {
                    document.remove(key);
                }
            }
        }
        Ok(document.to_string())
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

/// Gives `key` a new value, keeping the spaces and comment around the old one.
fn set(document: &mut DocumentMut, key: &str, mut value: Value) {
    match document.get_mut(key).and_then(Item::as_value_mut) {
        Some(old) => {
            *value.decor_mut() = old.decor().clone();
            *old = value;
        }
        None => document[key] = Item::Value(value),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rivet_compiler::Ink;

    #[test]
    fn manifests_round_trip() {
        let mut manifest = Manifest::new("Brick \"Storm\" 2!", Kind::Flat);
        manifest.author = "Someone".into();
        assert_eq!(Manifest::parse(&manifest.to_text()), Ok(manifest.clone()));
        assert_eq!(manifest.file_name(), "brick-storm-2");
        assert_eq!(Manifest::new("é", Kind::Flat).file_name(), "game");
        assert_eq!(
            Manifest::new(&"A".repeat(300), Kind::Flat)
                .file_name()
                .len(),
            64
        );
    }

    #[test]
    fn editing_keeps_comments() {
        let old = "# my notes\ntitle = \"A\" # the name\n\n# room for stars\nentities = 200\n";
        let mut manifest = Manifest::parse(old).unwrap();
        manifest.title = "B".into();
        manifest.author = "Someone".into();
        let new = manifest.edit(old).unwrap();
        for part in [
            "# my notes",
            "\"B\" # the name",
            "# room for stars",
            "Someone",
        ] {
            assert!(new.contains(part), "{new}");
        }
        assert_eq!(Manifest::parse(&new), Ok(manifest));
        assert!(Manifest::new("A", Kind::Flat).edit("title = [").is_err());
    }

    #[test]
    fn the_font_and_the_canvas_are_read_and_kept() {
        let old = "title = \"A\"\n\n[font]\nletters = 100 # for the menu\n\n\
                   [canvas]\nwidth = 16\nheight = 8\ninks = [\n  \"#Ff8000\", # orange\n]\n";
        let mut manifest = Manifest::parse(old).unwrap();
        assert_eq!(manifest.font.letters, Some(100));
        let canvas = manifest.canvas.as_ref().expect("a canvas");
        assert_eq!(canvas.inks, [Ink([255, 128, 0])]);
        assert_eq!(manifest.edit(old).as_deref(), Ok(old));
        assert_eq!(Manifest::parse(&manifest.to_text()), Ok(manifest.clone()));
        manifest.font.file = Some("gfx/font.png".into());
        manifest.canvas = None;
        let new = manifest.edit(old).unwrap();
        assert_eq!(Manifest::parse(&new), Ok(manifest), "{new}");
    }

    #[test]
    fn mistakes_in_the_tables_are_reported_with_their_line() {
        for (table, part) in [
            ("[font]\nletters = -1", "letters"),
            ("[font]\nsize = 1", "size"),
            ("[canvas]\nwidth = 8\nheight = 8", "inks"),
            (
                "[canvas]\nwidth = 8\nheight = 8\ninks = [\"red\"]",
                "#rrggbb",
            ),
            (
                "[canvas]\nwidth = 8\nheight = 8\ninks = [\"#12345g\"]",
                "#rrggbb",
            ),
            (
                "[canvas]\nwidth = 8\nheight = 8\ninks = [\"#1234é\"]",
                "#rrggbb",
            ),
            (
                "[canvas]\nwidth = 8\nheight = 8\ninks = []\ndepth = 2",
                "depth",
            ),
        ] {
            let text = format!("title = 'A'\n{table}");
            let problem = Manifest::parse(&text).expect_err(table);
            assert!(
                problem.contains(part) && problem.contains("line "),
                "{problem}"
            );
        }
    }

    #[test]
    fn projects_are_2d_for_every_machine_unless_they_say_so() {
        let targets = |text: &str| Manifest::parse(text).map(|m| m.targets);
        assert_eq!(targets("title = 'A'"), Ok(Targets::all(Kind::Flat)));
        let space = "title = 'A'\nkind = '3d'";
        assert_eq!(targets(space), Ok(Targets::all(Kind::Space)));
        let some = targets("title = 'A'\ntargets = ['snes', 'pc', 'snes']").unwrap();
        assert_eq!(some.list(), [Target::Pc, Target::Snes]);
        assert_eq!(some.first(), Target::Pc);
        assert_eq!(some.named("snes"), Ok(Target::Snes));
        let problem = some.named("md").expect_err("left out");
        assert_eq!(
            problem,
            "this project is not for `md`, but for `pc`, `snes`"
        );
    }

    #[test]
    fn the_targets_are_kept_and_changed() {
        let old = "title = \"A\"\nkind = \"3d\" # with depth\n\
                   targets = [\n  \"ps1\", # for the shelf\n]\n";
        let mut manifest = Manifest::parse(old).unwrap();
        assert_eq!(manifest.targets.list(), [Target::Ps1]);
        assert_eq!(manifest.edit(old).as_deref(), Ok(old));
        for targets in [Targets::all(Kind::Space), Targets::all(Kind::Flat)] {
            manifest.targets = targets;
            let new = manifest.edit(old).unwrap();
            assert_eq!(Manifest::parse(&new), Ok(manifest.clone()), "{new}");
            assert_eq!(Manifest::parse(&manifest.to_text()), Ok(manifest.clone()));
        }
    }

    #[test]
    fn the_rate_is_kept_and_changed() {
        let old = "title = \"A\"\nkind = \"3d\"\nrate = 30 # for the console\n";
        let mut manifest = Manifest::parse(old).unwrap();
        assert_eq!(manifest.rate, Rate::Half);
        assert_eq!(manifest.edit(old).as_deref(), Ok(old));
        assert_eq!(Manifest::parse(&manifest.to_text()), Ok(manifest.clone()));
        manifest.rate = Rate::Full;
        let new = manifest.edit(old).unwrap();
        assert_eq!(Manifest::parse(&new), Ok(manifest), "{new}");
    }

    #[test]
    fn whether_pictures_are_packed_is_kept_and_changed() {
        let old = "title = \"A\"\npack_pictures = true # it was full\n\n[font]\nletters = 9\n";
        let mut manifest = Manifest::parse(old).unwrap();
        assert!(manifest.pack_pictures);
        assert_eq!(manifest.edit(old).as_deref(), Ok(old));
        assert_eq!(Manifest::parse(&manifest.to_text()), Ok(manifest.clone()));
        manifest.pack_pictures = false;
        let new = manifest.edit(old).unwrap();
        assert!(!new.contains("pack_pictures"), "{new}");
        assert_eq!(Manifest::parse(&new), Ok(manifest), "{new}");
    }

    #[test]
    fn mistakes_about_targets_are_reported_with_their_line() {
        for (lines, wanted) in [
            ("kind = '4d'", "line 2: `kind` is \"2d\" or \"3d\""),
            (
                "targets = [\n 'pc',\n 'ps1',\n]",
                "line 4: `ps1` is no target of a 2d project; there are `pc`, `md`, `snes`",
            ),
            (
                "kind = '3d'\ntargets = ['md']",
                "line 3: `md` is no target of a 3d project; there are `pc`, `ps1`, `n64`",
            ),
            ("rate = 30", "line 2: a 2D project has no `rate`"),
            (
                "kind = '3d'\npack_pictures = true",
                "line 3: a 3D project has no `pack_pictures`",
            ),
            ("targets = []", "line 2: `targets` is empty"),
            (
                "kind = '3d'\n[canvas]\nwidth = 8\nheight = 8\ninks = []",
                "line 3: a 3D project has no `[canvas]`",
            ),
        ] {
            let problem = Manifest::parse(&format!("title = 'A'\n{lines}"));
            assert_eq!(problem.expect_err(lines), wanted);
        }
    }

    #[test]
    fn mistakes_are_reported() {
        for (text, part) in [
            ("", "title"),
            ("title = ' '", "empty"),
            ("title = 'A'\nentities = 0", "from 1"),
            ("title = 'A'\nentities = 513", "from 1"),
            ("title = 'A'\nspeed = 1", "speed"),
            ("title = 'A'\nkind = '3d'\nrate = 50", "30 or 60"),
        ] {
            let problem = Manifest::parse(text).expect_err(text);
            assert!(problem.contains(part), "{text}: {problem}");
        }
    }
}
