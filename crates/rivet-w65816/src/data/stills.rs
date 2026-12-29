//! Pictures that fill the screen, as `runtime/picture.s` describes their records.

use std::fmt::Write as _;

use rivet_mir::assets::{Assets, SNES_STILL_MAP, Still};

/// The bytes of a record for what HDMA does.
const LIST_BYTES: usize = 16;
/// The most lines that an entry of a direct table stands for (fullsnes, "SNES DMA and
/// HDMA").
const MOST_LINES: usize = 127;

/// What `$2105` to `$2108` get for the picture: mode 3, and the map of 32x32 cells.
const PICTURE: [u8; 4] = [0x03, 0, (SNES_STILL_MAP >> 8) as u8, 0];

/// The record of picture `number`.
pub(super) fn record(number: usize, still: &Still, assets: &Assets) -> String {
    let list = list(still, assets.lettering.layer.is_some());
    let mut out = format!("still_{number}:\n    .word {}\n", still.rows);
    let bytes: Vec<String> = list.iter().map(u8::to_string).collect();
    let _ = writeln!(out, "    .byte {}", bytes.join(", "));
    for row in still.colors.chunks(16) {
        let row: Vec<String> = row.iter().map(u16::to_string).collect();
        let _ = writeln!(out, "    .word {}", row.join(", "));
    }
    out
}

/// For how many lines the registers have which values: those for the picture, and then for
/// the front layer as `runtime/boot.s` has it. Line 0, the one before the first that is
/// shown, sets them for line 1.
fn list(still: &Still, letter_layer: bool) -> [u8; LIST_BYTES] {
    let mut list = [0; LIST_BYTES];
    if still.fills_screen() {
        return list;
    }
    let text = [if letter_layer { 0x09 } else { 0x01 }, 0, 0x41, 0x49];
    let lines = 8 * usize::from(still.rows);
    let first = lines.min(MOST_LINES);
    let entries = [(first, PICTURE), (lines - first, PICTURE), (1, text)];
    // An entry of 0 lines would be the end.
    let entries = entries.into_iter().filter(|(lines, _)| *lines > 0);
    for (place, (lines, values)) in list.chunks_mut(5).zip(entries) {
        place[0] = lines as u8;
        place[1..].copy_from_slice(&values);
    }
    list
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lines(rows: u8) -> Vec<(u8, u8)> {
        let still = Still {
            rows,
            ..Still::default()
        };
        let list = list(&still, false);
        let entries = list
            .as_chunks::<5>()
            .0
            .iter()
            .map(|entry| (entry[0], entry[1]));
        entries.take_while(|(lines, _)| *lines > 0).collect()
    }

    #[test]
    fn a_list_changes_the_mode_behind_the_last_line() {
        assert_eq!(lines(1), [(8, 3), (1, 1)]);
        assert_eq!(lines(15), [(120, 3), (1, 1)]);
        assert_eq!(lines(16), [(127, 3), (1, 3), (1, 1)]);
        assert_eq!(lines(23), [(127, 3), (57, 3), (1, 1)]);
        assert_eq!(lines(28), []);
    }
}
