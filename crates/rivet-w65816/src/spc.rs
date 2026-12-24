//! The sound processor's side: an assembler for the few SPC700 instructions
//! the driver uses, the driver, and its samples.

use std::collections::HashMap;

use crate::samples::{self, Recording, Zones};

/// Where the blob is loaded and started.
const BASE: u16 = 0x0200;
/// The sample directory, on a page boundary for the DSP's `DIR` register.
const DIRECTORY: u16 = 0x0300;
/// What the driver and the recordings may take: the IPL ROM lies over the last 64
/// bytes while they are sent (fullsnes, "SNES APU Main CPU Communication Port").
const END: u16 = 0xFFC0;
/// The bytes there are for the recordings and their directory.
pub(crate) const ROOM: usize = (END - DIRECTORY) as usize;

/// The driver: a counter in port 0, a DSP register in port 1 and its value in
/// port 2; the counter is echoed once both are read, so that the next write can
/// come while this one is done.
const DRIVER: &str = "
    mov x,#$EF
    mov sp,x
    mov $F1,#$30    ; clear the input ports, keep the IPL ROM out
    mov x,#$00
    mov $F4,x
    mov $F5,#$5A    ; ready
loop:
    cmp x,$F4
    beq loop
    movw ya,$F5
    mov x,$F4
    mov $F4,x
    movw $F2,ya     ; the register, then the value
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
        ("mov", "x", _) => Ok(vec![0xF8, number(second)?]),
        ("mov", _, "x") => Ok(vec![0xD8, number(first)?]),
        ("cmp", "x", _) => Ok(vec![0x3E, number(second)?]),
        ("movw", "ya", _) => Ok(vec![0xBA, number(second)?]),
        ("movw", _, "ya") => Ok(vec![0xDA, number(first)?]),
        // This one encodes the source first.
        ("mov", _, _) if immediate.is_some() => {
            Ok(vec![0x8F, number(&second[1..])?, number(first)?])
        }
        _ => Err(format!("unsupported instruction `{line}`")),
    }
}

/// The bytes uploaded at `$0200`: driver, sample directory and samples, the
/// recordings of all instruments in order. There is always a sample, for noise to
/// play over.
pub(crate) fn blob(zones: &Zones) -> Result<Vec<u8>, String> {
    let recordings = zones.iter().flatten().filter_map(|z| z.recording.as_ref());
    let mut samples: Vec<(Vec<u8>, usize)> = recordings.map(Recording::encoded).collect();
    if samples.is_empty() {
        samples.push((samples::silence(), 0));
    }
    let mut blob = assemble(DRIVER, BASE)?;
    blob.resize(usize::from(DIRECTORY - BASE), 0);
    let mut at = usize::from(DIRECTORY) + samples.len() * 4;
    for (bytes, repeat) in &samples {
        for address in [at, at + repeat] {
            blob.extend((address as u16).to_le_bytes());
        }
        at += bytes.len();
    }
    blob.extend(samples.into_iter().flat_map(|(bytes, _)| bytes));
    Ok(blob)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_driver_assembles_to_known_bytes() {
        let code = assemble(DRIVER, BASE).unwrap();
        assert_eq!(&code[..6], [0xCD, 0xEF, 0xBD, 0x8F, 0x30, 0xF1]);
        assert_eq!(&code[code.len() - 2..], [0x2F, (-14i8) as u8]);
    }
}
