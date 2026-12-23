//! The sound processor's side: an assembler for the few SPC700 instructions
//! the driver uses, the driver, and its BRR samples.

use std::collections::HashMap;

/// Where the blob is loaded and started.
const BASE: u16 = 0x0200;
/// The sample directory, on a page boundary for the DSP's `DIR` register.
const DIRECTORY: u16 = 0x0300;
const SAMPLES: u16 = 0x0320;

/// The driver: a counter in port 0, a DSP register in port 1 and its value in
/// port 2; the counter is echoed once the write is done.
const DRIVER: &str = "
    mov x,#$EF
    mov sp,x
    mov $F1,#$30    ; clear the input ports, keep the IPL ROM out
    mov $00,#$00
    mov $F4,#$00
    mov $F5,#$5A    ; ready
loop:
    mov a,$F4
    cmp a,$00
    beq loop
    mov $00,a
    mov $F2,$F5
    mov $F3,$F6
    mov $F4,a
    bra loop
";

/// Assembles the SPC700 subset. Errors name the line.
fn assemble(source: &str, origin: u16) -> Result<Vec<u8>, String> {
    let lines: Vec<&str> = source
        .lines()
        .map(|l| l.split(';').next().unwrap_or("").trim())
        .collect();
    let mut labels = HashMap::new();
    let mut at = origin;
    for (number, line) in lines.iter().enumerate() {
        if let Some(name) = line.strip_suffix(':') {
            labels.insert(name, at);
        } else if !line.is_empty() {
            at += encode(line, at, &HashMap::new(), true)
                .map_err(|e| format!("line {}: {e}", number + 1))?
                .len() as u16;
        }
    }
    let mut out = Vec::new();
    for (number, line) in lines.iter().enumerate() {
        if !line.is_empty() && !line.ends_with(':') {
            let at = origin + out.len() as u16;
            let bytes = encode(line, at, &labels, false)
                .map_err(|e| format!("line {}: {e}", number + 1))?;
            out.extend(bytes);
        }
    }
    Ok(out)
}

fn number(text: &str) -> Result<u8, String> {
    let digits = text.strip_prefix('$').ok_or("expected a $ number")?;
    u8::from_str_radix(digits, 16).map_err(|_| format!("bad number `{text}`"))
}

fn encode(
    line: &str,
    at: u16,
    labels: &HashMap<&str, u16>,
    sizing: bool,
) -> Result<Vec<u8>, String> {
    let (name, rest) = line.split_once(' ').unwrap_or((line, ""));
    let (first, second) = rest.split_once(',').unwrap_or((rest, ""));
    let (first, second) = (first.trim(), second.trim());
    let immediate = second.strip_prefix('#');
    let branch = |code: u8| {
        let target = match labels.get(first) {
            Some(&t) => t,
            None if sizing => at,
            None => return Err(format!("unknown label `{first}`")),
        };
        let offset = i32::from(target) - i32::from(at) - 2;
        let offset = i8::try_from(offset).map_err(|_| "branch too far".to_string())?;
        Ok(vec![code, offset as u8])
    };
    match (name, first, second) {
        ("beq", _, "") => branch(0xF0),
        ("bne", _, "") => branch(0xD0),
        ("bra", _, "") => branch(0x2F),
        ("mov", "sp", "x") => Ok(vec![0xBD]),
        ("mov", "x", _) if immediate.is_some() => Ok(vec![0xCD, number(&second[1..])?]),
        ("mov", "a", _) => Ok(vec![0xE4, number(second)?]),
        ("cmp", "a", _) => Ok(vec![0x64, number(second)?]),
        ("mov", _, "a") => Ok(vec![0xC4, number(first)?]),
        // `mov dp,#imm` and `mov dp,dp` encode the source first.
        ("mov", _, _) if immediate.is_some() => {
            Ok(vec![0x8F, number(&second[1..])?, number(first)?])
        }
        ("mov", _, _) => Ok(vec![0xFA, number(second)?, number(first)?]),
        _ => Err(format!("unsupported instruction `{line}`")),
    }
}

/// A single-cycle looping waveform of 32 samples as two BRR blocks: range 11,
/// no filter, both blocks looping, the second ending.
fn brr(samples: [i8; 32]) -> [u8; 18] {
    let mut out = [0; 18];
    for (block, half) in samples.chunks(16).enumerate() {
        let start = block * 9;
        out[start] = 0xB0 | 0x02 | u8::from(block == 1);
        for (i, pair) in half.chunks(2).enumerate() {
            out[start + 1 + i] = ((pair[0] as u8) << 4) | (pair[1] as u8 & 0x0F);
        }
    }
    out
}

/// Square, 25% pulse, triangle and saw, in `Voice` wave order.
fn waveforms() -> [[i8; 32]; 4] {
    let mut waves = [[0i8; 32]; 4];
    let [square, pulse, triangle, saw] = &mut waves;
    for (i, n) in (0..32i8).enumerate() {
        square[i] = if n < 16 { 6 } else { -6 };
        pulse[i] = if n < 8 { 7 } else { -3 };
        triangle[i] = match n {
            0..=7 => n,
            8..=23 => 15 - n,
            _ => n - 32,
        };
        saw[i] = n / 2 - 8;
    }
    waves
}

/// One block holding two periods of 8 samples, from every fourth of the 32.
fn short_brr(samples: [i8; 32]) -> [u8; 9] {
    let mut out = [0; 9];
    out[0] = 0xB0 | 0x03;
    for (i, byte) in out[1..].iter_mut().enumerate() {
        let at = |n: usize| samples[n % 8 * 4] as u8;
        *byte = (at(i * 2) << 4) | (at(i * 2 + 1) & 0x0F);
    }
    out
}

/// The bytes uploaded at `$0200`: driver, sample directory and samples. The
/// directory has the four waves and then their short versions.
pub(crate) fn blob() -> Result<Vec<u8>, String> {
    let mut blob = assemble(DRIVER, BASE)?;
    blob.resize(usize::from(DIRECTORY - BASE), 0);
    let long = (0..4u16).map(|wave| SAMPLES + wave * 18);
    let short = (0..4u16).map(|wave| SAMPLES + 4 * 18 + wave * 9);
    for start in long.chain(short) {
        let start = start.to_le_bytes();
        blob.extend([start, start].concat());
    }
    blob.resize(usize::from(SAMPLES - BASE), 0);
    let waves = waveforms();
    blob.extend(waves.into_iter().flat_map(brr));
    blob.extend(waves.into_iter().flat_map(short_brr));
    Ok(blob)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_driver_assembles_to_known_bytes() {
        let code = assemble(DRIVER, BASE).unwrap();
        assert_eq!(&code[..6], [0xCD, 0xEF, 0xBD, 0x8F, 0x30, 0xF1]);
        assert_eq!(&code[code.len() - 2..], [0x2F, (-18i8) as u8]);
    }
}
