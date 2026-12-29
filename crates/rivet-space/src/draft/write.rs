//! Writes a mesh as a person would have.

use rivet_mir::space::UNIT;

use super::Draft;
use crate::mesh::read::{Names, Said, said};
use crate::note::{Note, push};
use crate::text::{WHITE, hex, short};
use crate::{Corner, Face, Mesh, Point, Texture};

/// A line of the file. A number says which of its kind it is.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Row {
    /// Only comments, whose line is gone.
    Loose(usize),
    Texture(usize),
    Smooth,
    Point(usize),
    Face(usize),
}

impl Draft {
    /// The text of the mesh's file. Lines that say what they said when they were read are as
    /// they were then, and at the same place.
    pub fn to_text(&self) -> String {
        let names = Names::of(&self.mesh);
        let mut text = String::new();
        for row in self.rows() {
            let (note, says) = match row {
                Row::Loose(number) => {
                    push(&mut text, &self.loose[number].above);
                    continue;
                }
                Row::Texture(number) => {
                    let texture = self.mesh.textures[number].clone();
                    let says = Said::Texture(Texture { line: 0, ..texture });
                    (&self.textures[number], says)
                }
                Row::Smooth => {
                    let degrees = self.mesh.smooth.unwrap_or_default();
                    (&self.smooth, Said::Smooth(degrees))
                }
                Row::Point(number) => {
                    let point = self.mesh.points[number].clone();
                    (&self.points[number], Said::Point(point))
                }
                Row::Face(number) => {
                    let face = self.mesh.faces[number].clone();
                    (&self.faces[number], Said::Face(Face { line: 0, ..face }))
                }
            };
            let the_same = |line: &str| said(line, &names).is_ok_and(|said| said == says);
            note.write(&mut text, the_same, || line(&self.mesh, &says));
        }
        push(&mut text, &self.end);
        text
    }

    /// What there is, line by line. What is new comes behind the last of its kind.
    fn rows(&self) -> Vec<Row> {
        let mut rows: Vec<(usize, Row)> = Vec::new();
        for (number, note) in self.loose.iter().enumerate() {
            rows.push((note.number, Row::Loose(number)));
        }
        let mut last = place(&mut rows, 0, &self.textures, Row::Texture);
        if self.mesh.smooth.is_some() {
            let smooth = std::slice::from_ref(&self.smooth);
            last = place(&mut rows, last, smooth, |_| Row::Smooth);
        }
        last = place(&mut rows, last, &self.points, Row::Point);
        place(&mut rows, last, &self.faces, Row::Face);
        rows.sort();
        self.with_names_first(rows.into_iter().map(|(_, row)| row))
    }

    /// The same rows, but what a face names is above it: one that was there may have got a new
    /// point.
    fn with_names_first(&self, rows: impl Iterator<Item = Row>) -> Vec<Row> {
        let mut written = Vec::new();
        let mut textures = vec![false; self.mesh.textures.len()];
        let mut points = vec![false; self.mesh.points.len()];
        let mut write = |row: Row| {
            let was_there = match row {
                Row::Texture(number) => std::mem::replace(&mut textures[number], true),
                Row::Point(number) => std::mem::replace(&mut points[number], true),
                _ => false,
            };
            if !was_there {
                written.push(row);
            }
        };
        for row in rows {
            if let Row::Face(number) = row {
                let face = &self.mesh.faces[number];
                face.texture
                    .map(Row::Texture)
                    .into_iter()
                    .for_each(&mut write);
                let corners = face.corners.iter();
                corners.map(|c| Row::Point(c.point)).for_each(&mut write);
            }
            write(row);
        }
        written
    }
}

/// Adds rows with the numbers of their lines. One without a number takes that of the row before
/// it, or `last` if it is the first. Gives the largest number so far.
fn place(
    rows: &mut Vec<(usize, Row)>,
    last: usize,
    notes: &[Note],
    row: impl Fn(usize) -> Row,
) -> usize {
    let mut before = last;
    let mut largest = last;
    for (number, note) in notes.iter().enumerate() {
        if note.number > 0 {
            before = note.number;
        }
        largest = largest.max(before);
        rows.push((before, row(number)));
    }
    largest
}

/// A line that is written anew.
fn line(mesh: &Mesh, says: &Said) -> String {
    match says {
        Said::Texture(it) => texture(it),
        Said::Smooth(degrees) => format!("smooth {degrees}"),
        Said::Point(it) => point(it),
        Said::Face(it) => face(mesh, it),
    }
}

fn texture(texture: &Texture) -> String {
    let Texture { name, path, .. } = texture;
    let frames = texture.frames.map_or(String::new(), |frames| {
        let [width, height] = frames.size;
        format!(" {width} {height} {}", frames.pace)
    });
    format!("texture {name} {path}{frames}")
}

fn point(point: &Point) -> String {
    let [x, y, z] = point.at.map(length);
    format!("point {} {x} {y} {z}", point.name)
}

/// A length in units. Three digits are enough to read the same part of a [`UNIT`] again.
fn length(parts: i16) -> String {
    short(&format!("{:.3}", f64::from(parts) / f64::from(UNIT)))
}

fn face(mesh: &Mesh, face: &Face) -> String {
    let common = common_color(&face.corners);
    let mut text = "face".to_owned();
    for corner in &face.corners {
        text.push(' ');
        text.push_str(&mesh.points[corner.point].name);
        if face.texture.is_some() {
            let [x, y] = corner.place;
            text.push_str(&format!(":{x},{y}"));
        }
        if corner.color != common {
            text.push_str(&format!(":{}", hex(corner.color)));
        }
    }
    if let Some(texture) = face.texture {
        text.push_str(&format!(" texture={}", mesh.textures[texture].name));
    }
    if let Some(mix) = face.mix {
        text.push_str(&format!(" mix={}", mix.name()));
    }
    if common != WHITE {
        text.push_str(&format!(" {}", hex(common)));
    }
    text
}

/// The colour that most corners have, and the first of them if there are several.
fn common_color(corners: &[Corner]) -> [u8; 3] {
    let count = |color: [u8; 3]| corners.iter().filter(|c| c.color == color).count();
    let colors = corners.iter().map(|corner| corner.color);
    colors
        .rev()
        .max_by_key(|color| count(*color))
        .unwrap_or(WHITE)
}
