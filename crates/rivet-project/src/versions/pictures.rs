//! Which picture a machine gets. A program names `gfx/roofs.png`; its machine may have
//! `gfx/roofs.snes.pc.png` in the place of that.

use rivet_compiler::Files;

use super::{Versioned, Versions};
use crate::{Problem, Project, is_plain};

/// Where a PNG has its width and height (PNG specification, 11.2.1 "IHDR": the chunk is the
/// first, behind a signature of 8 bytes and its own length and type).
const PNG_SIZE: std::ops::Range<usize> = 16..24;

pub(super) fn is_picture(name: &str) -> bool {
    name.to_ascii_lowercase().ends_with(".png")
}

impl Project {
    /// The files that programs call `name`, by machine.
    pub(super) fn pictures(&self, name: &str) -> Result<Versions, Problem> {
        let names = rivet_files::versions::of(&self.root, name);
        let names = names.map_err(|e| Problem::general(e.to_string()))?;
        Versions::read(names, self)
    }
}

impl<F: Files> Versioned<'_, F> {
    /// The file that the machine has for `path`: that itself, if it is no picture or has no
    /// versions.
    pub(super) fn picture(&self, path: &str) -> Result<String, String> {
        if !is_picture(path) || !is_plain(path) {
            return Ok(path.to_owned());
        }
        // Without its folder it has none; that it cannot be read is reported by who does.
        let names = rivet_files::versions::of(&self.project.root, path).unwrap_or_default();
        if names.iter().all(|name| name == path) {
            return Ok(path.to_owned());
        }
        self.same_size(&names)?;
        let versions = Versions::read(names, self.project).map_err(in_a_line)?;
        let own = versions.names_for(self.target).pop();
        Ok(own.unwrap_or_else(|| path.to_owned()))
    }

    /// Checks that all versions have as many pixels: the program counts the same tiles and
    /// frames in each, and maps name the tiles by number.
    fn same_size(&self, names: &[String]) -> Result<(), String> {
        let mut first: Option<(&String, [u32; 2])> = None;
        for name in names {
            // What cannot be read is reported on the machine that has it.
            let bytes = self.files.read(name).unwrap_or_default();
            let Some(size) = size(&bytes) else {
                continue;
            };
            match first {
                Some((other, wanted)) if wanted != size => {
                    let [[width, height], [w, h]] = [size, wanted];
                    return Err(format!(
                        "{name} is {width}x{height} pixels, but {other} {w}x{h}; versions of a \
                         picture are of the same size"
                    ));
                }
                Some(_) => {}
                None => first = Some((name, size)),
            }
        }
        Ok(())
    }
}

/// The width and height of a PNG.
fn size(png: &[u8]) -> Option<[u32; 2]> {
    let (width, height) = png.get(PNG_SIZE)?.split_at(4);
    let number = |bytes: &[u8]| bytes.try_into().map(u32::from_be_bytes).ok();
    Some([number(width)?, number(height)?])
}

/// `problem` as the reason why a file cannot be read.
fn in_a_line(problem: Problem) -> String {
    let file = problem.place.map(|place| format!("{}: ", place.file));
    let help = problem.help.map(|help| format!("; {help}"));
    [file, Some(problem.message), help]
        .into_iter()
        .flatten()
        .collect()
}
