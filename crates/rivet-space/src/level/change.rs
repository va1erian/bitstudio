//! Changes that an editor makes to a level. Lines that it does not touch stay as they are.

use super::{Level, Light, Line, MAX_PLACED, MeshFile, PARTS, Place, Placed, Setting, What};

/// Which of the settings a line is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SettingKind {
    /// [`Setting::Light`].
    Light,
    /// [`Setting::Fog`].
    Fog,
    /// [`Setting::Backdrop`].
    Backdrop,
    /// [`Setting::Near`].
    Near,
}

impl Setting {
    /// Which one it is.
    pub fn kind(self) -> SettingKind {
        match self {
            Setting::Light(_) => SettingKind::Light,
            Setting::Fog(_) => SettingKind::Fog,
            Setting::Backdrop(_) => SettingKind::Backdrop,
            Setting::Near(_) => SettingKind::Near,
        }
    }
}

impl MeshFile {
    /// Whether the file of a level can hold such a path, which is one word there.
    pub fn can_have(path: &str) -> bool {
        !path.is_empty() && !path.starts_with('#') && !path.contains(char::is_whitespace)
    }
}

impl Level {
    /// What a new file begins with: a light from the left, and a sky.
    pub fn begun() -> Level {
        let light = Light {
            way: [PARTS / 2, -PARTS, PARTS / 2],
            color: [0xFF, 0xF0, 0xD8],
            shade: [0x60, 0x60, 0x80],
        };
        let mut level = Level::default();
        level.set(Setting::Light(light));
        level.set(Setting::Backdrop([0x70, 0x90, 0xC0]));
        level
    }

    /// Gives the level a setting, in the place of the one that it had.
    pub fn set(&mut self, setting: Setting) {
        let mut lines = self.settings.iter_mut();
        match lines.find(|line| line.what.kind() == setting.kind()) {
            Some(line) => line.what = setting,
            None => self.settings.push(Line::new(setting)),
        }
    }

    /// Takes a setting away, so that it is as in a level that says nothing. The comments above
    /// it stay, as they may be about the whole file.
    pub fn unset(&mut self, kind: SettingKind) {
        let mut lines = self.settings.iter();
        if let Some(index) = lines.position(|line| line.what.kind() == kind) {
            let above = self.settings.remove(index).note.above;
            self.above(index, 0).splice(0..0, above);
        }
    }

    /// What stands above the first line that is a setting from the one with the number `setting`
    /// on, a mesh from `mesh` on, or something placed.
    fn above(&mut self, setting: usize, mesh: usize) -> &mut Vec<String> {
        let settings = self.settings.iter_mut().skip(setting);
        let meshes = self.meshes.iter_mut().skip(mesh);
        let placed = self.placed.iter_mut().map(|line| &mut line.note);
        let mut notes = settings
            .map(|line| &mut line.note)
            .chain(meshes.map(|line| &mut line.note))
            .chain(placed);
        notes.next().map_or(&mut self.end, |note| &mut note.above)
    }

    /// Which of [`Level::meshes`] the file at `path` is, a path that [`MeshFile::can_have`]. It
    /// gets a name if it is not there yet.
    pub fn mesh_of(&mut self, path: &str) -> usize {
        let known = self.meshes.iter().position(|line| line.what.path == path);
        known.unwrap_or_else(|| {
            let name = self.name_for(path);
            let path = path.to_owned();
            self.meshes.push(Line::new(MeshFile { name, path }));
            self.meshes.len() - 1
        })
    }

    /// A free name like that of the file.
    fn name_for(&self, path: &str) -> String {
        let file = path.rsplit('/').next().unwrap_or(path);
        let stem = file.split('.').next().unwrap_or(file);
        let letter = |c: char| if c.is_ascii_alphanumeric() { c } else { '_' };
        let mut name: String = stem.chars().map(letter).collect();
        if name.is_empty() {
            name.push_str("mesh");
        }
        let is_free = |name: &str| self.meshes.iter().all(|line| line.what.name != name);
        let mut tries = (2..).map(|number| format!("{name}_{number}"));
        if is_free(&name) {
            return name;
        }
        tries.find(|name| is_free(name)).unwrap_or(name)
    }

    /// Whether one more of the same sort can be placed.
    pub fn has_room_for(&self, what: &What) -> bool {
        let count = match what {
            What::Piece(_) => self.pieces().count(),
            What::Thing(_) => self.things().count(),
        };
        count < MAX_PLACED
    }

    /// Takes away what is at `index`, and its mesh if nothing else is made of it: a program
    /// has room for all meshes that its levels name. What stands above the line of the mesh
    /// stays, as nobody asked for that line to go.
    pub fn remove(&mut self, index: usize) {
        if index >= self.placed.len() {
            return;
        }
        let gone = self.placed.remove(index).what;
        if let What::Piece(piece) = gone.what
            && self.pieces().all(|(other, _)| other.mesh != piece.mesh)
            && piece.mesh < self.meshes.len()
        {
            let above = self.meshes.remove(piece.mesh).note.above;
            self.above(self.settings.len(), piece.mesh)
                .splice(0..0, above);
            for line in &mut self.placed {
                if let What::Piece(other) = &mut line.what.what
                    && other.mesh > piece.mesh
                {
                    other.mesh -= 1;
                }
            }
        }
    }

    /// Puts something into the level.
    pub fn place(&mut self, what: What, at: Place) {
        self.placed.push(Line::new(Placed { what, at }));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::level::Piece;

    const TEXT: &str = "# Mine.\nlight 0 -1 0 #ffffff #000000 # noon\n\nmesh a models/a.mesh\n\
                        mesh b models/b.mesh\nput a 0 0 0\nput b 1 0 0 # here\nput b 2 0 0\n";

    #[test]
    fn a_setting_takes_the_place_of_the_old_one() {
        let mut level = Level::parse(TEXT).expect("it is right");
        level.set(Setting::Near(5 * PARTS));
        let light = level.light().expect("it has one");
        let shade = [0x10; 3];
        level.set(Setting::Light(Light { shade, ..light }));
        let text = level.to_text();
        assert!(text.starts_with("# Mine.\nlight 0 -1 0 #ffffff #101010 # noon\nnear 5\n"));
        level.unset(SettingKind::Light);
        assert_eq!(level.light(), None);
        assert!(level.to_text().starts_with("# Mine.\nnear 5\n\nmesh a"));
        assert_eq!(level.near(), 5 * PARTS);
    }

    #[test]
    fn a_mesh_goes_with_the_last_that_is_made_of_it() {
        let mut level = Level::parse(TEXT).expect("it is right");
        level.remove(0);
        let text = level.to_text();
        let rest = "mesh b models/b.mesh\nput b 1 0 0 # here\nput b 2 0 0\n";
        assert!(text.ends_with(rest), "{text}");
        level.remove(0);
        assert_eq!(level.meshes.len(), 1);
        level.remove(0);
        level.remove(0);
        assert!(level.meshes.is_empty() && level.placed.is_empty());
    }

    #[test]
    fn comments_stay_though_their_line_goes_by_itself() {
        let text = "# Mine.\nlight 0 -1 0 #ffffff #000000\n# Walls.\nmesh a models/a.mesh\n\
                    # All.\nput a 0 0 0\n# The end.\n";
        let mut level = Level::parse(text).expect("it is right");
        level.unset(SettingKind::Light);
        let wanted = "# Mine.\n# Walls.\nmesh a models/a.mesh\n# All.\nput a 0 0 0\n# The end.\n";
        assert_eq!(level.to_text(), wanted);
        // What stands above something that one takes away is about that.
        level.remove(0);
        assert_eq!(level.to_text(), "# Mine.\n# Walls.\n# The end.\n");
    }

    #[test]
    fn a_mesh_gets_a_free_name_that_can_be_read_again() {
        let mut level = Level::begun();
        let paths = [
            "models/a.mesh",
            "more/a.obj",
            "2-walls.mesh",
            "é.mesh",
            ".mesh",
        ];
        let numbers = paths.map(|path| level.mesh_of(path));
        assert_eq!(numbers, [0, 1, 2, 3, 4]);
        assert_eq!(level.mesh_of("more/a.obj"), 1);
        let names: Vec<_> = level.meshes.iter().map(|line| &line.what.name).collect();
        assert_eq!(names, ["a", "a_2", "2_walls", "_", "mesh"]);
        assert_eq!(
            Level::parse(&level.to_text())
                .expect("it is right")
                .meshes
                .len(),
            5
        );
        assert!(paths.into_iter().all(MeshFile::can_have));
        assert!(
            !["", "a b.mesh", "#a.mesh"]
                .into_iter()
                .any(MeshFile::can_have)
        );
    }

    #[test]
    fn what_is_placed_can_be_read_again() {
        let mut level = Level::begun();
        let mesh = level.mesh_of("models/a.mesh");
        level.place(What::Piece(Piece::new(mesh)), [500, -250, 0]);
        let again = Level::parse(&level.to_text()).expect("it is right");
        assert_eq!(again.placed[0].what, level.placed[0].what);
        assert_eq!(again.light(), level.light());
    }
}
