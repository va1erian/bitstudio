//! Tiles that are packed in the cartridge, and unpacked into work RAM while a stage loads.
//!
//! Each [`Piece`] is packed by itself, so that a stage can begin with any of them and the
//! consoles need no more work RAM than one takes. It begins with how many tiles it has.
//! Then, until they are complete, there are bytes to copy from here, and bytes to repeat
//! from further up in the same piece:
//!
//! - a byte with the number of the former in its upper four bits, and in its lower ones
//!   that of the latter less [`SHORTEST`]
//! - if the upper bits are all set, bytes to add to the number, up to one below 255
//! - the bytes to copy. A piece ends after them.
//! - how far up the bytes to repeat are, less 1: one byte below `$80`, or two, the high
//!   one first and with its top bit set
//! - if the lower bits are all set, bytes to add to the number of those, as above

use std::collections::BTreeSet;

use crate::assets::Load;

/// Bytes of a tile.
const TILE: usize = 32;
/// The most tiles of a piece.
pub const PIECE_TILES: usize = 64;
/// The work RAM that a piece is unpacked into.
pub const PIECE_BYTES: usize = PIECE_TILES * TILE;
/// Fewer bytes than this are not repeated: to say so would take as many.
pub const SHORTEST: usize = 3;
/// Four bits that say that more bytes of a number follow.
const MORE: usize = 15;
/// The furthest that one byte reaches.
const NEAR: usize = 0x80;

/// Tiles that are packed together.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Piece {
    /// The first of them among all tiles.
    pub first: usize,
    /// How many, at most [`PIECE_TILES`].
    pub tiles: usize,
    /// What is in the cartridge.
    pub packed: Vec<u8>,
}

/// Packs `tiles` in pieces, cut so that each of `loads` has whole ones. Tiles that nothing
/// loads are in none.
pub fn pieces<'l>(tiles: &[u8], loads: impl Iterator<Item = &'l Load> + Clone) -> Vec<Piece> {
    let ends = |load: &Load| {
        let from = usize::from(load.from);
        [from, from + usize::from(load.count)]
    };
    let cuts: BTreeSet<usize> = loads.clone().flat_map(ends).collect();
    let cuts: Vec<usize> = cuts.into_iter().collect();
    let mut loaded = vec![false; cuts.len()];
    for load in loads {
        let [from, to] = ends(load);
        let first = cuts.partition_point(|&cut| cut < from);
        let behind = cuts.partition_point(|&cut| cut < to);
        loaded[first..behind].fill(true);
    }
    let runs = cuts.windows(2).zip(loaded).filter(|(_, loaded)| *loaded);
    let parts = runs.flat_map(|(run, _)| {
        let firsts = (run[0]..run[1]).step_by(PIECE_TILES);
        firsts.map(|first| (first, (run[1] - first).min(PIECE_TILES)))
    });
    parts
        .map(|(first, count)| Piece {
            first,
            tiles: count,
            packed: pack(&tiles[first * TILE..][..count * TILE]),
        })
        .collect()
}

/// Bytes that are the same as others `far` further up.
#[derive(Clone, Copy, Default)]
struct Repeat {
    length: usize,
    far: usize,
}

/// How the cheapest way on from a byte begins.
#[derive(Clone, Copy, Default)]
struct Step {
    /// What it takes from here to the end.
    cost: usize,
    /// How many bytes it copies before the next repeat.
    copied: usize,
    /// What it repeats from here, if it copies none.
    repeat: Repeat,
}

/// How many bytes follow the four bits of a number.
fn more(number: usize) -> usize {
    if number < MORE {
        0
    } else {
        1 + (number - MORE) / 255
    }
}

/// The bytes for how far up a repeat is.
fn distance(far: usize) -> Vec<u8> {
    let value = far - 1;
    if far <= NEAR {
        vec![value as u8]
    } else {
        vec![0x80 | (value >> 8) as u8, value as u8]
    }
}

/// The cheapest way from each byte on, found from the end.
fn plan(data: &[u8]) -> Vec<Step> {
    let mut steps = vec![Step::default(); data.len() + 1];
    // For each distance, how many bytes from the present one on are the same.
    let mut same = vec![0; data.len() + 1];
    for at in (0..data.len()).rev() {
        let after = steps[at + 1];
        let copied = after.copied + 1;
        let mut best = Step {
            cost: after.cost + 1 + more(copied) - more(after.copied),
            copied,
            repeat: Repeat::default(),
        };
        // The longest repeat that one byte reaches, and that of all.
        let mut longest = [Repeat::default(); 2];
        for far in 1..=at {
            same[far] = if data[at] == data[at - far] {
                same[far] + 1
            } else {
                0
            };
            let kind = usize::from(far > NEAR);
            if same[far] > longest[kind].length {
                let length = same[far];
                longest[kind] = Repeat { length, far };
            }
        }
        for repeat in longest {
            for length in SHORTEST..=repeat.length {
                let far = repeat.far;
                // The next number of bytes to copy takes one, too.
                let own = 1 + distance_bytes(far) + more(length - SHORTEST);
                let cost = own + steps[at + length].cost;
                if cost < best.cost {
                    best = Step {
                        cost,
                        copied: 0,
                        repeat: Repeat { length, far },
                    };
                }
            }
        }
        steps[at] = best;
    }
    steps
}

fn distance_bytes(far: usize) -> usize {
    if far <= NEAR { 1 } else { 2 }
}

fn write_more(out: &mut Vec<u8>, number: usize) {
    if let Some(rest) = number.checked_sub(MORE) {
        out.extend(std::iter::repeat_n(255, rest / 255));
        out.push((rest % 255) as u8);
    }
}

/// Packs the tiles of one piece.
fn pack(data: &[u8]) -> Vec<u8> {
    let steps = plan(data);
    let mut out = vec![(data.len() / TILE) as u8];
    let mut at = 0;
    loop {
        let copied = steps[at].copied;
        let repeat = steps[at + copied].repeat;
        let repeated = repeat.length.saturating_sub(SHORTEST);
        out.push((copied.min(MORE) << 4 | repeated.min(MORE)) as u8);
        write_more(&mut out, copied);
        out.extend(&data[at..at + copied]);
        at += copied;
        if at == data.len() {
            return out;
        }
        out.extend(distance(repeat.far));
        write_more(&mut out, repeated);
        at += repeat.length;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// As the consoles do it.
    fn unpack(packed: &[u8]) -> Vec<u8> {
        let mut bytes = packed.iter().map(|&b| usize::from(b));
        let mut next = || bytes.next().expect("more bytes");
        let size = next() * TILE;
        let mut out = Vec::new();
        loop {
            let numbers = next();
            let whole = |mut number: usize, next: &mut dyn FnMut() -> usize| {
                if number == MORE {
                    loop {
                        let byte = next();
                        number += byte;
                        if byte < 255 {
                            break;
                        }
                    }
                }
                number
            };
            for _ in 0..whole(numbers >> 4, &mut next) {
                out.push(next() as u8);
            }
            if out.len() == size {
                assert_eq!(bytes.next(), None, "nothing is behind the end");
                return out;
            }
            let mut far = next();
            if far >= NEAR {
                far = (far & 0x7F) << 8 | next();
            }
            for _ in 0..whole(numbers & 15, &mut next) + SHORTEST {
                out.push(out[out.len() - far - 1]);
            }
        }
    }

    /// Bytes that look random, each below `kinds`.
    fn noise(count: usize, kinds: u32) -> Vec<u8> {
        let mut seed = 1u32;
        let next = || {
            seed = seed.wrapping_mul(1_103_515_245).wrapping_add(12_345);
            ((seed >> 16) % kinds) as u8
        };
        std::iter::repeat_with(next).take(count).collect()
    }

    #[test]
    fn what_is_packed_comes_out_again() {
        for tiles in [1, 2, 63, PIECE_TILES] {
            for kinds in [1, 2, 3, 16, 256] {
                let data = noise(tiles * TILE, kinds);
                assert_eq!(unpack(&pack(&data)), data, "{tiles} tiles of {kinds}");
            }
        }
    }

    /// Runs around the numbers where one more byte is needed, and repeats from just as far
    /// as one byte reaches.
    #[test]
    fn numbers_of_any_size_come_out_again() {
        for run in [
            14, 15, 16, 17, 18, 19, 269, 270, 271, 272, 273, 274, 525, 528, 529,
        ] {
            for apart in [0, 1, NEAR - run.min(NEAR), 1 + NEAR - run.min(NEAR)] {
                let start = noise(run, 256);
                let zeros = vec![0; run];
                let mut data = [&start[..], &noise(apart, 256), &start, &zeros].concat();
                data.resize(data.len().next_multiple_of(TILE), 7);
                assert_eq!(unpack(&pack(&data)), data, "{run} and {apart}");
            }
        }
    }

    #[test]
    fn like_tiles_take_little_room() {
        assert!(pack(&[0; PIECE_BYTES]).len() < 16);
        let row = noise(TILE, 256).repeat(PIECE_TILES);
        assert!(pack(&row).len() < TILE + 16);
        // And those with nothing in common hardly more than they have.
        assert!(pack(&noise(PIECE_BYTES, 256)).len() < PIECE_BYTES + 16);
    }

    #[test]
    fn every_load_has_whole_pieces() {
        let load = |from, count| Load { from, to: 0, count };
        let loads = [load(1, 200), load(100, 20), load(300, 5)];
        let tiles = noise(400 * TILE, 4);
        let pieces = pieces(&tiles, loads.iter());
        let places: Vec<_> = pieces.iter().map(|p| (p.first, p.tiles)).collect();
        let want = [(1, 64), (65, 35), (100, 20), (120, 64), (184, 17), (300, 5)];
        assert_eq!(places, want);
        for piece in pieces {
            let there = &tiles[piece.first * TILE..][..piece.tiles * TILE];
            assert_eq!(unpack(&piece.packed), there);
        }
    }
}
