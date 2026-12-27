//! What `runtime/streams.s` needs to know about sprites whose frames are sent when they
//! are drawn: a record of each such image, and its frames in the ROM.

use std::collections::HashMap;
use std::fmt::Write as _;

use rivet_mir::Target;
use rivet_mir::assets::Assets;

use crate::BuildError;
use crate::codegen::data::{MAX_TILES, write_command};

/// The state of a room, and what is known of a frame to be sent (`runtime/streams.s`).
const ROOM: u32 = 6;
const QUEUED: u32 = 10;
/// Where the sources of the frames begin in a record.
const SOURCES: usize = 30;
const TILE: usize = 32;
/// A DMA cannot go over the end of one of these: only the lower 17 bits of the source
/// address count up (Genesis Software Manual, "DMA").
const BANK: usize = 0x2_0000;

fn rooms(assets: &Assets) -> u32 {
    let images = assets.streams.iter();
    let rooms = images.filter_map(|s| assets.sprites.get(usize::from(s.image)));
    rooms.map(|image| image.frames.len() as u32).sum()
}

/// The work RAM it takes to keep track of them.
pub(crate) fn ram(assets: &Assets) -> u32 {
    rooms(assets) * (ROOM + QUEUED)
}

/// The records, and what the runtime keeps from `address` on. The sources of the frames
/// are filled in by [`append`].
pub(crate) fn records(out: &mut String, assets: &Assets, address: u32) -> Result<(), BuildError> {
    if !assets.has_valid_streams(Target::MegaDrive, MAX_TILES) {
        let message = "the frames of a sprite are malformed";
        return Err(BuildError::Invalid(message.into()));
    }
    if assets.streams.is_empty() {
        return Ok(());
    }
    let count = rooms(assets);
    let queue = address + ROOM * count;
    for (name, value) in [
        ("stream_rooms", address),
        ("stream_queue", queue),
        ("stream_queue_end", queue + QUEUED * count),
        ("stream_room_count", count),
        ("stream_count", assets.streams.len() as u32),
    ] {
        let _ = writeln!(out, "{name} equ {value}");
    }
    out.push_str("; The record of each image, or 0.\nstream_table:\n");
    for image in 0..assets.sprites.len() {
        let stream = assets
            .streams
            .iter()
            .position(|s| usize::from(s.image) == image);
        let label = stream.map_or("0".into(), |number| format!("stream{number}"));
        let _ = writeln!(out, "    dc.l {label}");
    }
    out.push_str("stream_list:\n");
    for number in 0..assets.streams.len() {
        let _ = writeln!(out, "    dc.l stream{number}");
    }
    let mut state = address;
    for (number, stream) in assets.streams.iter().enumerate() {
        let image = &assets.sprites[usize::from(stream.image)];
        let stages = [0, 32, 64, 96].map(|bit| ((stream.stages >> bit) as u32).to_string());
        let stages = stages.join(",");
        let _ = writeln!(
            out,
            "stream{number}:\n    dc.w {},{},{}\n    dc.l {state},{stages},stream{number}_rooms",
            image.frames.len() - 1,
            image.tiles(),
            stream.frames.len(),
        );
        for _ in &stream.frames {
            out.push_str("    dc.l 0\n");
        }
        let _ = writeln!(out, "stream{number}_rooms:");
        for room in &image.frames {
            let _ = writeln!(out, "    dc.l {}", write_command(room[0].tile));
        }
        state += ROOM * image.frames.len() as u32;
    }
    Ok(())
}

/// Puts the frames behind the rest of the ROM, and their addresses in the records.
pub(crate) fn append(rom: &mut Vec<u8>, assets: &Assets, symbols: &HashMap<String, u32>) {
    let mut places: HashMap<u16, u32> = HashMap::new();
    for (number, stream) in assets.streams.iter().enumerate() {
        let bytes = assets.sprites[usize::from(stream.image)].tiles() * TILE;
        let record = symbols[&format!("stream{number}")] as usize;
        for (frame, &first) in stream.frames.iter().enumerate() {
            let address = *places.entry(first).or_insert_with(|| {
                if rom.len() % BANK + bytes > BANK {
                    rom.resize(rom.len().next_multiple_of(BANK), 0);
                }
                let address = rom.len() as u32;
                rom.extend(&assets.streamed[usize::from(first) * TILE..][..bytes]);
                address
            });
            rom[record + SOURCES + 4 * frame..][..4].copy_from_slice(&address.to_be_bytes());
        }
    }
}
