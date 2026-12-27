//! What `runtime/streams.s` needs to know about sprites whose frames are sent when they
//! are drawn: `stream_data`, and the frames in the ROM.

use std::collections::HashMap;
use std::fmt::Write as _;

use rivet_mir::Target;
use rivet_mir::assets::{Assets, SpriteImage, Stream};

use crate::data::{SPRITE_TILES, bytes};

/// The state of a room, and what is known of a frame to be sent (`runtime/streams.s`).
const ROOM: usize = 4;
const QUEUED: usize = 6;
/// Bytes of a planar tile.
const TILE: usize = 32;
/// The most tiles of a block of the ROM, which is placed whole in one bank. A transfer
/// cannot cross into another.
const BLOCK: usize = 512;
/// Where the tiles of sprites begin in video memory, in words (`docs/architecture.md`,
/// "Memory maps"), and those of one.
const SPRITE_AREA: usize = 0x6000;
const TILE_WORDS: usize = 16;

/// The words of a record before the places of its rooms.
const RECORD: usize = 14;

fn image<'a>(assets: &'a Assets, stream: &Stream) -> Option<&'a SpriteImage> {
    assets.sprites.get(usize::from(stream.image))
}

fn rooms(assets: &Assets) -> usize {
    let images = assets.streams.iter().filter_map(|s| image(assets, s));
    images.map(|image| image.frames.len()).sum()
}

/// The work RAM it takes to keep track of them.
pub(crate) fn ram(assets: &Assets) -> u32 {
    (rooms(assets) * (ROOM + QUEUED)) as u32
}

/// The frames as they are in the ROM: the text of each block, and for each frame, by its
/// first tile, a label with an offset.
fn frames(assets: &Assets) -> (Vec<String>, HashMap<u16, String>) {
    let mut blocks: Vec<Vec<u8>> = vec![Vec::new()];
    let mut places = HashMap::new();
    for stream in &assets.streams {
        let size = image(assets, stream).map_or(0, SpriteImage::tiles) * TILE;
        for &first in &stream.frames {
            if places.contains_key(&first) {
                continue;
            }
            if blocks[blocks.len() - 1].len() + size > BLOCK * TILE {
                blocks.push(Vec::new());
            }
            let number = blocks.len() - 1;
            let block = &mut blocks[number];
            places.insert(first, format!("stream_tiles_{number} + {}", block.len()));
            block.extend(&assets.streamed[usize::from(first) * TILE..][..size]);
        }
    }
    let texts = blocks.iter().enumerate();
    let texts = texts.map(|(i, data)| bytes(&format!("stream_tiles_{i}"), data));
    (texts.collect(), places)
}

/// The words of a record at byte `at`, of which the rooms' state is at `state`, and
/// `sources` the offsets of its frames' sources.
fn record(
    stream: &Stream,
    image: &SpriteImage,
    at: usize,
    state: usize,
    sources: &[usize],
) -> Vec<usize> {
    let (width, height) = (usize::from(image.width / 8), usize::from(image.height / 8));
    // Each row is a transfer, and takes as long to set up as a tile takes.
    let cost = height * (width + 1) + 2;
    let rooms = image.frames.len();
    let mut words = vec![rooms * ROOM, state, width * TILE, height, cost];
    words.extend((0..8).map(|word| usize::from((stream.stages >> (16 * word)) as u16)));
    words.push(at + 2 * (RECORD + rooms));
    let place = |room: &Vec<_>| SPRITE_AREA + usize::from(first_tile(room)) * TILE_WORDS;
    words.extend(image.frames.iter().map(place));
    words.extend(sources);
    words
}

fn first_tile(room: &[rivet_mir::assets::Piece]) -> u16 {
    room.first().map_or(0, |piece| piece.tile)
}

/// `stream_data` and the frames, for a program that has some.
pub(crate) struct Streams {
    /// The offset of each sprite image's record; 0 for one without.
    pub records: Vec<u16>,
    /// The blocks of the ROM.
    pub blocks: Vec<String>,
}

/// Lays out `stream_data`, for rooms whose state is kept from `address` on.
pub(crate) fn streams(assets: &Assets, address: usize) -> Result<Streams, String> {
    if !assets.has_valid_streams(Target::Snes, SPRITE_TILES) {
        return Err("the frames of a sprite are malformed".into());
    }
    let mut records = vec![0; assets.sprites.len()];
    if assets.streams.is_empty() {
        return Ok(Streams {
            records,
            blocks: Vec::new(),
        });
    }
    let (mut blocks, places) = frames(assets);
    // The list of records, then all sources, then the records.
    let mut order: Vec<u16> = places.keys().copied().collect();
    order.sort_unstable();
    let first_source = 2 * (1 + assets.streams.len());
    let source = |first: &u16| first_source + 4 * order.partition_point(|other| other < first);
    let mut at = first_source + 4 * order.len();
    let mut list = vec![2 * assets.streams.len()];
    let mut words = Vec::new();
    let mut state = address;
    for stream in &assets.streams {
        let Some(image) = image(assets, stream) else {
            continue;
        };
        let sources: Vec<usize> = stream.frames.iter().map(source).collect();
        let more = record(stream, image, at, state, &sources);
        records[usize::from(stream.image)] = at as u16;
        list.push(at);
        at += 2 * more.len();
        state += ROOM * image.frames.len();
        words.extend(more);
    }
    if at > 0x1_0000 {
        return Err("too many frames of sprites".into());
    }
    let mut data = String::from("stream_data:\n");
    word_lines(&mut data, &list);
    for first in &order {
        let label = &places[first];
        let block = label.split(' ').next().unwrap_or_default();
        let _ = writeln!(data, "    .word ({label}) & $FFFF, ^{block}");
    }
    word_lines(&mut data, &words);
    blocks.push(data);
    Ok(Streams { records, blocks })
}

fn word_lines(out: &mut String, words: &[usize]) {
    for line in words.chunks(16) {
        let line: Vec<String> = line.iter().map(usize::to_string).collect();
        let _ = writeln!(out, "    .word {}", line.join(", "));
    }
}

/// Where the runtime keeps what it knows of the rooms, from `address` on.
pub(crate) fn constants(assets: &Assets, address: usize) -> String {
    let queue = address + ROOM * rooms(assets);
    format!(
        "STREAM_ROOMS = {address}\nSTREAM_QUEUE = {queue}\nSTREAM_QUEUE_END = {}\n",
        queue + QUEUED * rooms(assets)
    )
}
