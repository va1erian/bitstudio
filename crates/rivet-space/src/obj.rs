//! Reading meshes that other programs wrote, as Wavefront OBJ files.
//!
//! Of the format, this knows points (`v`), with a colour behind them as Blender writes it,
//! places on textures (`vt`), normals (`vn`), faces (`f`), and materials (`mtllib`, `usemtl`).
//! Everything else is for other uses and passed over. A face looks to where its corners go
//! around, so that normals only count if those of its corners differ: then light is smooth
//! on it. All objects and groups of a file become one mesh.
//!
//! The format has `z` coming towards the viewer and corners that go counterclockwise. Here
//! both are the other way around, as in a `.mesh` file.

mod material;

use std::collections::HashMap;

use rivet_mir::space::{MAX_FACES, MAX_POINTS};

use crate::build::scaled;
use crate::text::{Read, WHITE, length, number};
use crate::{Corner, Error, Face, Mesh, Point, Texture};

pub use material::Material;

/// How far beyond an edge of its texture a corner may lie, as numbers are rounded when they
/// are written.
const NEARLY: f64 = 0.001;

/// The farthest place on a texture that means anything, in repeats of it.
const FARTHEST: f64 = 10_000.0;

/// An OBJ file as it is written.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Obj {
    /// The files that its materials are in.
    pub libraries: Vec<Library>,
    points: Vec<ObjPoint>,
    /// `u` to the right and `v` up, 1 being a whole texture.
    places: Vec<[f64; 2]>,
    /// Where corners look, with 4096 for a length of 1. Some files have a few without a length.
    normals: Vec<Option<[i16; 3]>>,
    /// The materials that faces are made of.
    materials: Vec<Library>,
    faces: Vec<ObjFace>,
}

/// Something that a file names: another file, or a material in one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Library {
    /// The name as it is written.
    pub name: String,
    /// The line it is on.
    pub line: usize,
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct ObjPoint {
    at: [i16; 3],
    color: Option<[u8; 3]>,
}

#[derive(Clone, Debug, PartialEq)]
struct ObjFace {
    corners: Vec<ObjCorner>,
    material: Option<usize>,
    line: usize,
}

/// The numbers of a point and, perhaps, of a place on a texture and of a normal.
#[derive(Clone, Copy, Debug, PartialEq)]
struct ObjCorner {
    point: usize,
    place: Option<usize>,
    normal: Option<usize>,
}

impl Obj {
    /// Reads the text of an OBJ file.
    ///
    /// # Errors
    ///
    /// The first line that is wrong.
    pub fn parse(text: &str) -> Result<Obj, Error> {
        let mut obj = Obj::default();
        each_line(text, |number, word, rest| obj.line(number, word, rest))?;
        Ok(obj)
    }

    fn line(&mut self, line: usize, word: &str, rest: &str) -> Read<()> {
        let named = || Library {
            name: rest.to_owned(),
            line,
        };
        match word {
            "v" => self.points.push(point(rest)?),
            "vt" => self.places.push(place(rest)?),
            "vn" => self.normals.push(normal(rest)?),
            "f" => self.face(line, rest)?,
            "mtllib" => self.libraries.push(named()),
            "usemtl" => self.materials.push(named()),
            _ => {}
        }
        Ok(())
    }

    fn face(&mut self, line: usize, rest: &str) -> Read<()> {
        let corner = |word: &str| {
            let mut numbers = word.split('/');
            let point = numbers.next().unwrap_or_default();
            let point = index(point, self.points.len(), "point")?;
            let mut other = |len: usize, what: &str| {
                let number = numbers.next().filter(|number| !number.is_empty());
                number.map(|number| index(number, len, what)).transpose()
            };
            Ok(ObjCorner {
                point,
                place: other(self.places.len(), "place")?,
                normal: other(self.normals.len(), "normal")?,
            })
        };
        let mut corners: Vec<_> = words(rest).map(corner).collect::<Read<_>>()?;
        if corners.len() < 3 {
            let count = corners.len();
            return Err(format!("a face has at least 3 corners; this has {count}"));
        }
        // Clockwise, still beginning with the first.
        corners[1..].reverse();
        self.faces.push(ObjFace {
            corners,
            material: self.materials.len().checked_sub(1),
            line,
        });
        Ok(())
    }

    /// The mesh, with its materials from the [libraries](Obj::libraries). `size` finds the
    /// width and height of a texture by its file.
    ///
    /// Points at the same place become one. Faces without an area are left out, as other
    /// programs write them and nothing would be seen of them. One with more than four
    /// corners is cut from its first corner on.
    ///
    /// # Errors
    ///
    /// When there is too much of anything, a material or a texture is missing, or one
    /// repeats on a face.
    pub fn mesh(
        &self,
        materials: &[Material],
        mut size: impl FnMut(&str) -> Read<[u16; 2]>,
    ) -> Result<Mesh, Error> {
        let mut builder = Builder::default();
        for face in &self.faces {
            let built = self.looks(face, materials).and_then(|material| {
                let skin = material.and_then(|material| material.texture.as_deref());
                let skin = skin.map(|path| size(path).map(|size| (path, size)));
                let skin = skin.transpose()?;
                builder.face(self, face, skin, material)
            });
            built.map_err(|message| Error {
                line: face.line,
                message,
            })?;
        }
        Ok(builder.mesh)
    }

    /// What a face is made of. Without any library, all is white.
    fn looks<'m>(&self, face: &ObjFace, materials: &'m [Material]) -> Read<Option<&'m Material>> {
        let Some(material) = face.material.filter(|_| !self.libraries.is_empty()) else {
            return Ok(None);
        };
        let name = &self.materials[material].name;
        let found = materials.iter().find(|material| material.name == *name);
        found
            .map(Some)
            .ok_or_else(|| format!("there is no material `{name}`"))
    }

    /// Where the corners of a face lie on a texture, in pixels from the upper left.
    fn on_texture(&self, face: &ObjFace, size: [u16; 2]) -> Read<Vec<[u16; 2]>> {
        let place = |corner: &ObjCorner| corner.place.map(|place| self.places[place]);
        let places: Option<Vec<[f64; 2]>> = face.corners.iter().map(place).collect();
        let places = places.ok_or("a corner of the face has no place on the texture")?;
        let mut pixels = vec![[0; 2]; places.len()];
        for axis in [0, 1] {
            // Which repeat of the texture it is does not matter, as long as it is one.
            let least = places.iter().map(|p| p[axis]).fold(f64::MAX, f64::min);
            let first = (least + NEARLY).floor();
            for (pixel, place) in pixels.iter_mut().zip(&places) {
                let along = place[axis] - first;
                if along > 1.0 + NEARLY {
                    return Err("the texture repeats on the face; cut the face there".into());
                }
                // `v` goes up, and pixels are counted down.
                let along = if axis == 0 { along } else { 1.0 - along };
                pixel[axis] = (along.clamp(0.0, 1.0) * f64::from(size[axis])).round() as u16;
            }
        }
        Ok(pixels)
    }
}

/// The mesh as far as it is made.
#[derive(Default)]
struct Builder {
    mesh: Mesh,
    points: HashMap<[i16; 3], usize>,
}

impl Builder {
    fn face(
        &mut self,
        obj: &Obj,
        face: &ObjFace,
        skin: Option<(&str, [u16; 2])>,
        material: Option<&Material>,
    ) -> Read<()> {
        let color = material.map_or(WHITE, |material| material.color);
        let mix = material.and_then(|material| material.mix);
        let texture = skin.map(|(path, _)| self.texture(path, face.line));
        let places = match skin {
            Some((_, size)) => obj.on_texture(face, size)?,
            None => vec![[0; 2]; face.corners.len()],
        };
        let mut corners: Vec<Corner> = Vec::with_capacity(face.corners.len());
        for (corner, place) in face.corners.iter().zip(places) {
            let ObjPoint { at, color: own } = obj.points[corner.point];
            corners.push(Corner {
                point: self.point(at)?,
                place,
                // The colour of a material is not that of its texture as well.
                color: own.unwrap_or(if skin.is_some() { WHITE } else { color }),
                normal: corner.normal.and_then(|normal| obj.normals[normal]),
            });
        }
        // Points that are nearly the same are the same by now.
        corners.dedup_by_key(|corner| corner.point);
        while corners.len() > 1 && corners[0].point == corners[corners.len() - 1].point {
            corners.pop();
        }
        let mut at = 1;
        while at + 1 < corners.len() {
            let end = (at + 3).min(corners.len());
            let part: Vec<Corner> = [corners[0]]
                .into_iter()
                .chain(corners[at..end].iter().copied())
                .collect();
            self.part(Face {
                corners: part,
                texture,
                mix,
                line: face.line,
            })?;
            at = end - 1;
        }
        Ok(())
    }

    /// Adds a face of three or four corners, if there is anything of it to be seen.
    fn part(&mut self, face: Face) -> Read<()> {
        if self.mesh.normal(&face.corners).is_none() {
            return Ok(());
        }
        if self.mesh.faces.len() == MAX_FACES {
            return Err(format!("a mesh has at most {MAX_FACES} faces"));
        }
        self.mesh.faces.push(face);
        Ok(())
    }

    fn point(&mut self, at: [i16; 3]) -> Read<usize> {
        let next = self.mesh.points.len();
        if let Some(point) = self.points.get(&at) {
            return Ok(*point);
        }
        if next == MAX_POINTS {
            return Err(format!("a mesh has at most {MAX_POINTS} points"));
        }
        self.points.insert(at, next);
        let name = format!("p{next}");
        self.mesh.points.push(Point { name, at });
        Ok(next)
    }

    fn texture(&mut self, path: &str, line: usize) -> usize {
        let textures = &mut self.mesh.textures;
        let known = textures.iter().position(|texture| texture.path == path);
        known.unwrap_or_else(|| {
            textures.push(Texture {
                name: format!("t{}", textures.len()),
                path: path.to_owned(),
                frames: None,
                line,
            });
            textures.len() - 1
        })
    }
}

/// Gives each line that says something to `read`: its number, its first word, and the rest.
fn each_line(text: &str, mut read: impl FnMut(usize, &str, &str) -> Read<()>) -> Result<(), Error> {
    for (index, line) in text.trim_start_matches('\u{feff}').lines().enumerate() {
        let line = line.trim();
        let (word, rest) = line.split_once(char::is_whitespace).unwrap_or((line, ""));
        if word.is_empty() || word.starts_with('#') {
            continue;
        }
        read(index + 1, word, rest.trim()).map_err(|message| Error {
            line: index + 1,
            message,
        })?;
    }
    Ok(())
}

/// The words before a comment.
fn words(text: &str) -> impl Iterator<Item = &str> {
    text.split_whitespace()
        .take_while(|word| !word.starts_with('#'))
}

fn point(text: &str) -> Read<ObjPoint> {
    let words: Vec<&str> = words(text).collect();
    let [x, y, z, rest @ ..] = words.as_slice() else {
        return Err("a point is written `v 1 0.5 -1`".into());
    };
    let [x, y, z] = [length(x)?, length(y)?, length(z)?];
    let color = match rest {
        [r, g, b] => Some(color([r, g, b])?),
        // Nothing, or a weight, which is for curves.
        _ => None,
    };
    Ok(ObjPoint {
        at: [x, y, -z],
        color,
    })
}

/// Where a corner looks, unless that is nowhere.
fn normal(text: &str) -> Read<Option<[i16; 3]>> {
    let numbers: Vec<f64> = words(text).map(number).collect::<Read<_>>()?;
    let [x, y, z] = numbers[..] else {
        return Err("a normal is written `vn 0 1 0`".into());
    };
    Ok(scaled([x, y, -z]))
}

fn place(text: &str) -> Read<[f64; 2]> {
    let mut words = words(text);
    let mut number = || {
        let word = words.next().unwrap_or_default();
        let number = word.parse().ok();
        let number = number.filter(|number: &f64| number.abs() <= FARTHEST);
        number.ok_or_else(|| format!("`{word}` is no place on a texture, as `0.5` is"))
    };
    Ok([number()?, number()?])
}

/// The colour that three numbers from 0 to 1 are.
fn color(parts: [&str; 3]) -> Read<[u8; 3]> {
    let mut color = [0; 3];
    for (part, word) in color.iter_mut().zip(parts) {
        let number: Option<f64> = word.parse().ok();
        let number = number.filter(|number| (0.0..=1.0).contains(number));
        let number = number.ok_or_else(|| format!("`{word}` is no part of a colour, 0 to 1"))?;
        *part = (number * 255.0).round() as u8;
    }
    Ok(color)
}

/// The place in a list that a number means: 1 is the first, and -1 the last so far.
fn index(word: &str, len: usize, what: &str) -> Read<usize> {
    let number: i64 = word
        .parse()
        .map_err(|_| format!("`{word}` is not the number of a {what}"))?;
    let at = match number {
        1.. => usize::try_from(number - 1).ok(),
        _ => len.checked_sub(number.unsigned_abs() as usize),
    };
    at.filter(|at| *at < len)
        .ok_or_else(|| format!("there is no {what} {number} above"))
}

#[cfg(test)]
mod tests;
