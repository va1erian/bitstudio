//! Palettes kept as `.gpl` files beside the picture, which other pictures of
//! the folder can use again. A picture there offers its own colours too.

use rivet_files::fs;
use std::path::{Path, PathBuf};

use rivet_assets::Picture;
use xui_paint::PaletteStore;
use xui_paint::model::{MOST_SWATCHES, Swatches};

use super::storage::OnSaved;
use crate::project::write_atomic;

/// The most files listed, so a huge folder cannot stall the editor.
const MOST_FILES: usize = 500;

/// The palettes and pictures of one folder.
pub(super) struct FolderPalettes {
    folder: PathBuf,
    on_saved: OnSaved,
}

impl FolderPalettes {
    /// Those beside `picture`. `on_saved` is told of each palette written.
    pub(super) fn beside(picture: &Path, on_saved: OnSaved) -> FolderPalettes {
        FolderPalettes {
            folder: picture.parent().unwrap_or(Path::new("")).to_path_buf(),
            on_saved,
        }
    }
}

/// Whether `name` ends in `extension`, in any case.
fn is(name: &str, extension: &str) -> bool {
    let end = name.rsplit_once('.').map(|(_, end)| end);
    end.is_some_and(|end| end.eq_ignore_ascii_case(extension))
}

/// Refuses a name that is not one of a plain file in the folder.
fn check(name: &str) -> Result<(), String> {
    let bad = |c: char| c.is_control() || r#"/\:*?"<>|"#.contains(c);
    if name.is_empty() {
        Err("Type a name for the palette first.".to_string())
    } else if name.starts_with('.') {
        Err("A palette's name cannot start with a dot.".to_string())
    } else if name.contains(bad) {
        Err(r#"A palette's name cannot have / \ : * ? " < > or |."#.to_string())
    } else {
        Ok(())
    }
}

impl PaletteStore for FolderPalettes {
    fn list(&self) -> Vec<String> {
        let Ok(entries) = fs::read_dir(&self.folder) else {
            return Vec::new();
        };
        let files = entries
            .flatten()
            .filter(|entry| rivet_files::is_file(&entry.path()));
        let names = files.map(|entry| entry.file_name().to_string_lossy().into_owned());
        let mut names: Vec<String> = names
            .filter(|name| is(name, "gpl") || is(name, "png"))
            .take(MOST_FILES)
            .collect();
        // Palettes first, then pictures.
        names.sort_by_key(|name| (is(name, "png"), name.to_lowercase()));
        names
    }

    fn load(&self, name: &str) -> Result<Swatches, String> {
        // The name may be typed; only what is listed is read.
        if !self.list().iter().any(|listed| listed == name) {
            return Err(format!("There is no palette called {name}."));
        }
        let failed = |error: &dyn std::fmt::Display| format!("{name}: {error}");
        let bytes = fs::read(self.folder.join(name)).map_err(|error| failed(&error))?;
        if is(name, "gpl") {
            let text = String::from_utf8_lossy(&bytes);
            return Swatches::from_gpl(&text).map_err(|error| failed(&error));
        }
        let picture = Picture::decode_png(&bytes).map_err(|error| failed(&error))?;
        colors_of(&picture).map_err(|error| failed(&error))
    }

    fn saved_name(&self, name: &str) -> String {
        if is(name, "gpl") {
            name.to_string()
        } else {
            format!("{name}.gpl")
        }
    }

    fn save(&self, name: &str, swatches: &Swatches) -> Result<(), String> {
        check(name)?;
        let file = self.saved_name(name);
        let path = self.folder.join(&file);
        let title = file.rsplit_once('.').map_or(name, |(title, _)| title);
        write_atomic(&path, swatches.to_gpl(title).as_bytes())
            .map_err(|error| error.to_string())?;
        (self.on_saved)(&path);
        Ok(())
    }
}

/// The colours of `picture`, if a palette can hold them.
fn colors_of(picture: &Picture) -> Result<Swatches, String> {
    let mut swatches = Swatches::new([]);
    for pixel in picture.pixels.iter().filter(|pixel| pixel[3] >= 128) {
        let [r, g, b, _] = *pixel;
        let color = [r, g, b, 255];
        if !swatches.add(color) && !swatches.colors().contains(&color) {
            return Err(format!("this has more than {MOST_SWATCHES} colours"));
        }
    }
    if swatches.colors().is_empty() {
        return Err("this picture is empty".to_string());
    }
    Ok(swatches)
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;
    use std::rc::Rc;

    use super::*;

    fn picture(count: u32) -> Vec<u8> {
        let color = |n: u32| [n as u8, (n >> 4) as u8, 7, 255];
        let picture = Picture {
            width: count,
            height: 1,
            pixels: (0..count).map(color).collect(),
        };
        picture.encode_png().unwrap()
    }

    #[test]
    fn palettes_are_files_beside_the_picture() {
        let folder = std::env::temp_dir().join(format!("bitstudio-gpl-{}", std::process::id()));
        fs::create_dir_all(folder.join("more.png")).unwrap();
        fs::write(folder.join("ball.png"), picture(3)).unwrap();
        fs::write(folder.join("photo.PNG"), picture(80)).unwrap();
        fs::write(folder.join("notes.txt"), "x").unwrap();
        fs::write(folder.join("broken.gpl"), "GIMP Palette\n1 2 x").unwrap();
        let told: Rc<RefCell<Vec<PathBuf>>> = Rc::default();
        let log = Rc::clone(&told);
        let store = FolderPalettes::beside(
            &folder.join("ball.png"),
            Rc::new(move |path: &Path| log.borrow_mut().push(path.to_path_buf())),
        );

        let forest = Swatches::new([[1, 2, 3, 255], [4, 5, 6, 255]]);
        store.save("Forest", &forest).unwrap();
        assert_eq!(*told.borrow(), [folder.join("Forest.gpl")]);
        let listed = ["broken.gpl", "Forest.gpl", "ball.png", "photo.PNG"];
        assert_eq!(store.list(), listed);
        assert_eq!(store.load("Forest.gpl"), Ok(forest));
        assert_eq!(store.load("ball.png").unwrap().colors().len(), 3);
        assert!(
            store
                .load("photo.PNG")
                .unwrap_err()
                .contains("more than 64")
        );
        assert!(store.load("broken.gpl").unwrap_err().contains("line 2"));
        assert!(store.load("notes.txt").is_err());
        for bad in ["", "../out", r"a\b", "a:b", ".gpl"] {
            assert!(store.save(bad, &Swatches::default()).is_err(), "{bad}");
        }
        fs::remove_dir_all(&folder).unwrap();
    }
}
