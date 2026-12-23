//! RGBA pictures and their PNG form.

use std::io::Cursor;

use png::{BitDepth, ColorType, Decoder, Limits, Transformations};

use crate::AssetError;

/// The largest width and height of a picture that is read.
const MAX_SIDE: u32 = 1024;

/// What the PNG reader may allocate for chunks other than the picture itself.
const DECODER_BYTES: usize = 16 << 20;

/// A picture: RGBA pixels.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Picture {
    /// Width in pixels.
    pub width: u32,
    /// Height in pixels.
    pub height: u32,
    /// `width * height` pixels, row by row from the top left.
    pub pixels: Vec<[u8; 4]>,
}

impl Picture {
    /// Reads a PNG of any colour type and bit depth as 8-bit RGBA. Of an
    /// animated PNG only the default image is read.
    pub fn decode_png(bytes: &[u8]) -> Result<Picture, AssetError> {
        let limits = Limits {
            bytes: DECODER_BYTES,
        };
        let mut decoder = Decoder::new_with_limits(Cursor::new(bytes), limits);
        decoder.set_ignore_text_chunk(true);
        decoder.set_ignore_iccp_chunk(true);
        // Expands palettes, low depths and transparency; narrows 16 bits to 8.
        decoder.set_transformations(Transformations::normalize_to_color8());

        // The size is checked before anything is allocated for the pixels.
        let header = decoder.read_header_info().map_err(bad_png)?;
        check_size(header.width, header.height)?;

        let mut reader = decoder.read_info().map_err(bad_png)?;
        let size = reader
            .output_buffer_size()
            .ok_or_else(|| AssetError::new("this PNG is too large to read"))?;
        let mut data = vec![0; size];
        let frame = reader.next_frame(&mut data).map_err(bad_png)?;
        data.truncate(frame.buffer_size());

        if frame.bit_depth != BitDepth::Eight {
            return Err(AssetError::new("this PNG has an unsupported bit depth"));
        }
        let pixels = to_rgba(frame.color_type, &data)?;
        let picture = Picture {
            width: frame.width,
            height: frame.height,
            pixels,
        };
        picture.check()?;
        Ok(picture)
    }

    /// Writes the picture as an 8-bit RGBA PNG.
    pub fn encode_png(&self) -> Result<Vec<u8>, AssetError> {
        self.check_pixel_count()?;
        let mut bytes = Vec::new();
        let mut encoder = png::Encoder::new(&mut bytes, self.width, self.height);
        encoder.set_color(ColorType::Rgba);
        encoder.set_depth(BitDepth::Eight);
        let mut writer = encoder.write_header().map_err(unwritable)?;
        writer
            .write_image_data(self.pixels.as_flattened())
            .map_err(unwritable)?;
        writer.finish().map_err(unwritable)?;
        Ok(bytes)
    }

    /// Checks that the size is one Rivet accepts and matches the pixels.
    pub(crate) fn check(&self) -> Result<(), AssetError> {
        check_size(self.width, self.height)?;
        self.check_pixel_count()
    }

    fn check_pixel_count(&self) -> Result<(), AssetError> {
        let expected = u64::from(self.width) * u64::from(self.height);
        if expected == 0 || expected != self.pixels.len() as u64 {
            return Err(AssetError::new(format!(
                "a {}x{} picture cannot have {} pixels",
                self.width,
                self.height,
                self.pixels.len()
            )));
        }
        Ok(())
    }
}

fn check_size(width: u32, height: u32) -> Result<(), AssetError> {
    if width == 0 || height == 0 || width > MAX_SIDE || height > MAX_SIDE {
        return Err(AssetError::new(format!(
            "the picture is {width}x{height} pixels; sides must be 1 to {MAX_SIDE}"
        )));
    }
    Ok(())
}

fn to_rgba(color: ColorType, data: &[u8]) -> Result<Vec<[u8; 4]>, AssetError> {
    Ok(match color {
        ColorType::Grayscale => data.iter().map(|&v| [v, v, v, 255]).collect(),
        ColorType::GrayscaleAlpha => {
            let (pairs, _) = data.as_chunks::<2>();
            pairs.iter().map(|&[v, a]| [v, v, v, a]).collect()
        }
        ColorType::Rgb => {
            let (triples, _) = data.as_chunks::<3>();
            triples.iter().map(|&[r, g, b]| [r, g, b, 255]).collect()
        }
        ColorType::Rgba => data.as_chunks::<4>().0.to_vec(),
        ColorType::Indexed => return Err(AssetError::new("this PNG's palette could not be read")),
    })
}

fn bad_png(error: png::DecodingError) -> AssetError {
    AssetError::new(format!("this is not a readable PNG file ({error})"))
}

fn unwritable(error: png::EncodingError) -> AssetError {
    AssetError::new(format!("the PNG could not be written ({error})"))
}
