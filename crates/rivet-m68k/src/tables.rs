//! Constant tables of the runtime that are clearer computed than typed.

use std::fmt::Write as _;

use rivet_mir::instruments::{FmInstrument, Operator};

/// The 68000 and YM2612 clock of an NTSC console: the 53.693175 MHz master
/// clock divided by 7 (jgenesis genesis-core/src/timing.rs).
const CLOCK: f64 = 53_693_175.0 / 7.0;

/// The bytes of an instrument in the ROM.
const RECORD: usize = 32;

/// The operators in the order of their registers: `$30` is the first's, `$34`
/// the third's (YM2612 manual, "Register Overview"; jgenesis
/// genesis-components/src/ym2612.rs, `write_operator_level_register`).
const REGISTER_ORDER: [usize; 4] = [0, 2, 1, 3];

/// Which operators are heard rather than bend another's phase, by algorithm, a
/// bit each from the first (YM2612 manual, "Algorithm"; jgenesis, same file,
/// `generate_sample`).
const CARRIERS: [u8; 8] = [
    0b1000, 0b1000, 0b1000, 0b1000, 0b1010, 0b1110, 0b1110, 0b1111,
];

/// The values of registers `$30` to `$80` for an operator.
fn registers(operator: &Operator) -> [u8; 6] {
    let o = operator;
    // Detune is a sign and a size.
    let detune = if o.detune < 0 { 4 } else { 0 } | o.detune.unsigned_abs();
    [
        detune << 4 | o.multiple,
        o.level,
        o.scaling << 6 | o.attack,
        o.decay,
        o.fade,
        o.sustain << 4 | o.release,
    ]
}

/// An instrument as `runtime/defs.s` describes it.
fn record(instrument: &FmInstrument) -> [u8; RECORD] {
    let mut out = [0; RECORD];
    let FmInstrument::Patch(patch) = instrument else {
        out[0] = 1;
        return out;
    };
    let carriers = CARRIERS[usize::from(patch.algorithm & 7)];
    out[2] = patch.feedback << 3 | patch.algorithm;
    for (slot, operator) in REGISTER_ORDER.into_iter().enumerate() {
        out[1] |= (carriers >> operator & 1) << slot;
        for (group, value) in registers(&patch.operators[operator])
            .into_iter()
            .enumerate()
        {
            out[4 + group * 4 + slot] = value;
        }
    }
    out
}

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

/// The period of the PSG's third tone that clocks its noise 32 times as fast as
/// `note`, as on the other machines. The PSG runs at the master clock / 15; a
/// tone flips every 16 * period clocks, and the noise moves on at every second
/// flip (jgenesis genesis-core/src/timing.rs, ti-sn76489/src/lib.rs).
fn noise_period(note: u32) -> u32 {
    let hertz = 440.0 * ((f64::from(note) - 69.0) / 12.0).exp2();
    let period = CLOCK * 7.0 / 15.0 / 32.0 / (32.0 * hertz);
    (period.round() as u32).clamp(1, 1023)
}

/// Assembly text of every table.
pub(crate) fn source(instruments: &[FmInstrument]) -> String {
    let mut out = String::from("pitch_table:\n");
    for step in 0..192 {
        let _ = writeln!(out, "    dc.w {}", f_number(60.0 + f64::from(step) / 16.0));
    }
    out.push_str("noise_period:\n");
    for note in 0..128 {
        let _ = writeln!(out, "    dc.w {}", noise_period(note));
    }
    // One that nobody plays, so that there is always a table.
    let records = instruments.iter().chain([&FmInstrument::Noise]);
    let records = records.flat_map(record).map(u32::from);
    bytes(&mut out, "instrument_data", records);
    // A volume step is about 2 dB, or 8/3 total-level steps.
    let volumes = (0..16).map(|v| ((15 - v) * 8 + 1) / 3);
    bytes(&mut out, "volume_level", volumes);
    // Colour components scaled to 16 brightness levels, rounded.
    let fades = (0..16u32).flat_map(|level| (0..8u32).map(move |c| (c * level + 7) / 15));
    bytes(&mut out, "fade_table", fades);
    out
}
