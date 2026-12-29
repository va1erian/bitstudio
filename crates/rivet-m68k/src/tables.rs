//! Constant tables of the runtime that are clearer computed than typed.

use std::fmt::Write as _;

use rivet_fm::{CLOCK, f_number};
use rivet_mir::instruments::{Operator, Timbre, carriers};

/// The bytes of an instrument in the ROM.
pub(crate) const RECORD: usize = 32;

/// The operators in the order of their registers: `$30` is the first's, `$34`
/// the third's (YM2612 manual, "Register Overview"; jgenesis
/// genesis-components/src/ym2612.rs, `write_operator_level_register`).
const REGISTER_ORDER: [usize; 4] = [0, 2, 1, 3];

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
fn record(instrument: &Timbre) -> [u8; RECORD] {
    let mut out = [0; RECORD];
    let patch = match instrument {
        Timbre::Patch(patch) => patch,
        Timbre::Noise => {
            out[0] = 1;
            return out;
        }
        // It is known once the sample is in the ROM.
        Timbre::Sample(_) => return out,
    };
    let carriers = carriers(patch.algorithm);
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

/// The period of the PSG's third tone that clocks its noise 32 times as fast as
/// `note`, as on the other machines. The PSG runs at the master clock / 15; a
/// tone flips every 16 * period clocks, and the noise moves on at every second
/// flip (jgenesis genesis-core/src/timing.rs, ti-sn76489/src/lib.rs).
fn noise_period(note: u32) -> u32 {
    let hertz = 440.0 * ((f64::from(note) - 69.0) / 12.0).exp2();
    let period = CLOCK * 7.0 / 15.0 / 32.0 / (32.0 * hertz);
    (period.round() as u32).clamp(1, 1023)
}

/// The steps of samples through an octave, of which 32768 is one byte, or a part of
/// one in the octaves below.
pub(crate) fn steps() -> String {
    let step = |at: u32| (32_768.0 * (f64::from(at) / 192.0).exp2()).round() as u32;
    let words: Vec<String> = (0..192).map(|at| step(at).to_string()).collect();
    format!("step_table:\n    dc.w {}\n", words.join(","))
}

/// Assembly text of every table.
pub(crate) fn source(instruments: &[Timbre]) -> String {
    let mut out = String::from("pitch_table:\n");
    for step in 0..192 {
        let _ = writeln!(out, "    dc.w {}", f_number(60.0 + f64::from(step) / 16.0));
    }
    out.push_str("noise_period:\n");
    for note in 0..128 {
        let _ = writeln!(out, "    dc.w {}", noise_period(note));
    }
    // One that nobody plays, so that there is always a table.
    let records = instruments.iter().chain([&Timbre::Noise]);
    let records = records.flat_map(record).map(u32::from);
    bytes(&mut out, "instrument_data", records);
    // A volume step is about 2 dB, or 8/3 total-level steps.
    // At 0, which only a note that the game has turned down to nothing has, the most
    // there is: the level register takes it as silence.
    let volumes = (0..16).map(|v| match v {
        0 => 127,
        _ => ((15 - v) * 8 + 1) / 3,
    });
    bytes(&mut out, "volume_level", volumes);
    // Colour components scaled to 16 brightness levels, rounded, then with 1 to 15 parts of
    // light on top.
    let dim = (0..16u32).flat_map(|level| (0..8u32).map(move |c| (c * level + 7) / 15));
    let bright =
        (1..16u32).flat_map(|light| (0..8u32).map(move |c| (c + (light * 7 + 7) / 15).min(7)));
    let fades = dim.chain(bright);
    bytes(&mut out, "fade_table", fades);
    out
}
