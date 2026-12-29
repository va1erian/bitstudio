//! Rivet projects: a folder with a `rivet.toml`, the sources in `src` (code in
//! `.rv` files, sounds in `.snd` files), and whatever pictures and maps they
//! name. A folder `tests` can have tests of the game, and a folder `tours`
//! what makes maps of it; its builds leave out both.
//!
//! ```no_run
//! use rivet_project::{Project, Target};
//!
//! let project = Project::open("examples/bricks").unwrap();
//! let game = project.build(Target::MegaDrive).unwrap();
//! let machine = game.machine().unwrap();
//! ```

mod game;
mod manifest;
mod models;
mod problem;
mod targets;
mod template;
mod testing;
mod versions;
mod warnings;
mod web;

use rivet_compiler::{Files, Options, Source, is_sound_file};
use rivet_mir::Program;
use rivet_pc::debug::DebugImage;
use rivet_syntax::{Diagnostic, LineIndex};
use std::collections::BTreeMap;
use std::io;
use std::path::{Component, Path, PathBuf};

pub use game::{Game, export_player, player_name};
pub use manifest::Manifest;
pub use models::{Model, ModelKind};
pub use problem::{Place, Problem, Severity};
pub use rivet_mir::footprint::{Footprint, Memory, size};
pub use rivet_mir::{Kind, Target};
pub use rivet_w65816::Chip;
pub use targets::Targets;
pub use template::{TEMPLATES, Template};
pub use testing::{TESTS, TOURS, run_tests, run_tours};
pub use web::{WEB_PLAYER, export_page};

/// The name of the manifest.
pub const MANIFEST: &str = "rivet.toml";

/// Files whose newest contents are not on disk yet, such as the ones open in
/// an editor, by their path relative to the project.
pub type Unsaved = BTreeMap<String, Vec<u8>>;

/// A project on disk.
#[derive(Clone, Debug)]
pub struct Project {
    root: PathBuf,
    /// Its settings.
    pub manifest: Manifest,
}

impl Project {
    /// Opens the project in the folder `path`, or whose manifest is `path`.
    ///
    /// # Errors
    ///
    /// When there is no manifest or it has a mistake.
    pub fn open(path: impl AsRef<Path>) -> Result<Project, Problem> {
        let path = path.as_ref();
        let root = match path.file_name() {
            Some(name) if name == MANIFEST => path.parent().unwrap_or(Path::new("")),
            _ => path,
        };
        let file = root.join(MANIFEST);
        let text = rivet_files::fs::read_to_string(&file)
            .map_err(|e| Problem::general(format!("cannot read {}: {e}", file.display())))?;
        let manifest = Manifest::read(&text).map_err(|mistake| match mistake.place {
            Some(bytes) => Problem {
                place: Some(Place::new(MANIFEST, &text, &LineIndex::new(&text), bytes)),
                ..Problem::general(mistake.message)
            },
            None => Problem::general(format!("{MANIFEST}: {}", mistake.message)),
        })?;
        Ok(Project {
            root: root.to_owned(),
            manifest,
        })
    }

    /// The project's folder.
    pub fn root(&self) -> &Path {
        &self.root
    }

    /// Writes the manifest, keeping the comments of the one that is there.
    ///
    /// # Errors
    ///
    /// When the file cannot be read or written, or is not TOML.
    pub fn save_manifest(&self) -> io::Result<()> {
        let file = self.root.join(MANIFEST);
        let text = match rivet_files::fs::read_to_string(&file) {
            Ok(old) => self.manifest.edit(&old).map_err(io::Error::other)?,
            Err(e) if e.kind() == io::ErrorKind::NotFound => self.manifest.to_text(),
            Err(e) => return Err(e),
        };
        rivet_files::replace(&file, text.as_bytes())
    }

    /// Where builds for `target` go.
    pub fn output(&self, target: Target) -> PathBuf {
        let name = format!("{}.{}", self.manifest.file_name(), target.extension());
        self.output_folder(target.id()).join(name)
    }

    /// The folder `name` among those of what is made from the project.
    pub fn output_folder(&self, name: &str) -> PathBuf {
        self.root.join("build").join(name)
    }

    /// Where what the game for `target` saved is kept while it is developed: beside
    /// [`Project::output`].
    pub fn save_file(&self, target: Target) -> PathBuf {
        self.output(target).with_extension("sav")
    }

    /// Checks the project and lowers it for `target`, using `unsaved` contents
    /// in place of the files on disk.
    ///
    /// # Errors
    ///
    /// Everything that is wrong with it.
    pub fn check(&self, target: Target, unsaved: &Unsaved) -> Result<Program, Vec<Problem>> {
        self.compiled(target, unsaved, rivet_compiler::compile)
    }

    /// Hands the project to `compile` and places what it finds wrong.
    fn compiled<T>(
        &self,
        target: Target,
        unsaved: &Unsaved,
        compile: impl FnOnce(&[Source], &dyn Files, &Options) -> Result<T, Vec<Diagnostic>>,
    ) -> Result<T, Vec<Problem>> {
        let sources = self.sources(target, unsaved).map_err(|p| vec![p])?;
        self.compiled_from(&sources, target, unsaved, compile)
    }

    /// The same with `sources`, which may be more than those of the game.
    fn compiled_from<T>(
        &self,
        sources: &[Source],
        target: Target,
        unsaved: &Unsaved,
        compile: impl FnOnce(&[Source], &dyn Files, &Options) -> Result<T, Vec<Diagnostic>>,
    ) -> Result<T, Vec<Problem>> {
        let targets = &self.manifest.targets;
        if !targets.list().contains(&target) {
            let machine = target.title();
            let message = format!("{MANIFEST}: the project is not for the {machine}");
            return Err(vec![Problem::general(message)]);
        }
        let options = Options {
            target,
            title: self.manifest.title.clone(),
            entities: self.manifest.entities,
            font: self.manifest.font.clone(),
            canvas: self.manifest.canvas.clone(),
            rate: self.manifest.rate,
            pack_pictures: self.manifest.pack_pictures,
        };
        let files = self.versioned(target, unsaved);
        compile(sources, &files, &options).map_err(|problems| Problem::placed(problems, sources))
    }

    /// Builds what is on disk for `target`, in memory.
    ///
    /// # Errors
    ///
    /// Everything that is wrong with the project.
    pub fn build(&self, target: Target) -> Result<Game, Vec<Problem>> {
        let program = self.check(target, &Unsaved::new())?;
        Game::build_with(&program, self.manifest.snes_chip).map_err(|p| vec![p])
    }

    /// Builds what is on disk for the PC, to be debugged, in memory.
    ///
    /// # Errors
    ///
    /// Everything that is wrong with the project.
    pub fn build_debug(&self) -> Result<DebugImage, Vec<Problem>> {
        let pc = self.manifest.targets.kind().pc();
        let (program, info) = self.compiled(pc, &Unsaved::new(), rivet_compiler::compile_debug)?;
        rivet_pc::debug::build_debug(&program, info).map_err(|e| vec![Problem::backend(pc, &e)])
    }

    /// The files that the sources can name, with `unsaved` contents in place of those
    /// on disk.
    pub fn files<'a>(&'a self, unsaved: &'a Unsaved) -> impl Files + 'a {
        ProjectFiles {
            root: &self.root,
            unsaved,
        }
    }

    /// The sources of a game for `target`: `src/main.rv`, then the others by name, code and
    /// sound files alike, with `unsaved` contents in place of the files on disk. One that has
    /// a version for the machine is replaced by that. Systems run in this order, and sound
    /// declarations get their instrument numbers in it.
    ///
    /// # Errors
    ///
    /// When there are none, or one cannot be read or is not text.
    pub fn sources(&self, target: Target, unsaved: &Unsaved) -> Result<Vec<Source>, Problem> {
        let names = self.source_names(target)?;
        if names.iter().all(|name| is_sound_file(name)) {
            return Err(Problem::general("there is no `.rv` file in `src`"));
        }
        self.read(names, unsaved)
    }

    /// The text of the files with these names, as sources.
    fn read(&self, names: Vec<String>, unsaved: &Unsaved) -> Result<Vec<Source>, Problem> {
        let read = |name: String| {
            let bytes = match unsaved.get(&name) {
                Some(bytes) => bytes.clone(),
                None => rivet_files::fs::read(self.root.join(&name))
                    .map_err(|e| Problem::general(format!("cannot read {name}: {e}")))?,
            };
            let text = String::from_utf8(bytes)
                .map_err(|_| Problem::general(format!("{name} is not UTF-8 text")))?;
            Ok(Source { name, text })
        };
        names.into_iter().map(read).collect()
    }
}

/// Collects the `.rv` and `.snd` files in and below a folder.
fn list(folder: &Path, name: &str, found: &mut Vec<String>) -> io::Result<()> {
    for entry in rivet_files::fs::read_dir(folder)? {
        let entry = entry?;
        let Ok(file) = entry.file_name().into_string() else {
            continue;
        };
        let name = format!("{name}/{file}");
        if entry.file_type()?.is_dir() {
            list(&entry.path(), &name, found)?;
        } else if name.ends_with(".rv") || is_sound_file(&name) {
            found.push(name);
        }
    }
    Ok(())
}

/// Whether `path` stays in the project on every computer.
fn is_plain(path: &str) -> bool {
    // Paths that leave the project or use `\` would only work on the
    // computer they were written on. A `:` names a drive on Windows, and
    // elsewhere a folder that Windows cannot have.
    let plain = |c: Component<'_>| matches!(c, Component::Normal(_));
    !path.contains(['\\', ':']) && Path::new(path).components().all(plain)
}

struct ProjectFiles<'a> {
    root: &'a Path,
    unsaved: &'a Unsaved,
}

impl Files for ProjectFiles<'_> {
    fn read(&self, path: &str) -> Result<Vec<u8>, String> {
        if !is_plain(path) {
            return Err("write the path from the project's folder, with `/`".into());
        }
        if let Some(bytes) = self.unsaved.get(path) {
            return Ok(bytes.clone());
        }
        rivet_files::fs::read(self.root.join(path)).map_err(|e| e.to_string())
    }
}
