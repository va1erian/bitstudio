//! The text form of a mesh.
//!
//! ```text
//! # A tile that lies on the floor, seen from above.
//! texture stone gfx/stone.png
//!
//! point a  -1 0  1
//! point b   1 0  1
//! point c   1 0 -1
//! point d  -1 0 -1
//!
//! face a:0,0 b:32,0 c:32,32 d:0,32  texture=stone
//! face d c b a  #804020
//! ```
//!
//! `x` is to the right, `y` up and `z` away. A face has three or four corners, clockwise
//! from where it is seen; from behind it is not there. A corner is the name of a point,
//! on a texture followed by `:` and the pixel it lies on, counted from the upper left
//! corner. It may have a colour of its own: `a:#ff0000`, `a:0,0:#ff0000`. A colour at the
//! end is that of all other corners, white if there is none; a texture is tinted by it.
//! `mix=half` and `mix=add` there mix the face with what is behind it.
//!
//! `texture water gfx/water.png 32 32 8` has frames of 32 by 32 pixels, from left to right and
//! then down, and shows each for 8/60 of a second. Corners lie on one frame then.
//!
//! `smooth 60` lets light fall smoothly over edges where faces are turned by no more than so
//! many degrees against each other.
//!
//! Points have names and not numbers so that a new one does not change every face. A
//! `#` before a space, or at the beginning of a line, starts a comment.

use std::collections::HashMap;

use rivet_mir::space::{MAX_FACES, MAX_POINTS, MAX_SIDE, Mix};

use crate::Error;
use crate::text::{Read, WHITE, color, length, name, split_comment};

/// A mesh as it is written.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Mesh {
    /// The textures that its faces name.
    pub textures: Vec<Texture>,
    /// The points.
    pub points: Vec<Point>,
    /// The faces.
    pub faces: Vec<Face>,
    /// By how many degrees two faces may be turned against each other for light to be
    /// smooth between them. Without it, that is so where corners have a
    /// [way to look](Corner::normal).
    pub smooth: Option<u8>,
}

/// A texture of a mesh.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Texture {
    /// What faces call it.
    pub name: String,
    /// The file of its picture, from the project's folder.
    pub path: String,
    /// Its frames, if it moves.
    pub frames: Option<Frames>,
    /// The line it is on.
    pub line: usize,
}

/// The frames of a texture that moves.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Frames {
    /// The width and height of each.
    pub size: [u16; 2],
    /// For how many 60ths of a second one is seen.
    pub pace: u8,
}

/// A point.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Point {
    /// What faces call it.
    pub name: String,
    /// Where it is, in parts of a [`UNIT`](rivet_mir::space::UNIT).
    pub at: [i16; 3],
}

/// A face.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Face {
    /// Three or four.
    pub corners: Vec<Corner>,
    /// Which of the mesh's textures is on it.
    pub texture: Option<usize>,
    /// How it is mixed with what is behind it, if it is.
    pub mix: Option<Mix>,
    /// The line it is on.
    pub line: usize,
}

/// A corner of a face.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Corner {
    /// Which of the mesh's points it is.
    pub point: usize,
    /// The pixel of the texture, up to and with its width and height; 0 without one.
    pub place: [u16; 2],
    /// Its colour.
    pub color: [u8; 3],
    /// Where it looks, with 4096 for a length of 1, if the file says so. Light is smooth on a
    /// face whose corners look different ways.
    pub normal: Option<[i16; 3]>,
}

impl Mesh {
    /// Reads the text of a `.mesh` file.
    ///
    /// # Errors
    ///
    /// The first line that is wrong.
    pub fn parse(text: &str) -> Result<Mesh, Error> {
        let mut reader = Reader::default();
        for (index, line) in text.trim_start_matches('\u{feff}').lines().enumerate() {
            let line_number = index + 1;
            let read = reader.line(line_number, split_comment(line).0);
            read.map_err(|message| Error {
                line: line_number,
                message,
            })?;
        }
        Ok(reader.mesh)
    }
}

/// What stands behind the corners of a face, if it is written.
#[derive(Default)]
struct Surface {
    texture: Option<usize>,
    mix: Option<Mix>,
    /// That of all corners without one of their own.
    color: Option<[u8; 3]>,
}

#[derive(Default)]
struct Reader {
    mesh: Mesh,
    points: HashMap<String, usize>,
}

impl Reader {
    fn line(&mut self, number: usize, line: &str) -> Read<()> {
        let words: Vec<&str> = line.split_whitespace().collect();
        match words.as_slice() {
            [] => Ok(()),
            ["texture", rest @ ..] => self.texture(number, rest),
            ["point", rest @ ..] => self.point(rest),
            ["face", rest @ ..] => self.face(number, rest),
            ["smooth", rest @ ..] => self.smooth(rest),
            [other, ..] => Err(format!(
                "`{other}` is unknown; a line begins with `texture`, `point`, `face` or `smooth`"
            )),
        }
    }

    fn smooth(&mut self, words: &[&str]) -> Read<()> {
        let degrees = match words {
            [word] => word.parse().ok().filter(|degrees| *degrees <= 180),
            _ => None,
        };
        let degrees =
            degrees.ok_or("smooth light is written `smooth 60`, with 0 to 180 degrees")?;
        if self.mesh.smooth.replace(degrees).is_some() {
            return Err("there are two lines `smooth`".into());
        }
        Ok(())
    }

    fn texture(&mut self, line: usize, words: &[&str]) -> Read<()> {
        let (name, path, frames) = match words {
            [name, path] => (name, path, None),
            [name, path, frames @ ..] if frames.len() == 3 => (name, path, Some(frames)),
            _ => {
                let one = "`texture wood gfx/wood.png`";
                let two = "`texture water gfx/water.png 32 32 8`";
                return Err(format!("a texture is written {one}, or {two} with frames"));
            }
        };
        let name = self::name(name)?;
        if self.mesh.textures.iter().any(|t| t.name == name) {
            return Err(format!("there are two textures `{name}`"));
        }
        self.mesh.textures.push(Texture {
            name,
            path: (*path).to_owned(),
            frames: frames.map(self::frames).transpose()?,
            line,
        });
        Ok(())
    }

    fn point(&mut self, words: &[&str]) -> Read<()> {
        let [name, x, y, z] = words else {
            return Err("a point is written `point a 1 0.5 -1`".into());
        };
        let name = self::name(name)?;
        let at = [length(x)?, length(y)?, length(z)?];
        let index = self.mesh.points.len();
        if index == MAX_POINTS {
            return Err(format!("a mesh has at most {MAX_POINTS} points"));
        }
        if self.points.insert(name.clone(), index).is_some() {
            return Err(format!("there are two points `{name}`"));
        }
        self.mesh.points.push(Point { name, at });
        Ok(())
    }

    fn face(&mut self, line: usize, words: &[&str]) -> Read<()> {
        if self.mesh.faces.len() == MAX_FACES {
            return Err(format!("a mesh has at most {MAX_FACES} faces"));
        }
        let end = words
            .iter()
            .position(|w| w.starts_with('#') || w.contains('='));
        let (corners, rest) = words.split_at(end.unwrap_or(words.len()));
        let Surface {
            texture,
            mix,
            color,
        } = self.surface(rest)?;
        let common = color.unwrap_or(WHITE);
        if !matches!(corners.len(), 3 | 4) {
            let count = corners.len();
            return Err(format!("a face has 3 or 4 corners; this has {count}"));
        }
        let corner = |word: &&str| self.corner(word, texture.is_some(), common);
        let corners: Vec<Corner> = corners.iter().map(corner).collect::<Read<_>>()?;
        let twice = |(at, corner): (usize, &Corner)| {
            let mut before = corners[..at].iter();
            before.any(|other| other.point == corner.point)
        };
        if corners.iter().enumerate().any(twice) {
            return Err("two corners of the face are the same point".into());
        }
        self.mesh.faces.push(Face {
            corners,
            texture,
            mix,
            line,
        });
        Ok(())
    }

    /// What stands behind the corners of a face.
    fn surface(&self, words: &[&str]) -> Read<Surface> {
        let mut surface = Surface::default();
        for word in words {
            if let Some(name) = word.strip_prefix("texture=") {
                let found = self.mesh.textures.iter().position(|t| t.name == name);
                let missing = || format!("there is no texture `{name}` above");
                if surface
                    .texture
                    .replace(found.ok_or_else(missing)?)
                    .is_some()
                {
                    return Err("a face has one texture".into());
                }
            } else if let Some(name) = word.strip_prefix("mix=") {
                let missing = || format!("`{name}` is no way to mix; there are `half` and `add`");
                let mix = Mix::named(name).ok_or_else(missing)?;
                if surface.mix.replace(mix).is_some() {
                    return Err("a face is mixed in one way".into());
                }
            } else if word.starts_with('#') {
                if surface.color.replace(color(word)?).is_some() {
                    return Err(
                        "a face has one colour; write `a:#ff0000` for that of a corner".into(),
                    );
                }
            } else {
                return Err(format!(
                    "`{word}` is unknown; behind its corners a face has `texture=`, `mix=` and a \
                     colour"
                ));
            }
        }
        Ok(surface)
    }

    fn corner(&self, word: &str, textured: bool, common: [u8; 3]) -> Read<Corner> {
        let mut parts = word.split(':');
        let name = parts.next().unwrap_or_default();
        let point = self.points.get(name).copied();
        let point = point.ok_or_else(|| format!("there is no point `{name}` above"))?;
        let mut corner = Corner {
            point,
            place: [0; 2],
            color: common,
            normal: None,
        };
        let mut placed = false;
        for part in parts {
            if part.starts_with('#') {
                corner.color = color(part)?;
            } else if textured {
                corner.place = place(part)?;
                placed = true;
            } else {
                return Err(format!(
                    "`{word}` has a place on a texture, but the face has none"
                ));
            }
        }
        if textured && !placed {
            return Err(format!(
                "where is `{word}` on the texture? Write `{word}:0,0`"
            ));
        }
        Ok(corner)
    }
}

/// The width and height of a frame, and for how long each is seen.
fn frames(words: &[&str]) -> Read<Frames> {
    let number = |word: &str| word.parse::<u16>().ok().filter(|n| *n > 0);
    let numbers: Option<Vec<u16>> = words.iter().map(|word| number(word)).collect();
    let read = numbers.as_deref().and_then(|numbers| match *numbers {
        [width, height, pace] => Some(Frames {
            size: [width, height],
            pace: u8::try_from(pace).ok()?,
        }),
        _ => None,
    });
    read.ok_or_else(|| {
        format!(
            "`{}` is no width, height and time of frames, as `32 32 8` is; a frame is seen for \
             1 to 255 60ths of a second",
            words.join(" ")
        )
    })
}

/// A pixel of a texture.
fn place(word: &str) -> Read<[u16; 2]> {
    let number = |text: &str| text.parse().ok().filter(|n| *n <= MAX_SIDE);
    let read = word
        .split_once(',')
        .and_then(|(x, y)| Some([number(x)?, number(y)?]));
    read.ok_or_else(|| {
        format!("`{word}` is no place on a texture, as `0,32` is; they go up to {MAX_SIDE}")
    })
}

#[cfg(test)]
mod tests;
