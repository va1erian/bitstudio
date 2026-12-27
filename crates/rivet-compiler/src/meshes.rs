//! The meshes of a 3D project, `let CRATE = mesh("models/crate.mesh");`, and its
//! pictures: those on meshes, and `let TREE = texture("gfx/tree.png");`, which is for
//! boards. Each frame of such a one is a mesh too.

use rivet_mir::space::{MAX_COUNT, Mesh, Texture};
use rivet_space::{Frame, Skin};

use crate::Files;
use crate::context::{Context, Symbol};
use crate::declared::Declared;
use crate::imported;
use crate::types::Type;

/// What is loaded so far.
#[derive(Default)]
pub struct Meshes {
    pub meshes: Vec<Mesh>,
    pub textures: Vec<Texture>,
    /// For the first frame of a board, how many it has; 0 for all other meshes.
    pub frames: Vec<u16>,
    /// The file of each texture, for the meshes that share it.
    paths: Vec<String>,
    /// The files of meshes, and which one is in each if it has no problem.
    files: Vec<(String, Option<usize>)>,
}

impl Meshes {
    /// Loads the file of a declaration. Its name exists even when the file has a
    /// problem.
    pub fn declare<'a>(&mut self, cx: &mut Context<'a>, files: &dyn Files, asset: Declared<'a>) {
        let _ = asset.typed(cx, Type::Mesh);
        let loaded = asset.file(cx).and_then(|path| {
            let loaded = self.load(files, &path.text);
            loaded.or_else(|message| cx.error(path.span, message))
        });
        let number = loaded.ok().flatten().unwrap_or_default();
        cx.declare(
            &asset.variable.name,
            Symbol::number(Type::Mesh, number as i32),
        );
    }

    /// Loads the picture of a declaration, `texture(..)`, and makes a board of each of its
    /// frames.
    pub fn declare_boards<'a>(
        &mut self,
        cx: &mut Context<'a>,
        files: &dyn Files,
        asset: Declared<'a>,
    ) {
        let _ = asset.typed(cx, Type::Texture);
        let number = self.meshes.len();
        if let Ok((path, size)) = asset.texture(cx) {
            let boards = self.boards(files, &path.text, size);
            if let Ok(boards) = boards.or_else(|message| cx.error(path.span, message)) {
                self.frames.push(boards.len() as u16);
                self.meshes.extend(boards);
                self.frames.resize(self.meshes.len(), 0);
            }
        }
        cx.declare(
            &asset.variable.name,
            Symbol::number(Type::Texture, number as i32),
        );
    }

    /// The frames of a picture, from left to right and then down. Without a size, all of
    /// it is one.
    fn boards(
        &mut self,
        files: &dyn Files,
        path: &str,
        size: Option<(u32, u32)>,
    ) -> Result<Vec<Mesh>, String> {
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
        if self.meshes.len() + count > MAX_COUNT {
            return Err(too_many());
        }
        let corners = (0..down / height)
            .flat_map(|row| (0..across / width).map(move |column| [column * width, row * height]));
        let board = |corner| {
            let size = [width, height];
            let board = rivet_space::board(skin, Frame { corner, size });
            board.map_err(|message| format!("`{path}`: {message}"))
        };
        corners.map(board).collect()
    }

    /// The number of the mesh in a file, which is loaded once however many levels have it.
    /// Nothing for one whose problem was given to somebody else already.
    pub fn load(&mut self, files: &dyn Files, path: &str) -> Result<Option<usize>, String> {
        if let Some((_, known)) = self.files.iter().find(|(known, _)| known == path) {
            return Ok(*known);
        }
        let mesh = self.read(files, path);
        let number = mesh.is_ok().then_some(self.meshes.len());
        self.files.push((path.to_owned(), number));
        self.meshes.push(mesh?);
        self.frames.push(0);
        Ok(number)
    }

    fn read(&mut self, files: &dyn Files, path: &str) -> Result<Mesh, String> {
        if self.meshes.len() == MAX_COUNT {
            return Err(too_many());
        }
        let bytes = files.read(path);
        let bytes = bytes.map_err(|reason| format!("cannot read `{path}`: {reason}"))?;
        let text = String::from_utf8_lossy(&bytes);
        let wrong = |problem: rivet_space::Error| format!("`{path}`, {problem}");
        let mesh = if imported::is_obj(path) {
            let size = |picture: &str| self.texture(files, picture).map(|skin| skin.size);
            imported::mesh(files, path, &text, size)
        } else {
            rivet_space::Mesh::parse(&text)
        };
        let mesh = mesh.map_err(wrong)?;
        let mut skins = Vec::new();
        for texture in &mesh.textures {
            let skin = self.texture(files, &texture.path);
            let skin = skin.map_err(|message| rivet_space::Error {
                line: texture.line,
                message,
            });
            skins.push(skin.map_err(wrong)?);
        }
        mesh.build(&skins).map_err(wrong)
    }

    /// The texture in a file, which is loaded once however many meshes have it.
    fn texture(&mut self, files: &dyn Files, path: &str) -> Result<Skin, String> {
        let known = self.paths.iter().position(|known| known == path);
        let number = match known {
            Some(number) => number,
            None if self.textures.len() == MAX_COUNT => {
                return Err(format!("a program has at most {MAX_COUNT} textures"));
            }
            None => {
                let bytes = files.read(path);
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
    format!("a program has at most {MAX_COUNT} meshes and frames of textures")
}
