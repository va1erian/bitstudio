//! Reads the lines of a mesh.

use std::collections::HashMap;

use rivet_mir::space::{MAX_FACES, MAX_POINTS, MAX_SIDE, Mix};

use super::{Corner, Face, Frames, Mesh, Point, Texture};
use crate::text::{Read, WHITE, color, length, name};

/// What stands behind the corners of a face, if it is written.
#[derive(Default)]
struct Surface {
    texture: Option<usize>,
    mix: Option<Mix>,
    /// That of all corners without one of their own.
    color: Option<[u8; 3]>,
}

/// What a line of a mesh says. Nothing in it knows the number of the line.
#[derive(PartialEq)]
pub(crate) enum Said {
    Texture(Texture),
    Smooth(u8),
    Point(Point),
    Face(Face),
}

/// What faces can name.
#[derive(Default)]
pub(crate) struct Names {
    points: HashMap<String, usize>,
    textures: HashMap<String, usize>,
}

impl Mesh {
    /// Adds what was read on the line with this number.
    pub(crate) fn add(&mut self, said: Said, line: usize, names: &mut Names) -> Read<()> {
        match said {
            Said::Texture(texture) => {
                let name = texture.name.clone();
                if names.textures.contains_key(&name) {
                    return Err(format!("there are two textures `{name}`"));
                }
                names.textures.insert(name, self.textures.len());
                self.textures.push(Texture { line, ..texture });
            }
            Said::Smooth(degrees) => {
                if self.smooth.replace(degrees).is_some() {
                    return Err("there are two lines `smooth`".into());
                }
            }
            Said::Point(point) => {
                if self.points.len() == MAX_POINTS {
                    return Err(format!("a mesh has at most {MAX_POINTS} points"));
                }
                let name = point.name.clone();
                if names.points.contains_key(&name) {
                    return Err(format!("there are two points `{name}`"));
                }
                names.points.insert(name, self.points.len());
                self.points.push(point);
            }
            Said::Face(face) => {
                if self.faces.len() == MAX_FACES {
                    return Err(format!("a mesh has at most {MAX_FACES} faces"));
                }
                self.faces.push(Face { line, ..face });
            }
        }
        Ok(())
    }
}

/// Reads a line without its comment that is not empty.
pub(crate) fn said(line: &str, names: &Names) -> Read<Said> {
    let words: Vec<&str> = line.split_whitespace().collect();
    match words.as_slice() {
        ["texture", rest @ ..] => texture(rest).map(Said::Texture),
        ["point", rest @ ..] => point(rest).map(Said::Point),
        ["face", rest @ ..] => names.face(rest).map(Said::Face),
        ["smooth", rest @ ..] => smooth(rest).map(Said::Smooth),
        [other, ..] => Err(format!(
            "`{other}` is unknown; a line begins with `texture`, `point`, `face` or `smooth`"
        )),
        [] => Err("there is nothing on the line".into()),
    }
}

fn smooth(words: &[&str]) -> Read<u8> {
    let degrees = match words {
        [word] => word.parse().ok().filter(|degrees| *degrees <= 180),
        _ => None,
    };
    degrees.ok_or_else(|| "smooth light is written `smooth 60`, with 0 to 180 degrees".into())
}

fn texture(words: &[&str]) -> Read<Texture> {
    let (name, path, frames) = match words {
        [name, path] => (name, path, None),
        [name, path, frames @ ..] if frames.len() == 3 => (name, path, Some(frames)),
        _ => {
            let one = "`texture wood gfx/wood.png`";
            let two = "`texture water gfx/water.png 32 32 8`";
            return Err(format!("a texture is written {one}, or {two} with frames"));
        }
    };
    Ok(Texture {
        name: self::name(name)?,
        path: (*path).to_owned(),
        frames: frames.map(self::frames).transpose()?,
        line: 0,
    })
}

fn point(words: &[&str]) -> Read<Point> {
    let [name, x, y, z] = words else {
        return Err("a point is written `point a 1 0.5 -1`".into());
    };
    let name = self::name(name)?;
    let at = [length(x)?, length(y)?, length(z)?];
    Ok(Point { name, at })
}

impl Names {
    /// Those of a mesh.
    pub(crate) fn of(mesh: &Mesh) -> Names {
        let points = mesh.points.iter().map(|point| point.name.clone());
        let textures = mesh.textures.iter().map(|texture| texture.name.clone());
        Names {
            points: points.zip(0..).collect(),
            textures: textures.zip(0..).collect(),
        }
    }

    fn face(&self, words: &[&str]) -> Read<Face> {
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
        Ok(Face {
            corners,
            texture,
            mix,
            line: 0,
        })
    }

    /// What stands behind the corners of a face.
    fn surface(&self, words: &[&str]) -> Read<Surface> {
        let mut surface = Surface::default();
        for word in words {
            if let Some(name) = word.strip_prefix("texture=") {
                let found = self.textures.get(name).copied();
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
