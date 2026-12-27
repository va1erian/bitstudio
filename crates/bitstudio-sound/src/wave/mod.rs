//! Previewing a WAV file: its picture, what it says about itself, and hearing it.
//!
//! What is shown and heard is what [`rivet_sample::Wave`] makes of the file,
//! which is what a game gets: one channel, and nothing after what repeats.

mod face;
mod peaks;
mod player;
mod view;

use std::sync::Arc;

use rivet_sample::Wave;

pub use player::{Playback, Position};
pub use view::WaveView;

use crate::model::word;

/// What the user does with the picture of a recording.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WaveMsg {
    /// Plays it from the start, or ends what plays.
    Toggle,
    /// Plays it from this sample on.
    From(usize),
}

/// A recording that was read from a file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Clip(Arc<Wave>);

impl Clip {
    /// Reads a WAV file.
    ///
    /// # Errors
    ///
    /// A message for people when the file is damaged or of a kind that games
    /// cannot use.
    pub fn parse(file: &[u8]) -> Result<Clip, String> {
        let wave = Wave::parse(file).map_err(|problem| problem.to_string())?;
        Ok(Clip(Arc::new(wave)))
    }

    /// How many samples there are; at least one.
    fn samples(&self) -> usize {
        self.0.samples.len()
    }

    fn seconds(&self, samples: usize) -> f64 {
        samples as f64 / f64::from(self.0.rate)
    }

    /// What the line above the picture says.
    pub fn describe(&self) -> String {
        let wave = &*self.0;
        let mut facts = vec![
            format!("{} Hz", wave.rate),
            format!("{:.3} s", self.seconds(self.samples())),
            format!("{} samples", self.samples()),
        ];
        if let Some(root) = wave.root {
            // In sixteenths of a semitone; a root is below 128 semitones.
            let note = word(u8::try_from(root / 16).unwrap_or(u8::MAX));
            facts.push(match root % 16 {
                0 => format!("note {note}"),
                above => format!("note {note} +{above}/16"),
            });
        }
        if let Some(from) = wave.repeat {
            facts.push(format!("repeats from {:.3} s", self.seconds(from)));
        }
        facts.join(" · ")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_line_tells_what_the_file_says() {
        let wave = Wave {
            rate: 8000,
            samples: vec![0; 4000],
            root: Some(61 * 16 + 5),
            repeat: Some(2000),
        };
        let clip = Clip::parse(&wave.to_bytes()).unwrap();
        assert_eq!(
            clip.describe(),
            "8000 Hz · 0.500 s · 4000 samples · note C#4 +5/16 · repeats from 0.250 s"
        );
        assert!(Clip::parse(b"not a sound").unwrap_err().contains("WAV"));
    }
}
