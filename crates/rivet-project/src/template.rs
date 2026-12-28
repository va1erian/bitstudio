//! What new projects start with.

use crate::{Kind, MANIFEST, Manifest, Project};
use std::io;
use std::path::Path;

/// A starting point for a project.
#[derive(Debug)]
pub struct Template {
    /// A short name.
    pub id: &'static str,
    /// The name shown to people.
    pub title: &'static str,
    /// One sentence about it.
    pub about: &'static str,
    /// Whether it is flat or in space.
    pub kind: Kind,
    files: &'static [(&'static str, &'static [u8])],
}

macro_rules! files {
    ($folder:literal: $($path:literal),* $(,)?) => {
        &[$(($path, include_bytes!(concat!("../templates/", $folder, "/", $path)))),*]
    };
}

/// Every template; the first is the default.
pub const TEMPLATES: &[Template] = &[
    Template {
        id: "starter",
        title: "Starter",
        about: "A ship to fly, stars to catch, a score and sounds.",
        kind: Kind::Flat,
        files: files!("starter": "src/main.rv", "src/sound.snd", "gfx/ship.png", "gfx/star.png", "gfx/sky.png"),
    },
    Template {
        id: "empty",
        title: "Empty",
        about: "One line of text.",
        kind: Kind::Flat,
        files: files!("empty": "src/main.rv"),
    },
    Template {
        id: "walk",
        title: "3D walk",
        about: "A yard to walk around in, with trees, crates and gems to find.",
        kind: Kind::Space,
        files: files!(
            "walk": "src/main.rv", "levels/yard.level", "models/ground.mesh",
            "models/walls.mesh", "models/crate.mesh", "models/terrace.mesh", "models/ramp.mesh", "models/gem.obj", "models/gem.mtl", "gfx/grass.png",
            "gfx/wall.png", "gfx/crate.png", "gfx/tree.png"
        ),
    },
];

impl Template {
    /// The template called `id`.
    pub fn find(id: &str) -> Option<&'static Template> {
        TEMPLATES.iter().find(|t| t.id == id)
    }

    /// Creates a project in `folder`, which may exist if it is empty.
    ///
    /// # Errors
    ///
    /// When there is something in the folder or a file cannot be written.
    pub fn create(&self, folder: &Path, title: &str) -> io::Result<Project> {
        if rivet_files::exists(folder) && rivet_files::fs::read_dir(folder)?.next().is_some() {
            let message = format!("{} is not empty", folder.display());
            return Err(io::Error::new(io::ErrorKind::AlreadyExists, message));
        }
        let manifest = Manifest::new(title, self.kind);
        Manifest::parse(&manifest.to_text()).map_err(io::Error::other)?;
        for (path, bytes) in self.files {
            let path = folder.join(path);
            if let Some(parent) = path.parent() {
                rivet_files::fs::create_dir_all(parent)?;
            }
            rivet_files::fs::write(path, bytes)?;
        }
        rivet_files::fs::write(folder.join(".gitignore"), "/build\n")?;
        rivet_files::fs::write(folder.join(MANIFEST), manifest.to_text())?;
        Project::open(folder).map_err(|p| io::Error::other(p.to_string()))
    }
}
