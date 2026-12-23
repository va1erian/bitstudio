//! The two 32-byte forms of an 8x8, 4 bits per pixel tile.

use rivet_mir::Target;

/// Bytes of one encoded tile.
pub(crate) const TILE_BYTES: usize = 32;

/// Appends the tile whose 64 colour numbers (0..=15, row by row) are `pixels`.
pub(crate) fn push_tile(out: &mut Vec<u8>, pixels: &[u8; 64], target: Target) {
    match target {
        Target::Pc | Target::MegaDrive => push_packed(out, pixels),
        Target::Snes => push_planar(out, pixels),
    }
}

/// Two pixels a byte, the left one in the high nibble (Mega Drive VDP patterns,
/// as jgenesis `genesis-components/src/vdp/render.rs` reads them).
fn push_packed(out: &mut Vec<u8>, pixels: &[u8; 64]) {
    let (pairs, _) = pixels.as_chunks::<2>();
    out.extend(pairs.iter().map(|&[left, right]| left << 4 | right));
}

/// Bitplanes 0 and 1 interleaved row by row, then 2 and 3; bit 7 is the left
/// pixel (as jgenesis `snes-core/src/ppu.rs` reads them).
fn push_planar(out: &mut Vec<u8>, pixels: &[u8; 64]) {
    let (rows, _) = pixels.as_chunks::<8>();
    for first_plane in [0, 2] {
        for row in rows {
            for plane in [first_plane, first_plane + 1] {
                let byte = row.iter().fold(0, |byte, &p| byte << 1 | (p >> plane & 1));
                out.push(byte);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn encoded(target: Target) -> Vec<u8> {
        // Colours 1, 2, 4 and 8 at the start of the top row, 15 at the end of
        // the bottom row.
        let mut pixels = [0; 64];
        pixels[..4].copy_from_slice(&[1, 2, 4, 8]);
        pixels[63] = 15;
        let mut out = Vec::new();
        push_tile(&mut out, &pixels, target);
        assert_eq!(out.len(), TILE_BYTES);
        out
    }

    #[test]
    fn packed_tiles_put_the_left_pixel_high() {
        for target in [Target::Pc, Target::MegaDrive] {
            let out = encoded(target);
            assert_eq!(out[..4], [0x12, 0x48, 0, 0]);
            assert_eq!(out[31], 0x0F);
        }
    }

    #[test]
    fn planar_tiles_interleave_two_planes_at_a_time() {
        let out = encoded(Target::Snes);
        assert_eq!(out[..2], [0x80, 0x40]);
        assert_eq!(out[16..18], [0x20, 0x10]);
        assert_eq!(out[14..16], [0x01, 0x01]);
        assert_eq!(out[30..], [0x01, 0x01]);
    }
}
