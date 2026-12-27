//! Meshes from other programs, `mesh("models/tree.obj")`: an OBJ file, the files with its
//! materials, and the pictures that those name.

use rivet_space::{Error, Library, Material, Mesh, Obj};

use crate::Files;

/// Whether a path is that of an OBJ file. Everything else is a `.mesh`.
pub fn is_obj(path: &str) -> bool {
    let end = path.rsplit_once('.').map(|(_, end)| end);
    end.is_some_and(|end| end.eq_ignore_ascii_case("obj"))
}

/// The mesh in the `text` of the OBJ file at `path`. `size` finds the width and height of
/// a picture by its path in the project.
pub fn mesh(
    files: &dyn Files,
    path: &str,
    text: &str,
    size: impl FnMut(&str) -> Result<[u16; 2], String>,
) -> Result<Mesh, Error> {
    let obj = Obj::parse(text)?;
    let mut materials = Vec::new();
    for library in &obj.libraries {
        let found = self::materials(files, path, library);
        materials.extend(found.map_err(|message| Error {
            line: library.line,
            message,
        })?);
    }
    obj.mesh(&materials, size)
}

/// The materials of a library, with the paths of their pictures as the project has them.
fn materials(files: &dyn Files, path: &str, library: &Library) -> Result<Vec<Material>, String> {
    let path = beside(path, &library.name.replace('\\', "/"));
    let bytes = files.read(&path);
    let bytes = bytes.map_err(|reason| format!("cannot read `{path}`: {reason}"))?;
    let materials = Material::parse_all(&String::from_utf8_lossy(&bytes));
    let mut materials = materials.map_err(|problem| format!("`{path}`, {problem}"))?;
    for texture in materials.iter_mut().filter_map(|m| m.texture.as_mut()) {
        *texture = beside(&path, texture);
    }
    Ok(materials)
}

/// The path that `name` means in the file at `path`, with each `..` taken back. One that
/// would leave the project stays, and is refused when it is read.
fn beside(path: &str, name: &str) -> String {
    let folder = path.rsplit_once('/').map_or("", |(folder, _)| folder);
    if name.starts_with('/') {
        return name.to_owned();
    }
    let mut parts: Vec<&str> = Vec::new();
    for part in folder.split('/').chain(name.split('/')) {
        match part {
            "" | "." => {}
            ".." if parts.last().is_some_and(|last| *last != "..") => {
                parts.pop();
            }
            _ => parts.push(part),
        }
    }
    parts.join("/")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_are_found_from_the_file_they_are_in() {
        for (path, name, found) in [
            ("models/tree.obj", "tree.mtl", "models/tree.mtl"),
            ("tree.obj", "tree.mtl", "tree.mtl"),
            ("models/a/tree.obj", "../../gfx/./bark.png", "gfx/bark.png"),
            ("models/tree.obj", "../../bark.png", "../bark.png"),
            ("tree.obj", "../../bark.png", "../../bark.png"),
            ("models/tree.obj", "/home/me/bark.png", "/home/me/bark.png"),
            ("models/tree.obj", "C:/me/bark.png", "models/C:/me/bark.png"),
        ] {
            assert_eq!(beside(path, name), found);
        }
    }

    #[test]
    fn the_end_of_the_name_tells_what_is_in_a_file() {
        assert!(is_obj("a/b.obj") && is_obj("B.OBJ"));
        assert!(!is_obj("a.obj/b.mesh") && !is_obj("obj") && !is_obj(""));
    }
}
