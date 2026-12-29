//! Meshes as the runtime and the RSP read them.

mod batches;
mod pieces;

use rivet_mips::{Item, Value};
use rivet_mir::space::{Mesh, Mix, Texture};

use crate::texture;
use batches::{AT_ONCE, Batch, Sphere};

/// The bytes of a corner while the RSP has it, by which it names them.
const CORNER_BYTES: u16 = 32;
/// Orders for the RSP, in the upper bits of their first word (`microcode/orders.rsp`).
const DRAW: u32 = 2 << 28;
const COMMANDS: u32 = 3 << 28;

/// The meshes of a program, put together for the RSP.
pub struct Meshes<'a> {
    meshes: &'a [Mesh],
    textures: &'a [Texture],
    /// For each, the batches that cover what is behind them, and those that do not.
    batches: Vec<[Vec<Batch>; 2]>,
}

impl<'a> Meshes<'a> {
    /// The bytes for a mesh in [`Meshes::table`].
    pub const LINE_BYTES: u32 = 16;

    pub fn new(meshes: &'a [Mesh], textures: &'a [Texture]) -> Meshes<'a> {
        let batches = meshes.iter().map(|mesh| batches::batches(mesh, textures));
        Meshes {
            meshes,
            textures,
            batches: batches.collect(),
        }
    }

    /// `meshes`, with a sphere around each, how many batches it has that cover what is behind
    /// them and how many that do not, and where the line for the first of them is. One that is
    /// not `there` has zeros, and so no batches.
    pub fn table(&self, there: &[bool]) -> Vec<Item> {
        let mut items = vec![Item::Align(16), Item::Label("meshes".into())];
        let meshes = self.meshes.iter().zip(&self.batches).zip(there);
        for (number, ((mesh, all), there)) in meshes.enumerate() {
            if !there {
                items.push(Item::Bytes(vec![0; Meshes::LINE_BYTES as usize]));
                continue;
            }
            items.push(sphere(batches::sphere(mesh.points.iter().copied())));
            let counts = all
                .iter()
                .flat_map(|some| (some.len() as u16).to_be_bytes());
            items.push(Item::Bytes(counts.collect()));
            let first = Value::Symbol(format!("mesh{number}"), 0, rivet_mips::Part::Whole);
            items.push(Item::Word(first));
        }
        items
    }

    /// The meshes that are `wanted`: a line of 32 bytes for each batch, and then the batches.
    ///
    /// Such a line has a sphere, the order for the texture, or zeros, the order for the batch,
    /// and the number of its [`Kind`](crate::modes::Kind).
    pub fn items(&self, wanted: &[bool]) -> Vec<Item> {
        let mut items = Vec::new();
        for (number, all) in self.wanted(wanted) {
            items.extend([Item::Align(16), Item::Label(format!("mesh{number}"))]);
            for (at, batch) in all.iter().flatten().enumerate() {
                items.extend(line(batch, &format!("{number}_{at}")));
            }
            for (at, batch) in all.iter().flatten().enumerate() {
                if let Some((texture, window)) = batch.texture {
                    items.push(Item::Label(format!("load{number}_{at}")));
                    let all = &self.textures[usize::from(texture)];
                    items.extend(texture::load(texture, all, window));
                    if batch.kind.mix == Some(Mix::Add) {
                        items.extend(texture::load_brightness(texture, all));
                    }
                }
                items.push(Item::Label(format!("batch{number}_{at}")));
                items.push(Item::Bytes(data(batch)));
            }
        }
        items
    }

    /// The labels of all commands in the meshes that are `there` that load a part of a
    /// texture, and its number.
    pub fn loads(&self, there: &[bool]) -> Vec<(u16, String)> {
        let all = self.wanted(there).flat_map(|(number, all)| {
            let textures = all.iter().flatten().map(|batch| batch.texture);
            let loads = textures.enumerate();
            loads.filter_map(move |(at, texture)| Some((texture?.0, format!("load{number}_{at}"))))
        });
        all.collect()
    }

    fn wanted(&self, wanted: &[bool]) -> impl Iterator<Item = (usize, &[Vec<Batch>; 2])> {
        let all = self.batches.iter().enumerate().zip(wanted);
        all.filter(|(_, wanted)| **wanted).map(|(one, _)| one)
    }
}

fn sphere(sphere: Sphere) -> Item {
    let [x, y, z] = sphere.middle.map(|n| n as u16);
    let all = [x, y, z, sphere.radius];
    Item::Bytes(all.iter().flat_map(|n| n.to_be_bytes()).collect())
}

fn line(batch: &Batch, name: &str) -> Vec<Item> {
    let number = |number: u32| Item::Word(Value::Number(number as i32));
    let is_textured = batch.kind.is_textured;
    let texture = match is_textured {
        true => [
            number(COMMANDS | texture::LOAD_BYTES),
            Item::Word(texture::physical(format!("load{name}"), 0)),
        ],
        false => [number(0), number(0)],
    };
    let blocks = batch.corners.len().div_ceil(AT_ONCE) as u32;
    // The highest bit of the address says that there is a texture.
    let mark = if is_textured { i32::MIN } else { 0 };
    let order = [
        number(DRAW | blocks << 16 | batch.triangles.len() as u32),
        Item::Word(texture::physical(format!("batch{name}"), mark)),
    ];
    let mut items = vec![sphere(batch.sphere())];
    items.extend(texture);
    items.extend(order);
    items.extend([number(batch.kind.number() as u32), number(0)]);
    items
}

/// The corners of a batch in blocks of eight, each with all `x` first, and then its triangles.
fn data(batch: &Batch) -> Vec<u8> {
    let mut data = Vec::new();
    for block in batch.corners.chunks(AT_ONCE) {
        let filled = || {
            block
                .iter()
                .chain(std::iter::repeat(&block[0]))
                .take(AT_ONCE)
        };
        for axis in 0..3 {
            data.extend(filled().flat_map(|corner| corner.point[axis].to_be_bytes()));
        }
        for axis in 0..2 {
            data.extend(filled().flat_map(|corner| corner.place[axis].to_be_bytes()));
        }
        for axis in 0..3 {
            data.extend(filled().map(|corner| corner.looks[axis] as u8));
        }
        for part in 0..3 {
            data.extend(filled().map(|corner| corner.color[part]));
        }
    }
    let numbers = batch.triangles.as_flattened().iter();
    data.extend(numbers.flat_map(|n| (u16::from(*n) * CORNER_BYTES).to_be_bytes()));
    data.resize(data.len().next_multiple_of(8), 0);
    data
}

#[cfg(test)]
mod tests {
    use super::*;
    use rivet_mir::space::{Corner, Face};

    #[test]
    fn a_batch_has_blocks_and_triangles() {
        let corner = |point| Corner {
            point,
            color: [point as u8, 2, 3],
            place: [0; 2],
        };
        let mesh = Mesh {
            points: vec![[1, -1, 7], [2, -2, 8], [3, -3, 9]],
            normals: Vec::new(),
            faces: vec![Face {
                corners: (0..3).map(corner).collect(),
                normal: [0, 0, -4096],
                texture: None,
                mix: None,
            }],
        };
        let [covering, _] = batches::batches(&mesh, &[]);
        let data = data(&covering[0]);
        assert_eq!(data.len(), 128 + 8);
        // The rest of a block repeats its first corner.
        assert_eq!(data[..8], [0, 1, 0, 2, 0, 3, 0, 1]);
        assert_eq!(data[16..20], [0xFF, 0xFF, 0xFF, 0xFE]);
        assert_eq!(data[96..104], [0x81; 8], "they look to the viewer");
        assert_eq!(data[104..108], [0, 1, 2, 0]);
        assert_eq!(data[128..134], [0, 0, 0, 32, 0, 64]);
    }
}
