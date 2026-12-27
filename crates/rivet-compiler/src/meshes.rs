//! The meshes of a 3D project, `let CRATE = mesh("models/crate.mesh");`, and the
//! pictures on them.

use rivet_mir::space::{MAX_COUNT, Mesh, Texture};
use rivet_space::Skin;
use rivet_syntax::ast::Name;

use crate::Files;
use crate::assets;
use crate::context::{Checked, Context, Symbol};
use crate::declared::Declared;
use crate::types::Type;

/// What is loaded so far.
#[derive(Default)]
pub struct Meshes {
    pub meshes: Vec<Mesh>,
    pub textures: Vec<Texture>,
    /// The file of each texture, for the meshes that share it.
    paths: Vec<String>,
}

impl Meshes {
    /// Loads the file of a declaration. Its name exists even when the file has a
    /// problem.
    pub fn declare<'a>(&mut self, cx: &mut Context<'a>, files: &dyn Files, asset: Declared<'a>) {
        let _ = asset.typed(cx, Type::Mesh);
        let number = self.meshes.len();
        if let Ok(path) = asset.file(cx)
            && let Ok(mesh) = self.load(cx, files, &path)
        {
            self.meshes.push(mesh);
        }
        cx.declare(
            &asset.variable.name,
            Symbol::number(Type::Mesh, number as i32),
        );
    }

    fn load(&mut self, cx: &mut Context<'_>, files: &dyn Files, path: &Name) -> Checked<Mesh> {
        if self.meshes.len() == MAX_COUNT {
            let message = format!("a program has at most {MAX_COUNT} meshes");
            return cx.error(path.span, message);
        }
        let bytes = assets::read(cx, files, path)?;
        let text = String::from_utf8_lossy(&bytes);
        let wrong = |problem: rivet_space::Error| format!("`{}`, {problem}", path.text);
        let mesh = rivet_space::Mesh::parse(&text).or_else(|e| cx.error(path.span, wrong(e)))?;
        let mut skins = Vec::new();
        for texture in &mesh.textures {
            let skin = self.texture(files, &texture.path);
            let skin = skin.map_err(|message| rivet_space::Error {
                line: texture.line,
                message,
            });
            skins.push(skin.or_else(|e| cx.error(path.span, wrong(e)))?);
        }
        mesh.build(&skins)
            .or_else(|e| cx.error(path.span, wrong(e)))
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
