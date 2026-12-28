//! The meshes and textures of a project, read from its files once however many use them.

use rivet_mir::space::{MAX_COUNT, MAX_MESHES, Mesh, Texture};

use crate::imported;
use crate::{Frame, Skin};

/// Reads the file at a path of the project, or says why not.
pub type Files<'a> = &'a dyn Fn(&str) -> Result<Vec<u8>, String>;

/// What is loaded so far. The number of a mesh or texture is its place in the list.
#[derive(Default)]
pub struct Shapes {
    /// The meshes, and the frames of pictures that boards are made of.
    pub meshes: Vec<Mesh>,
    /// The pictures on them.
    pub textures: Vec<Texture>,
    /// The file of each texture, for the meshes that share it.
    paths: Vec<String>,
    /// The files of meshes, and which one is in each if it has no problem.
    files: Vec<(String, Option<usize>)>,
}

impl Shapes {
    /// Makes a board of each frame of a picture, from left to right and then down, and says
    /// how many there are. They are the last of the meshes then. Without a size, all of the
    /// picture is one.
    ///
    /// # Errors
    ///
    /// What is wrong with the file, or with the size.
    pub fn add_boards(
        &mut self,
        files: Files<'_>,
        path: &str,
        size: Option<(u32, u32)>,
    ) -> Result<usize, String> {
        let skin = self.texture(files, path)?;
        let [across, down] = skin.size;
        let size = size.map(|(width, height)| {
            let fits = |side: u32, all: u16| {
                let side = u16::try_from(side).ok();
                side.filter(|side| *side > 0 && all.is_multiple_of(*side))
            };
            let message = || {
                format!("`{path}`: a picture of {across}x{down} has no frames of {width}x{height}")
            };
            let size = fits(width, across).zip(fits(height, down));
            size.ok_or_else(message)
        });
        let (width, height) = size.transpose()?.unwrap_or((across, down));
        let count = usize::from(across / width) * usize::from(down / height);
        if self.meshes.len() + count > MAX_MESHES {
            return Err(too_many());
        }
        let corners = (0..down / height)
            .flat_map(|row| (0..across / width).map(move |column| [column * width, row * height]));
        let board = |corner| {
            let size = [width, height];
            let board = crate::board(skin, Frame { corner, size });
            board.map_err(|message| format!("`{path}`: {message}"))
        };
        let boards = corners.map(board).collect::<Result<Vec<_>, String>>()?;
        self.meshes.extend(boards);
        Ok(count)
    }

    /// The number of the mesh in a file, which is loaded once however many levels have it.
    /// Nothing for one whose problem was given to somebody else already.
    ///
    /// # Errors
    ///
    /// What is wrong with it.
    pub fn load(&mut self, files: Files<'_>, path: &str) -> Result<Option<usize>, String> {
        if let Some((_, known)) = self.files.iter().find(|(known, _)| known == path) {
            return Ok(*known);
        }
        let mesh = self.read(files, path);
        let number = mesh.is_ok().then_some(self.meshes.len());
        self.files.push((path.to_owned(), number));
        self.meshes.push(mesh?);
        Ok(number)
    }

    fn read(&mut self, files: Files<'_>, path: &str) -> Result<Mesh, String> {
        if self.meshes.len() == MAX_MESHES {
            return Err(too_many());
        }
        let bytes = files(path);
        let bytes = bytes.map_err(|reason| format!("cannot read `{path}`: {reason}"))?;
        let text = String::from_utf8_lossy(&bytes);
        let wrong = |problem: crate::Error| format!("`{path}`, {problem}");
        let mesh = if imported::is_obj(path) {
            let size = |picture: &str| self.texture(files, picture).map(|skin| skin.size);
            imported::mesh(files, path, &text, size)
        } else {
            crate::Mesh::parse(&text)
        };
        let mesh = mesh.map_err(wrong)?;
        let mut skins = Vec::new();
        for texture in &mesh.textures {
            let skin = self.texture(files, &texture.path);
            let skin = skin.map_err(|message| crate::Error {
                line: texture.line,
                message,
            });
            skins.push(skin.map_err(wrong)?);
        }
        mesh.build(&skins).map_err(wrong)
    }

    /// The texture in a file, which is loaded once however many meshes have it.
    fn texture(&mut self, files: Files<'_>, path: &str) -> Result<Skin, String> {
        let known = self.paths.iter().position(|known| known == path);
        let number = match known {
            Some(number) => number,
            None if self.textures.len() == MAX_COUNT => {
                return Err(format!("a program has at most {MAX_COUNT} textures"));
            }
            None => {
                let bytes = files(path);
                let bytes = bytes.map_err(|reason| format!("cannot read `{path}`: {reason}"))?;
                let texture = rivet_assets::texture(&bytes);
                self.textures
                    .push(texture.map_err(|problem| format!("`{path}`: {problem}"))?);
                self.paths.push(path.to_owned());
                self.textures.len() - 1
            }
        };
        let texture = &self.textures[number];
        Ok(Skin {
            number: number as u16,
            size: [texture.width, texture.height],
        })
    }
}

fn too_many() -> String {
    format!("a program has at most {MAX_MESHES} meshes and frames of textures")
}
