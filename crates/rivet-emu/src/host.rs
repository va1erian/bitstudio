//! What the cores need from their frontend: somewhere to draw, to play and to
//! save.

use bincode::{Decode, Encode};
use jgenesis_common::frontend::{
    AudioOutput, Color, FrameSize, FrameTiming, RenderFrameOptions, Renderer, SaveWriter,
};
use rivet_machine::SAMPLE_RATE;
use std::convert::Infallible;

/// Sound kept while nobody takes it; older samples are dropped.
const AUDIO_BACKLOG: usize = SAMPLE_RATE as usize;

/// An RGBA picture of a fixed size that frames are copied into.
pub(crate) struct Screen {
    width: usize,
    height: usize,
    rgba: Vec<u8>,
}

impl Screen {
    pub(crate) fn new(width: u32, height: u32) -> Self {
        let (width, height) = (width as usize, height as usize);
        let mut screen = Screen {
            width,
            height,
            rgba: vec![0; width * height * 4],
        };
        screen.clear();
        screen
    }

    pub(crate) fn size(&self) -> (u32, u32) {
        (self.width as u32, self.height as u32)
    }

    pub(crate) fn rgba(&self) -> &[u8] {
        &self.rgba
    }

    /// Makes the whole picture black.
    pub(crate) fn clear(&mut self) {
        for pixel in self.rgba.chunks_exact_mut(4) {
            pixel.copy_from_slice(&[0, 0, 0, 255]);
        }
    }
}

impl Renderer for Screen {
    type Err = Infallible;

    /// Copies the frame to the top left corner, cropping what does not fit
    /// (a console can change resolution) and leaving the rest black.
    fn render_frame(
        &mut self,
        frame_buffer: &[Color],
        frame_size: FrameSize,
        _timing: FrameTiming,
        _options: RenderFrameOptions,
    ) -> Result<(), Infallible> {
        let (frame_width, frame_height) = (frame_size.width as usize, frame_size.height as usize);
        if (frame_width, frame_height) != (self.width, self.height) {
            self.clear();
        }
        if frame_width == 0 {
            return Ok(());
        }
        let rows = frame_buffer
            .chunks_exact(frame_width)
            .take(frame_height.min(self.height));
        for (source, target) in rows.zip(self.rgba.chunks_exact_mut(self.width * 4)) {
            for (color, pixel) in source.iter().zip(target.chunks_exact_mut(4)) {
                pixel.copy_from_slice(&[color.r, color.g, color.b, 255]);
            }
        }
        Ok(())
    }
}

/// The samples produced and not yet taken.
#[derive(Default)]
pub(crate) struct Speaker {
    samples: Vec<[f32; 2]>,
}

impl Speaker {
    pub(crate) fn take(&mut self, out: &mut Vec<[f32; 2]>) {
        out.append(&mut self.samples);
    }

    pub(crate) fn clear(&mut self) {
        self.samples.clear();
    }
}

impl AudioOutput for Speaker {
    type Err = Infallible;

    fn push_sample(&mut self, left: f64, right: f64) -> Result<(), Infallible> {
        if self.samples.len() >= AUDIO_BACKLOG {
            self.samples.drain(..AUDIO_BACKLOG / 2);
        }
        let clamp = |sample: f64| sample.clamp(-1.0, 1.0) as f32;
        self.samples.push([clamp(left), clamp(right)]);
        Ok(())
    }
}

/// There is never a saved file.
#[derive(Debug)]
pub(crate) struct NoSave;

impl std::fmt::Display for NoSave {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("no save file")
    }
}

/// A save store that keeps nothing, so every run starts the same.
pub(crate) struct Forgetful;

impl SaveWriter for Forgetful {
    type Err = NoSave;

    fn load_bytes(&mut self, _extension: &str) -> Result<Vec<u8>, NoSave> {
        Err(NoSave)
    }

    fn persist_bytes(&mut self, _extension: &str, _bytes: &[u8]) -> Result<(), NoSave> {
        Ok(())
    }

    fn load_serialized<D: Decode<()>>(&mut self, _extension: &str) -> Result<D, NoSave> {
        Err(NoSave)
    }

    fn persist_serialized<E: Encode>(&mut self, _extension: &str, _data: E) -> Result<(), NoSave> {
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn draw(screen: &mut Screen, width: u32, height: u32, color: Color) {
        let frame = vec![color; (width * height) as usize];
        let size = FrameSize { width, height };
        let timing = FrameTiming::from_average_fps(60.0);
        let Ok(()) = screen.render_frame(&frame, size, timing, RenderFrameOptions::default());
    }

    #[test]
    fn frames_of_other_sizes_are_cropped_or_padded() {
        let mut screen = Screen::new(4, 2);
        let white = Color::rgb(255, 255, 255);
        draw(&mut screen, 2, 1, white);
        assert_eq!(&screen.rgba()[4..12], [255, 255, 255, 255, 0, 0, 0, 255]);
        assert_eq!(&screen.rgba()[16..20], [0, 0, 0, 255]);
        draw(&mut screen, 8, 8, white);
        assert!(screen.rgba().iter().all(|&byte| byte == 255));
        assert_eq!(screen.rgba().len(), 32);
    }

    #[test]
    fn untaken_audio_is_bounded() {
        let mut speaker = Speaker::default();
        for _ in 0..AUDIO_BACKLOG * 3 {
            let Ok(()) = speaker.push_sample(2.0, -2.0);
        }
        let mut out = Vec::new();
        speaker.take(&mut out);
        assert!(out.len() <= AUDIO_BACKLOG);
        assert_eq!(out[0], [1.0, -1.0]);
    }
}
