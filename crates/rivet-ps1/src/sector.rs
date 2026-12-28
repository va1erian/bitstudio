//! The sectors of a disc, with what lets a drive find and mend errors (psx-spx
//! `cdromformat.md`, "CDROM Sector Encoding").

/// The bytes of a sector as they are on the disc, and those of them that are data.
pub const RAW: usize = 2352;
pub const DATA: usize = 2048;

/// The sectors of a second, and those that are before the first one of the data.
const IN_SECOND: u32 = 75;
const LEAD: u32 = 2 * IN_SECOND;

/// Where the parts of a sector of "Mode 2, Form 1" begin.
const HEADER: usize = 12;
const SUBHEADER: usize = 16;
const BODY: usize = 24;
const CHECK: usize = BODY + DATA;
const PARITY: usize = CHECK + 4;
/// What the second parity is made of includes the first.
const SECOND_PARITY: usize = PARITY + 4 * 43;

/// Kinds of data (the same, "3rd Subheader byte - Submode").
pub const DATA_ONLY: u8 = 0x08;
/// The last sector of a file or a directory.
pub const LAST: u8 = 0x89;

/// Minutes, seconds and sectors of the sector `number` of the data, as the drive has them:
/// each as two decimal digits.
pub fn position(number: u32) -> [u8; 3] {
    let at = number + LEAD;
    let digits = |n: u32| (n / 10 * 16 + n % 10) as u8;
    let seconds = at / IN_SECOND;
    [seconds / 60, seconds % 60, at % IN_SECOND].map(digits)
}

/// The sector `number` with up to 2048 bytes of data.
pub fn sector(number: u32, kind: u8, data: &[u8]) -> [u8; RAW] {
    let mut all = [0; RAW];
    all[1..11].fill(0xFF);
    all[SUBHEADER..BODY].copy_from_slice(&[0, 0, kind, 0, 0, 0, kind, 0]);
    all[BODY..BODY + data.len()].copy_from_slice(data);
    let check = checksum(&all[SUBHEADER..CHECK]);
    all[CHECK..PARITY].copy_from_slice(&check.to_le_bytes());
    // The parities are those of a sector without a header, so that it can be moved.
    parity(&mut all, PARITY, [43, 24], [2, 86]);
    parity(&mut all, SECOND_PARITY, [26, 43], [86, 88]);
    let [minute, second, frame] = position(number);
    all[HEADER..SUBHEADER].copy_from_slice(&[minute, second, frame, 2]);
    all
}

/// A division by a polynomial, whose bits are from the lowest on.
fn checksum(bytes: &[u8]) -> u32 {
    bytes.iter().fold(0, |sum, byte| {
        (0..8).fold(sum ^ u32::from(*byte), |sum, _| {
            let carry = if sum & 1 == 1 { 0xD801_8001 } else { 0 };
            sum >> 1 ^ carry
        })
    })
}

/// Twice a number of the field that the parities are calculated in.
const fn double(n: u8) -> u8 {
    n << 1 ^ if n & 0x80 == 0 { 0 } else { 0x1D }
}

/// What is `double(n) ^ n` for each number at the place of the result.
const THIRDS: [u8; 256] = {
    let mut thirds = [0; 256];
    let mut n = 0;
    while n < 256 {
        thirds[(double(n as u8) ^ n as u8) as usize] = n as u8;
        n += 1;
    }
    thirds
};

/// Writes two bytes of parity for each of the `rows` through the header, the data and what
/// was written of them already. A row has `len` pairs of bytes, which are `along` apart and
/// begin `next` behind those of the row before. Even and odd bytes have parities of their
/// own.
///
/// They make the sum of a row 0, and also the sum in which each byte counts twice as much
/// as the one after it. (The same, "calc_parity", has tables for this.)
fn parity(all: &mut [u8; RAW], to: usize, [rows, len]: [usize; 2], [next, along]: [usize; 2]) {
    let end = to - HEADER;
    for row in 0..rows * 2 {
        let first = row / 2 * next + row % 2;
        let bytes = (0..len).map(|n| all[HEADER + (first + n * along) % end]);
        let (sum, weighted) = bytes.fold((0, 0), |(sum, weighted), byte| {
            (sum ^ byte, double(weighted ^ byte))
        });
        // The two solve `a ^ b == sum` and `double(a) ^ b == double(weighted)`.
        let a = THIRDS[usize::from(double(weighted) ^ sum)];
        all[to + row] = a;
        all[to + rows * 2 + row] = a ^ sum;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn some_data() -> Vec<u8> {
        (0..DATA as u32).map(|n| (n * n / 7 % 251) as u8).collect()
    }

    /// The sums of what a drive checks, all of which are 0 on a disc without errors.
    fn syndromes(all: &[u8; RAW], [rows, len]: [usize; 2], [next, along]: [usize; 2]) -> Vec<u8> {
        let mut all = *all;
        all[HEADER..SUBHEADER].fill(0);
        let end = if along == 86 {
            PARITY + 172
        } else {
            SECOND_PARITY
        } - HEADER;
        let mut found = Vec::new();
        for row in 0..rows * 2 {
            let first = row / 2 * next + row % 2;
            let mut row_bytes: Vec<u8> = (0..len)
                .map(|n| all[HEADER + (first + n * along) % end])
                .collect();
            if along == 88 {
                row_bytes.extend([0, rows * 2].map(|at| all[SECOND_PARITY + at + row]));
            }
            found.push(row_bytes.iter().fold(0, |sum, byte| sum ^ byte));
            found.push(row_bytes.iter().fold(0, |sum, byte| double(sum) ^ byte));
        }
        found
    }

    #[test]
    fn a_sector_has_no_errors() {
        let all = sector(12_345, DATA_ONLY, &some_data());
        // The columns end with the two bytes of their parity; rows have theirs elsewhere.
        assert!(
            syndromes(&all, [43, 26], [2, 86])
                .iter()
                .all(|sum| *sum == 0)
        );
        assert!(
            syndromes(&all, [26, 43], [86, 88])
                .iter()
                .all(|sum| *sum == 0)
        );
        // What has its own checksum behind it has the checksum 0.
        assert_eq!(checksum(&all[SUBHEADER..PARITY]), 0);
        assert_eq!(all[..12], [&[0][..], &[0xFF; 10], &[0]].concat());
    }

    #[test]
    fn positions_are_decimal_and_begin_after_two_seconds() {
        assert_eq!(position(0), [0, 2, 0]);
        assert_eq!(position(74), [0, 2, 0x74]);
        assert_eq!(position(75 * 58), [1, 0, 0]);
        assert_eq!(position(75 * (60 * 59 + 57) + 9), [0x59, 0x59, 9]);
        let all = sector(75, LAST, &[]);
        assert_eq!(all[12..24], [0, 3, 0, 2, 0, 0, 0x89, 0, 0, 0, 0x89, 0]);
    }
}
