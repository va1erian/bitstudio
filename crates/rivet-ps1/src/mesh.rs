//! Meshes as `runtime/mesh.s` reads them.

use std::collections::BTreeSet;

use rivet_mips::{Item, Part, Value};
use rivet_mir::space::{Face, Mesh};

use crate::faces::{Kind, SEEN, mode};
use crate::vram::Place;

/// The 1 KiB of fast memory in the processor (psx-spx `memorymap.md`), where the points
/// go of meshes that do not have more of them than there is room for.
pub const FAST: u32 = 0x1F80_0000;
/// The bytes of a corner while the runtime works on its face (`runtime/odd.s`).
pub const CORNER_BYTES: u32 = 24;
/// How much of the fast memory is for points. The runtime needs the rest for the ten corners
/// that a face has at most when it is cut (`runtime/cut.s`).
pub const POINT_BYTES: u32 = 0x400 - 10 * CORNER_BYTES;

/// The label of the memory for the points of the others.
const SLOW: &str = "seen";

impl Kind {
    fn of(face: &Face) -> Kind {
        Kind {
            is_quad: face.corners.len() == 4,
            is_textured: face.texture.is_some(),
            is_plain: face.is_plain(),
            mix: face.mix,
        }
    }
}

/// The kinds of faces that there are.
pub fn kinds(meshes: &[Mesh]) -> BTreeSet<Kind> {
    let faces = meshes.iter().flat_map(|mesh| &mesh.faces);
    faces.map(Kind::of).collect()
}

/// The bytes that the largest mesh needs for its points as they are seen.
pub fn most_bytes(meshes: &[Mesh]) -> u32 {
    meshes.iter().map(seen_bytes).max().unwrap_or(0)
}

/// Those that it needs of the slow memory.
pub fn slow_bytes(meshes: &[Mesh]) -> u32 {
    let bytes = most_bytes(meshes);
    if bytes > POINT_BYTES { bytes } else { 0 }
}

/// The label of the mesh `number`.
pub fn label(number: usize) -> String {
    format!("mesh{number}")
}

/// The addresses of the meshes, with that of `nothing` for those that are not `there`.
pub fn table(there: &[bool], nothing: &str) -> Vec<Item> {
    let entries = there.iter().enumerate();
    let entries = entries.map(|(number, there)| match there {
        true => address(&label(number)),
        false => address(nothing),
    });
    entries.collect()
}

/// What is behind the label of the mesh `number`. `places` are those of the textures.
pub fn items(number: usize, mesh: &Mesh, places: &[Option<Place>]) -> Vec<Item> {
    let mut items = Vec::new();
    points(mesh, &format!("normals{number}"), &mut items);
    // They keep their order: what comes first is drawn over what is as deep.
    for faces in mesh.faces.chunk_by(|a, b| Kind::of(a) == Kind::of(b)) {
        items.extend(faces.first().map(|face| address(&Kind::of(face).label())));
        items.push(word(faces.len() as u32));
        for face in faces {
            items.extend(record(face, places).into_iter().map(word));
        }
    }
    items.push(word(0));
    normals(mesh, format!("normals{number}"), &mut items);
    items
}

/// The points go through the second processor in threes, and there is always one.
fn threes(mesh: &Mesh) -> usize {
    mesh.points.len().div_ceil(3).max(1)
}

fn seen_bytes(mesh: &Mesh) -> u32 {
    threes(mesh) as u32 * 3 * SEEN
}

/// Where the points go when they are seen, how many threes there are, how many bits their
/// squares lack, where their normals are if they have any, and they. The square of a point
/// is where the second processor ignores it.
fn points(mesh: &Mesh, normals: &str, items: &mut Vec<Item>) {
    items.push(if seen_bytes(mesh) <= POINT_BYTES {
        word(FAST)
    } else {
        address(SLOW)
    });
    let (squares, bits) = mesh.squares();
    items.extend([threes(mesh) as u32, bits].map(word));
    items.push(if mesh.normals.is_empty() {
        word(0)
    } else {
        address(normals)
    });
    // The last one again until the last three are full.
    let points = || mesh.points.iter().zip(&squares);
    let last = points().next_back().unwrap_or((&[0; 3], &0));
    let points = points().chain(std::iter::repeat(last));
    for ([x, y, z], square) in points.take(threes(mesh) * 3) {
        items.push(word(pair(*x as u16, *y as u16)));
        items.push(word(pair(*z as u16, *square as u16)));
    }
}

/// Where points look, if they do, for as many as there are points in the program.
fn normals(mesh: &Mesh, label: String, items: &mut Vec<Item>) {
    let Some(last) = mesh.normals.last() else {
        return;
    };
    items.push(Item::Label(label));
    let normals = mesh.normals.iter().chain(std::iter::repeat(last));
    let normals = normals.take(threes(mesh) * 3);
    items.extend(normals.flat_map(|normal| vector(*normal)).map(word));
}

/// A face as `faces.rs` describes it.
fn record(face: &Face, places: &[Option<Place>]) -> Vec<u32> {
    let kind = Kind::of(face);
    // The chip wants the corners of a quad in the order of a Z.
    let order: &[usize] = if kind.is_quad {
        &[0, 1, 3, 2]
    } else {
        &[0, 1, 2]
    };
    let corners = || order.iter().map(|corner| &face.corners[*corner]);
    let mut offsets = [0; 4];
    for (offset, corner) in offsets.iter_mut().zip(corners()) {
        *offset = (u32::from(corner.point) * SEEN) as u16;
    }
    let [a, b, c, d] = offsets;
    let mut words = vec![pair(a, b), pair(c, d)];
    words.extend(vector(face.normal));
    words.extend(corners().take(kind.colors()).map(|corner| {
        let [red, green, blue] = corner.color;
        u32::from_le_bytes([red, green, blue, kind.command() as u8])
    }));
    let place = |number| places.get(usize::from(number)).copied().flatten();
    if let Some(place) = face.texture.and_then(place) {
        let attributes = [place.palette, place.page | mode(face.mix), place.white, 0];
        words.extend(corners().zip(attributes).map(|(corner, attribute)| {
            let [x, y] = [0, 1].map(|axis| place.corner[axis].wrapping_add(corner.place[axis]));
            pair(u16::from_le_bytes([x, y]), attribute)
        }));
    }
    words
}

fn vector([x, y, z]: [i16; 3]) -> [u32; 2] {
    [pair(x as u16, y as u16), pair(z as u16, 0)]
}

const fn pair(low: u16, high: u16) -> u32 {
    (high as u32) << 16 | low as u32
}

/// 32 bits as an item.
pub fn word(word: u32) -> Item {
    Item::Word(Value::Number(word as i32))
}

fn address(label: &str) -> Item {
    Item::Word(Value::Symbol(label.into(), 0, Part::Whole))
}

#[cfg(test)]
mod tests {
    use super::*;
    use rivet_mir::space::Corner;

    fn face(points: &[u16], texture: Option<u16>) -> Face {
        let corner = |point: &u16| Corner {
            point: *point,
            color: [1, 2, 3],
            place: [*point as u8, 9],
        };
        Face {
            corners: points.iter().map(corner).collect(),
            normal: [-1, 0, 4096],
            texture,
            mix: None,
        }
    }

    #[test]
    fn a_face_is_written_in_the_order_of_a_z() {
        let place = Place {
            page: 0x15,
            palette: 0x7800,
            white: 0x7FC0,
            corner: [16, 32],
        };
        let words = record(&face(&[1, 2, 3, 4], Some(0)), &[Some(place)]);
        let expected = [
            0x0010_0008,
            0x0018_0020,
            0x0000_FFFF,
            0x0000_1000,
            0x2C03_0201,
            0x7800_2911,
            0x0015_2912,
            0x7FC0_2914,
            0x0000_2913,
        ];
        assert_eq!(words, expected);
    }

    #[test]
    fn faces_of_a_kind_are_together_as_long_as_they_come_so() {
        let mesh = Mesh {
            points: vec![[1, 2, 3]; 4],
            faces: vec![
                face(&[0, 1, 2], None),
                face(&[1, 2, 3], None),
                face(&[0, 1, 2, 3], None),
            ],
            ..Mesh::default()
        };
        let items = items(0, &mesh, &[]);
        let labels = items.iter().filter_map(|item| match item {
            Item::Word(Value::Symbol(name, ..)) => Some(name.as_str()),
            _ => None,
        });
        assert_eq!(labels.collect::<Vec<_>>(), ["draw_20", "draw_28"]);
        // Six points of two words for the four, two groups, and the end.
        let words = items.iter().filter(|item| matches!(item, Item::Word(_)));
        assert_eq!(words.count(), 4 + 6 * 2 + 2 + 2 * 5 + 2 + 5 + 1);
    }

    #[test]
    fn large_meshes_get_other_memory() {
        let mesh = |points| Mesh {
            points: vec![[0; 3]; points],
            ..Mesh::default()
        };
        assert_eq!(slow_bytes(&[mesh(96), mesh(3)]), 0);
        assert_eq!(slow_bytes(&[mesh(97), mesh(1024)]), 1026 * 8);
    }
}
