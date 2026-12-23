//! Constant tables of the runtime that are clearer computed than typed.

use std::fmt::Write as _;

/// The 68000 and YM2612 clock of an NTSC console: the 53.693175 MHz master
/// clock divided by 7 (jgenesis genesis-core/src/timing.rs).
const CLOCK: f64 = 53_693_175.0 / 7.0;

/// Which harmonics each wave's four carriers play, and how loudly relative to
/// the first, in total-level steps of 0.75 dB: square, pulse, triangle, saw.
/// The amplitudes are those of the waves' Fourier series.
const PATCHES: [([u8; 4], [u8; 4]); 4] = [
    ([1, 3, 5, 7], [0, 13, 19, 23]),
    ([1, 2, 3, 5], [0, 4, 13, 19]),
    ([1, 3, 5, 7], [0, 25, 37, 45]),
    ([1, 2, 3, 4], [0, 8, 13, 16]),
];

/// Attenuation of every carrier at full volume, leaving headroom.
const HEADROOM: u32 = 14;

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
    let multiples = PATCHES.iter().flat_map(|p| p.0).map(u32::from);
    bytes(&mut out, "patch_multiple", multiples);
    let levels = PATCHES.iter().flat_map(|p| p.1).map(u32::from);
    bytes(&mut out, "patch_level", levels);
    // A volume step is about 2 dB, or 8/3 total-level steps.
    let volumes = (0..16).map(|v| HEADROOM + ((15 - v) * 8 + 1) / 3);
    bytes(&mut out, "volume_level", volumes);
    // Colour components scaled to 16 brightness levels, rounded.
    let fades = (0..16u32).flat_map(|level| (0..8u32).map(move |c| (c * level + 7) / 15));
    bytes(&mut out, "fade_table", fades);
    out
}
