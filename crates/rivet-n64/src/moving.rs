//! Textures that move: all their frames, one after the other, and what has to know which of
//! them is seen (`runtime/paint.s`).

use rivet_mips::{Item, Part, Value};
use rivet_mir::space::{Moving, Space};

use crate::texture::{self, image_label};

/// `moving`, a line for each with where the commands are that load it, its line in `pictures`,
/// the bytes of a frame and how many there are in a row. `loads` are the labels of all
/// commands that load a part of a texture, with its number.
///
/// Those of a line are the address of the first frame, as the chip wants it, and the addresses
/// of the words that have one, with 0 at the end.
pub fn table(space: &Space, there: &[bool], loads: &[(u16, String)]) -> Vec<Item> {
    let word = |label: String, add: u32| Item::Word(Value::Symbol(label, add as i32, Part::Whole));
    let number = |number: u32| Item::Word(Value::Number(number as i32));
    let mut lines = vec![Item::Align(4), Item::Label("moving".into())];
    let mut others = Vec::new();
    for (at, moving) in space.moving.iter().enumerate() {
        let texture = moving.texture;
        let shown = &space.textures[usize::from(texture)];
        let [columns, _] = grid(space, moving);
        lines.push(word(format!("moving{at}"), 0));
        lines.push(word(
            "pictures".into(),
            u32::from(texture) * texture::LINE_BYTES,
        ));
        lines.extend([number(texture::bytes_of(shown)), number(columns.into())]);
        others.push(Item::Label(format!("moving{at}")));
        others.push(match there[usize::from(texture)] {
            true => Item::Word(texture::physical(image_label(texture), 0)),
            false => number(0),
        });
        let mine = loads.iter().filter(|(number, _)| *number == texture);
        others.extend(mine.map(|(_, load)| word(load.clone(), texture::IMAGE_WORD * 4)));
        others.push(number(0));
    }
    lines.extend(others);
    lines
}

/// The frames of the textures that are `wanted`, as the chip reads them.
pub fn frames(space: &Space, wanted: &[bool]) -> Vec<Item> {
    let moving = space.moving.iter();
    let moving = moving.filter(|moving| wanted[usize::from(moving.texture)]);
    let items = moving.flat_map(|moving| {
        [
            Item::Align(8),
            Item::Label(image_label(moving.texture)),
            Item::Bytes(all_frames(space, moving)),
        ]
    });
    items.collect()
}

fn grid(space: &Space, moving: &Moving) -> [u16; 2] {
    moving.grid(&space.textures).unwrap_or_default()
}

/// From left to right and then down.
fn all_frames(space: &Space, moving: &Moving) -> Vec<u8> {
    let [columns, rows] = grid(space, moving);
    let numbers = [moving.texture, moving.frames];
    let [shown, all] = numbers.map(|number| &space.textures[usize::from(number)]);
    let size = [shown.width, shown.height];
    let places = (0..rows).flat_map(|row| (0..columns).map(move |column| [column, row]));
    let frame = |[column, row]: [u16; 2]| all.part([column * size[0], row * size[1]], size);
    places
        .flat_map(|place| texture::bytes(&frame(place)))
        .collect()
}
