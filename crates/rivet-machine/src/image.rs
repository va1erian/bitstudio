//! Pictures as PNG files.

use crate::{Machine, MachineError};

/// Encodes `width * height` RGBA pixels as a PNG file.
///
/// # Errors
///
/// When the size is zero or does not match the pixels.
pub fn encode_png(width: u32, height: u32, rgba: &[u8]) -> Result<Vec<u8>, MachineError> {
    let failed = |error: png::EncodingError| MachineError(format!("cannot encode PNG: {error}"));
    if u64::from(width) * u64::from(height) * 4 != rgba.len() as u64 {
        return Err(MachineError("the pixels do not match the size".into()));
    }
    let mut file = Vec::new();
    let mut encoder = png::Encoder::new(&mut file, width, height);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    let mut writer = encoder.write_header().map_err(failed)?;
    writer.write_image_data(rgba).map_err(failed)?;
    writer.finish().map_err(failed)?;
    Ok(file)
}

/// The machine's last picture as a PNG file.
///
/// # Errors
///
/// When the machine's picture does not match its size.
pub fn picture_png(machine: &dyn Machine) -> Result<Vec<u8>, MachineError> {
    let (width, height) = machine.size();
    encode_png(width, height, machine.picture())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pixels_survive_encoding() {
        let pixels = [1, 2, 3, 255, 4, 5, 6, 255];
        let file = encode_png(2, 1, &pixels).unwrap();
        let decoder = png::Decoder::new(std::io::Cursor::new(file));
        let mut reader = decoder.read_info().unwrap();
        let mut decoded = [0; 8];
        let info = reader.next_frame(&mut decoded).unwrap();
        assert_eq!((info.width, info.height), (2, 1));
        assert_eq!(decoded, pixels);
    }

    #[test]
    fn a_wrong_size_is_an_error() {
        assert!(encode_png(2, 2, &[0; 4]).is_err());
        assert!(encode_png(0, 0, &[]).is_err());
    }
}
