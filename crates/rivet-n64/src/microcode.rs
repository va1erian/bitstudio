//! What runs on the RSP: `microcode/*.rsp`, put together for the cartridge.

use rivet_mips::{Error, Item};

use crate::rsp::{Microcode, assemble};

const SOURCES: [&str; 5] = [
    include_str!("../microcode/orders.rsp"),
    include_str!("../microcode/corners.rsp"),
    include_str!("../microcode/triangle.rsp"),
    include_str!("../microcode/parts.rsp"),
    include_str!("../microcode/cut.rsp"),
];

/// How many bytes of orders it fetches at once.
pub const ORDER_BYTES: u32 = 128;
/// The most bytes that a mesh is drawn with: with four lamps.
pub const STATE_BYTES: u32 = 176;
/// The bytes of its buffer for commands: a multiple of 64 KiB.
pub const BUFFER_BYTES: u32 = 0x2_0000;

fn assembled() -> Result<Microcode, Error> {
    let constants = [
        ("ORDER_BYTES", ORDER_BYTES),
        ("STATE_BYTES", STATE_BYTES),
        ("BUFFER_PAGES", BUFFER_BYTES >> 16),
    ];
    let constants = constants.map(|(name, value)| format!("{name} = {value}\n"));
    assemble(&(constants.concat() + &SOURCES.concat()))
}

/// The program and its data, as `rsp_code` and `rsp_data` with the ends of both, and where the
/// runtime writes what it is to do.
pub fn items() -> Result<(Vec<Item>, u32), Error> {
    let Microcode {
        mut code,
        mut data,
        labels,
    } = assembled()?;
    let mut items = Vec::new();
    for (name, bytes) in [("rsp_code", &mut code), ("rsp_data", &mut data)] {
        bytes.resize(bytes.len().next_multiple_of(8), 0);
        items.push(Item::Align(8));
        items.push(Item::Label(name.into()));
        items.push(Item::Bytes(std::mem::take(bytes)));
        items.push(Item::Label(format!("{name}_end")));
    }
    Ok((items, labels["begin"] as u32))
}
