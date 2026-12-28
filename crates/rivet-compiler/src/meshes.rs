//! The meshes of a 3D project, `let CRATE = mesh("models/crate.mesh");`, and its
//! pictures: those on meshes, and `let TREE = texture("gfx/tree.png");`, which is for
//! boards. Each frame of such a one is a mesh too.

use rivet_space::Shapes;
use rivet_space::figure::Figure;

use crate::Files;
use crate::context::{Context, Symbol};
use crate::declared::{Boards, Declared};
use crate::types::Type;

/// What is loaded so far.
#[derive(Default)]
pub struct Meshes {
    pub shapes: Shapes,
    /// For the first frame of a board, how many it has; 0 for all other meshes.
    pub frames: Vec<u16>,
}

impl Meshes {
    /// Loads the file of a declaration. Its name exists even when the file has a
    /// problem.
    pub fn declare<'a>(
        &mut self,
        cx: &mut Context<'a>,
        files: &dyn Files,
        asset: Declared<'a>,
    ) -> Vec<usize> {
        let _ = asset.typed(cx, Type::Mesh);
        let loaded = asset.file(cx).and_then(|path| {
            let loaded = self.load(files, &path.text);
            loaded.or_else(|message| cx.error(path.span, message))
        });
        let number = loaded.ok().flatten();
        let symbol = Symbol::number(Type::Mesh, number.unwrap_or_default() as i32);
        cx.declare(&asset.variable.name, symbol);
        number.into_iter().collect()
    }

    /// Loads the picture of a declaration, `texture(..)`, and makes a board of each of its
    /// frames.
    pub fn declare_boards<'a>(
        &mut self,
        cx: &mut Context<'a>,
        files: &dyn Files,
        asset: Declared<'a>,
    ) -> Vec<usize> {
        let _ = asset.typed(cx, Type::Texture);
        let number = self.shapes.meshes.len();
        if let Ok(Boards { path, size, mix }) = asset.texture(cx) {
            let read = |path: &str| files.read(path);
            let count = self.shapes.add_boards(&read, &path.text, size, mix);
            if let Ok(count) = count.or_else(|message| cx.error(path.span, message)) {
                self.frames.push(count as u16);
                self.frames.resize(self.shapes.meshes.len(), 0);
            }
        }
        cx.declare(
            &asset.variable.name,
            Symbol::number(Type::Texture, number as i32),
        );
        (number..self.shapes.meshes.len()).collect()
    }

    /// The number of the mesh in a file. Nothing for one whose problem was reported already.
    pub fn load(&mut self, files: &dyn Files, path: &str) -> Result<Option<usize>, String> {
        let number = self.shapes.load(&|path| files.read(path), path);
        self.frames.resize(self.shapes.meshes.len(), 0);
        number
    }

    /// The figure in a file, and the numbers of the meshes of its parts.
    pub fn load_figure(
        &mut self,
        files: &dyn Files,
        path: &str,
    ) -> Result<(Figure, Vec<Option<usize>>), String> {
        let loaded = self.shapes.load_figure(&|path| files.read(path), path);
        self.frames.resize(self.shapes.meshes.len(), 0);
        loaded
    }
}
