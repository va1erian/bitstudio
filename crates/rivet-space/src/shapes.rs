//! The meshes and textures of a project, read from its files once however many use them.

use rivet_mir::space::{MAX_COUNT, MAX_MESHES, MAX_MOVING, Mesh, Mix, Moving, PAINT_STEP, Texture};

use crate::imported;
use crate::{Frame, Frames, Skin};

/// Reads the file at a path of the project, or says why not.
pub type Files<'a> = &'a dyn Fn(&str) -> Result<Vec<u8>, String>;

/// What is loaded so far. The number of a mesh or texture is its place in the list.
#[derive(Default)]
pub struct Shapes {
    /// The meshes, and the frames of pictures that boards are made of.
    pub meshes: Vec<Mesh>,
    /// The pictures on them.
    pub textures: Vec<Texture>,
    /// Those of them that move.
    pub moving: Vec<Moving>,
    /// The file of each texture and how it moves, for the meshes that share it.
    known: Vec<(String, Option<Frames>)>,
    /// The files of meshes, and which one is in each if it has no problem.
    files: Vec<(String, Option<usize>)>,
}

impl Shapes {
    /// Makes a board of each frame of a picture, from left to right and then down, and says
    /// how many there are. They are the last of the meshes then. Without a size, all of the
    /// picture is one. All are mixed with what is behind them as `mix` says.
    ///
    /// # Errors
    ///
    /// What is wrong with the file, or with the size.
    pub fn add_boards(
        &mut self,
        files: Files<'_>,
        path: &str,
        size: Option<(u32, u32)>,
        mix: Option<Mix>,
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
            let board = crate::board(skin, Frame { corner, size }, mix);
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

    /// The mesh in a file as it is written, which still knows its lines.
    ///
    /// # Errors
    ///
    /// What is wrong with it.
    pub fn written(&mut self, files: Files<'_>, path: &str) -> Result<crate::Mesh, String> {
        let bytes = files(path);
        let bytes = bytes.map_err(|reason| format!("cannot read `{path}`: {reason}"))?;
        let text = String::from_utf8_lossy(&bytes);
        let mesh = if imported::is_obj(path) {
            let size = |picture: &str| self.texture(files, picture).map(|skin| skin.size);
            imported::mesh(files, path, &text, size)
        } else {
            crate::Mesh::parse(&text)
        };
        mesh.map_err(|problem| format!("`{path}`, {problem}"))
    }

    fn read(&mut self, files: Files<'_>, path: &str) -> Result<Mesh, String> {
        if self.meshes.len() == MAX_MESHES {
            return Err(too_many());
        }
        let mesh = self.written(files, path)?;
        let wrong = |problem: crate::Error| format!("`{path}`, {problem}");
        let skins = self.skins(files, &mesh).into_iter().zip(&mesh.textures);
        let skins = skins.map(|(skin, texture)| {
            let line = texture.line;
            skin.map_err(|message| wrong(crate::Error { line, message }))
        });
        let skins = skins.collect::<Result<Vec<_>, _>>()?;
        mesh.build(&skins).map_err(wrong)
    }

    /// The textures that `mesh` names, in its order, or what is wrong with each.
    pub fn skins(&mut self, files: Files<'_>, mesh: &crate::Mesh) -> Vec<Result<Skin, String>> {
        let textures = mesh.textures.iter();
        let skins = textures.map(|texture| match texture.frames {
            Some(frames) => self.moving_texture(files, &texture.path, frames),
            None => self.texture(files, &texture.path),
        });
        skins.collect()
    }

    /// The texture in a file, which is loaded once however many meshes have it.
    fn texture(&mut self, files: Files<'_>, path: &str) -> Result<Skin, String> {
        if let Some(known) = self.known(path, None) {
            return Ok(known);
        }
        let bytes = files(path);
        let bytes = bytes.map_err(|reason| format!("cannot read `{path}`: {reason}"))?;
        let texture = rivet_assets::texture(&bytes);
        let texture = texture.map_err(|problem| format!("`{path}`: {problem}"))?;
        self.add_texture(path, None, texture)
    }

    /// A texture that shows the frames of the picture in a file, which moves alike on all
    /// meshes that have it with the same frames.
    fn moving_texture(
        &mut self,
        files: Files<'_>,
        path: &str,
        frames: Frames,
    ) -> Result<Skin, String> {
        if let Some(known) = self.known(path, Some(frames)) {
            return Ok(known);
        }
        let all = self.texture(files, path)?;
        let ([across, down], [width, height]) = (all.size, frames.size);
        if !across.is_multiple_of(width) || !down.is_multiple_of(height) {
            return Err(format!(
                "`{path}`: a picture of {across}x{down} has no frames of {width}x{height}"
            ));
        }
        if !width.is_multiple_of(PAINT_STEP) || !height.is_multiple_of(PAINT_STEP) {
            return Err(format!(
                "the sides of a frame that moves are multiples of {PAINT_STEP}, and not {width}x{height}"
            ));
        }
        if self.moving.len() == MAX_MOVING {
            return Err(format!(
                "a program has at most {MAX_MOVING} textures that move"
            ));
        }
        let first = self.textures[usize::from(all.number)].part([0, 0], frames.size);
        let skin = self.add_texture(path, Some(frames), first)?;
        self.moving.push(Moving {
            texture: skin.number,
            frames: all.number,
            pace: frames.pace,
        });
        Ok(skin)
    }

    fn known(&self, path: &str, frames: Option<Frames>) -> Option<Skin> {
        let mut known = self.known.iter();
        let number = known.position(|(known, moves)| known == path && *moves == frames)?;
        Some(self.skin(number))
    }

    fn add_texture(
        &mut self,
        path: &str,
        frames: Option<Frames>,
        texture: Texture,
    ) -> Result<Skin, String> {
        if self.textures.len() == MAX_COUNT {
            return Err(format!("a program has at most {MAX_COUNT} textures"));
        }
        self.textures.push(texture);
        self.known.push((path.to_owned(), frames));
        Ok(self.skin(self.textures.len() - 1))
    }

    fn skin(&self, number: usize) -> Skin {
        let texture = &self.textures[number];
        Skin {
            number: number as u16,
            size: [texture.width, texture.height],
        }
    }
}

fn too_many() -> String {
    format!("a program has at most {MAX_MESHES} meshes and frames of textures")
}

#[cfg(test)]
mod tests {
    use super::*;
    use rivet_assets::Picture;

    /// A picture of 32 by 16, and meshes with any `frames` of it.
    fn files(path: &str) -> Result<Vec<u8>, String> {
        let Some(frames) = path.strip_suffix(".mesh") else {
            let pixels = (0..32 * 16).map(|n| [(n % 9 * 20) as u8, 0, 0, 255]);
            let picture = Picture {
                width: 32,
                height: 16,
                pixels: pixels.collect(),
            };
            return picture.encode_png().map_err(|problem| problem.to_string());
        };
        let points = "point a 0 0 0\npoint b 0 1 0\npoint c 1 0 0\n";
        let face = "face a:0,0 b:4,0 c:4,4 texture=t";
        Ok(format!("texture t a.png {frames}\n{points}{face}").into())
    }

    #[test]
    fn textures_that_move_alike_are_one() {
        let mut shapes = Shapes::default();
        for frames in ["", "8 8 5", "8 8 5", "8 8 6"] {
            // Another name for the same file is another mesh.
            for name in [format!("{frames}.mesh"), format!("{frames} .mesh")] {
                shapes.load(&files, &name).expect("it is right");
            }
        }
        assert_eq!(shapes.textures.len(), 3);
        let moving = |texture, pace| Moving {
            texture,
            frames: 0,
            pace,
        };
        assert_eq!(shapes.moving, [moving(1, 5), moving(2, 6)]);
        assert_eq!(shapes.moving[0].grid(&shapes.textures), Some([4, 2]));
        assert_eq!(shapes.textures[1], shapes.textures[0].part([0, 0], [8, 8]));
    }

    #[test]
    fn frames_have_to_fit_and_there_are_not_too_many() {
        for (frames, message) in [
            ("12 8 5", "a picture of 32x16 has no frames of 12x8"),
            ("8 32 5", "a picture of 32x16 has no frames of 8x32"),
            ("2 8 5", "are multiples of 4, and not 2x8"),
        ] {
            let found = Shapes::default().load(&files, &format!("{frames}.mesh"));
            let found = found.expect_err("it is wrong");
            assert!(
                found.contains("line 1") && found.contains(message),
                "{found}"
            );
        }
        let mut shapes = Shapes::default();
        for pace in 1..=MAX_MOVING {
            let name = format!("8 8 {pace}.mesh");
            shapes.load(&files, &name).expect("there is room");
        }
        let found = shapes.load(&files, "8 8 99.mesh").expect_err("too many");
        assert!(found.contains("at most 16 textures that move"), "{found}");
    }
}
