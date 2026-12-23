//! Constant tables of the runtime that are clearer computed than typed.

use std::fmt::Write as _;

/// The 68000 and YM2612 clock of an NTSC console: the 53.693175 MHz master
/// clock divided by 7 (jgenesis genesis-core/src/timing.rs).
const CLOCK: f64 = 53_693_175.0 / 7.0;

/// How the chip plays a wave: two pairs of operators, each a modulator that
/// bends the phase of a carrier (algorithm 4). Values are in the order of the
/// registers: modulator 1, modulator 2, carrier 1, carrier 2.
struct Patch {
    /// How much modulator 1 bends its own phase, 0-7.
    feedback: u8,
    /// Frequency as a multiple of the note's.
    multiple: [u8; 4],
    /// Attenuation at full volume in total-level steps of 0.75 dB. For a
    /// modulator it sets how many harmonics its carrier gets.
    level: [u8; 4],
}

/// Square, pulse, triangle and saw. Found by a search for the harmonics, up to
/// the 24th, of the waves that `rivet-pc` plays, and for their loudness beside
/// each other, at several pitches, as feedback acts differently on each;
/// `tests/sound.rs` measures them. The console's own filter takes 3 dB away at
/// 3.4 kHz and more above (jgenesis genesis-config, `MODEL_1_VA2_LPF_CUTOFF`),
/// so they are brighter by as much as it takes from a note of 400 Hz.
///
/// Then the same waves for notes from F#6 on (`HIGH_NOTE` in `runtime/defs.s`).
/// The chip makes 53267 samples a second, and harmonics above half of that come
/// back as wrong notes. So these are only the first two harmonics that each
/// wave has, without modulation. They fit up to C#9.
const PATCHES: [Patch; 8] = [
    Patch {
        feedback: 5,
        multiple: [2, 6, 3, 1],
        level: [18, 41, 12, 6],
    },
    Patch {
        feedback: 5,
        multiple: [1, 1, 2, 1],
        level: [12, 40, 13, 17],
    },
    Patch {
        feedback: 4,
        multiple: [2, 2, 1, 1],
        level: [18, 49, 47, 15],
    },
    Patch {
        feedback: 5,
        multiple: [1, 1, 3, 1],
        level: [13, 53, 10, 6],
    },
    Patch::two_sines([1, 3], [8, 17]),
    Patch::two_sines([1, 2], [17, 17]),
    Patch::two_sines([1, 3], [14, 35]),
    Patch::two_sines([1, 2], [16, 20]),
];

impl Patch {
    const fn two_sines(multiple: [u8; 2], level: [u8; 2]) -> Patch {
        Patch {
            feedback: 0,
            multiple: [1, 1, multiple[0], multiple[1]],
            level: [127, 127, level[0], level[1]],
        }
    }
}

const ALGORITHM: u8 = 4;

fn bytes(out: &mut String, label: &str, values: impl Iterator<Item = u32>) {
    let values: Vec<String> = values.map(|v| v.to_string()).collect();
    let _ = writeln!(out, "{label}:\n    dc.b {}\n    even", values.join(","));
}

/// The F-number of `note` (a MIDI number with sixteenths) in block 4:
/// `144 * f * 2^20 / clock / 2^3` (YM2612 manual, "Frequency Setting").
fn f_number(note: f64) -> u32 {
    let hertz = 440.0 * ((note - 69.0) / 12.0).exp2();
    (144.0 * hertz * f64::from(1u32 << 17) / CLOCK).round() as u32
}

/// Assembly text of every table.
pub(crate) fn source() -> String {
    let mut out = String::from("pitch_table:\n");
    for step in 0..192 {
        let _ = writeln!(out, "    dc.w {}", f_number(60.0 + f64::from(step) / 16.0));
    }
    let multiples = PATCHES.iter().flat_map(|p| p.multiple).map(u32::from);
    bytes(&mut out, "patch_multiple", multiples);
    let levels = PATCHES.iter().flat_map(|p| p.level).map(u32::from);
    bytes(&mut out, "patch_level", levels);
    let connections = PATCHES
        .iter()
        .map(|p| u32::from(p.feedback << 3 | ALGORITHM));
    bytes(&mut out, "patch_connection", connections);
    // A volume step is about 2 dB, or 8/3 total-level steps.
    let volumes = (0..16).map(|v| ((15 - v) * 8 + 1) / 3);
    bytes(&mut out, "volume_level", volumes);
    // Colour components scaled to 16 brightness levels, rounded.
    let fades = (0..16u32).flat_map(|level| (0..8u32).map(move |c| (c * level + 7) / 15));
    bytes(&mut out, "fade_table", fades);
    out
}
