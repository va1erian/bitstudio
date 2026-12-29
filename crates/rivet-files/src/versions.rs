//! The names of files that are for certain machines: `village.snes.pc.png` takes the place
//! of `village.png` on two of them.

use std::io;
use std::path::Path;

use crate::fs;

/// The name that programs use for the file `name`, which is without what is between its
/// dots, and the words that are there.
pub fn parts(name: &str) -> (String, Vec<&str>) {
    let file = name.rfind('/').map_or(0, |slash| slash + 1);
    let mut words: Vec<&str> = name[file..].split('.').collect();
    let ending = if words.len() > 1 { words.pop() } else { None };
    let stem = words.remove(0);
    let ending = ending.map_or(String::new(), |ending| format!(".{ending}"));
    (format!("{}{stem}{ending}", &name[..file]), words)
}

/// The files that programs of the project at `root` call `name`, sorted: that one, if it is
/// there, and its versions beside it.
///
/// # Errors
///
/// When their folder cannot be read.
pub fn of(root: &Path, name: &str) -> io::Result<Vec<String>> {
    let folder = name.rfind('/').map_or("", |slash| &name[..=slash]);
    let mut found = Vec::new();
    for entry in fs::read_dir(root.join(folder))? {
        let entry = entry?;
        let Ok(file) = entry.file_name().into_string() else {
            continue;
        };
        let file = format!("{folder}{file}");
        if parts(&file).0 == name && !entry.file_type()?.is_dir() {
            found.push(file);
        }
    }
    found.sort();
    Ok(found)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_name_is_divided_at_its_dots() {
        let none: [&str; 0] = [];
        for (name, common, words) in [
            ("gfx/a.snes.pc.png", "gfx/a.png", &["snes", "pc"][..]),
            ("gfx/a.png", "gfx/a.png", &none),
            ("a.md.png", "a.png", &["md"]),
            ("a..png", "a.png", &[""]),
            ("v1.2/a", "v1.2/a", &none),
            (".png", ".png", &none),
            ("", "", &none),
        ] {
            assert_eq!(parts(name), (common.to_owned(), words.to_vec()), "{name}");
        }
    }
}
