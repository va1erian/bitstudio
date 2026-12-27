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
//!
//! Points have names and not numbers so that a new one does not change every face. A
//! `#` before a space, or at the beginning of a line, starts a comment.

use std::collections::HashMap;

use rivet_mir::space::{MAX_FACES, MAX_POINTS, MAX_SIDE, UNIT};

use crate::Error;

/// A mesh as it is written.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Mesh {
    /// The textures that its faces name.
    pub textures: Vec<Texture>,
    /// The points.
    pub points: Vec<Point>,
    /// The faces.
    pub faces: Vec<Face>,
}

/// A texture of a mesh.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Texture {
    /// What faces call it.
    pub name: String,
    /// The file of its picture, from the project's folder.
    pub path: String,
    /// The line it is on.
    pub line: usize,
}

/// A point.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Point {
    /// What faces call it.
    pub name: String,
    /// Where it is, in parts of a [`UNIT`].
    pub at: [i16; 3],
}

/// A face.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Face {
    /// Three or four.
    pub corners: Vec<Corner>,
    /// Which of the mesh's textures is on it.
    pub texture: Option<usize>,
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
}

/// The result of reading a part of a line. Whoever reads the line adds its number.
pub(crate) type Read<T> = Result<T, String>;

pub(crate) const WHITE: [u8; 3] = [255; 3];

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
            let read = reader.line(line_number, without_comment(line));
            read.map_err(|message| Error {
                line: line_number,
                message,
            })?;
        }
        Ok(reader.mesh)
    }
}

/// What stands before the comment of a line.
fn without_comment(line: &str) -> &str {
    let begins = |(at, _): &(usize, &str)| {
        let before = line[..*at].chars().next_back();
        let after = line[at + 1..].chars().next();
        line[..*at].trim().is_empty()
            || (before.is_some_and(char::is_whitespace) && after.is_none_or(char::is_whitespace))
    };
    let comment = line.match_indices('#').find(begins);
    line[..comment.map_or(line.len(), |(at, _)| at)].trim()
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
            [other, ..] => Err(format!(
                "`{other}` is unknown; a line begins with `texture`, `point` or `face`"
            )),
        }
    }

    fn texture(&mut self, line: usize, words: &[&str]) -> Read<()> {
        let [name, path] = words else {
            return Err("a texture is written `texture wood gfx/wood.png`".into());
        };
        let name = self::name(name)?;
        if self.mesh.textures.iter().any(|t| t.name == name) {
            return Err(format!("there are two textures `{name}`"));
        }
        self.mesh.textures.push(Texture {
            name,
            path: (*path).to_owned(),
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
        let (texture, common) = self.surface(rest)?;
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
            line,
        });
        Ok(())
    }

    /// What stands behind the corners of a face: its texture, and its colour.
    fn surface(&self, words: &[&str]) -> Read<(Option<usize>, [u8; 3])> {
        let (mut texture, mut common) = (None, None);
        for word in words {
            if let Some(name) = word.strip_prefix("texture=") {
                let found = self.mesh.textures.iter().position(|t| t.name == name);
                let missing = || format!("there is no texture `{name}` above");
                if texture.replace(found.ok_or_else(missing)?).is_some() {
                    return Err("a face has one texture".into());
                }
            } else if word.starts_with('#') {
                if common.replace(color(word)?).is_some() {
                    return Err(
                        "a face has one colour; write `a:#ff0000` for that of a corner".into(),
                    );
                }
            } else {
                return Err(format!(
                    "`{word}` is unknown; behind its corners a face has `texture=` and a colour"
                ));
            }
        }
        Ok((texture, common.unwrap_or(WHITE)))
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

fn name(word: &str) -> Read<String> {
    let known = |c: char| c.is_ascii_alphanumeric() || c == '_';
    if word.chars().all(known) {
        return Ok(word.to_owned());
    }
    Err(format!("`{word}` is no name of letters, digits and `_`"))
}

/// A number of units.
pub(crate) fn length(word: &str) -> Read<i16> {
    let most = f64::from(i16::MAX) / f64::from(UNIT);
    let value: f64 = word
        .parse()
        .map_err(|_| format!("`{word}` is not a number"))?;
    if value.abs() <= most {
        return Ok((value * f64::from(UNIT)).round() as i16);
    }
    Err(format!("`{word}` is too far; a mesh goes from -127 to 127"))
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

fn color(word: &str) -> Read<[u8; 3]> {
    let digits = word.strip_prefix('#').filter(|digits| digits.len() == 6);
    let value = digits.filter(|digits| digits.bytes().all(|b| b.is_ascii_hexdigit()));
    let value = value.and_then(|digits| u32::from_str_radix(digits, 16).ok());
    let [_, r, g, b] = value
        .ok_or_else(|| format!("a colour is written `#rrggbb`, not `{word}`"))?
        .to_be_bytes();
    Ok([r, g, b])
}

#[cfg(test)]
mod tests;
