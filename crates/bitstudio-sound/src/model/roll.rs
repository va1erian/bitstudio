//! Where the notes of a piece are in time.
//!
//! Tracks have speeds and lengths of their own and go round separately, so time
//! is counted in frames. A roll shows a stretch as long as the longest track;
//! in the next one, a shorter track may be somewhere else.

use std::ops::Range;

use super::{Kind, Piece, Step, Track};

/// The row of a note.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lane {
    /// A MIDI number.
    Pitch(u8),
    /// A position in [`Roll::drums`].
    Drum(usize),
}

/// A note that sounds.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Mark {
    /// The track's position in the piece.
    pub track: usize,
    /// Its row.
    pub lane: Lane,
    /// The frames it is held, from the beginning of the roll.
    pub frames: Range<u32>,
    /// Whether the track has been round since the roll began, so that the text
    /// has this note further left.
    pub again: bool,
    /// The step of the track that strikes it.
    pub step: usize,
}

/// A stretch of a piece.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Roll {
    /// How long it is, in frames.
    pub frames: u32,
    /// The notes of the first track, then those of the next.
    pub marks: Vec<Mark>,
    /// The frames at which the bars of the longest track begin, without 0.
    pub bars: Vec<u32>,
    /// The instruments that have a row: those that notes can name, and then
    /// others that the text names by mistake.
    pub drums: Vec<String>,
}

impl Roll {
    /// The stretch number `round` of `piece`, with a row for each of `drums`.
    pub fn new(piece: &Piece, round: u32, drums: &[String]) -> Roll {
        let frames = piece.frames();
        let mut roll = Roll {
            frames,
            drums: drums.to_vec(),
            ..Roll::default()
        };
        if frames == 0 {
            return roll;
        }
        let longest = piece.tracks.iter().find(|t| t.frames() == frames);
        if let Some(track) = longest {
            let bars = track.bars.iter();
            roll.bars = bars.map(|&step| step as u32 * track.speed).collect();
        }
        for (number, track) in piece.tracks.iter().enumerate() {
            if !track.steps.is_empty() {
                roll.add(number, track, u64::from(round), piece.kind);
            }
        }
        roll
    }

    fn add(&mut self, number: usize, track: &Track, round: u64, kind: Kind) {
        let (count, speed) = (track.steps.len() as u64, u64::from(track.speed));
        let from = round * u64::from(self.frames);
        let to = from + u64::from(self.frames);
        let first = from / speed;
        let end = match kind {
            Kind::Song => to.div_ceil(speed),
            Kind::Effect => count,
        };
        // What is held at the beginning may have been struck a round before.
        let mut sounding: Option<(Lane, u64)> = None;
        for step in first.saturating_sub(count)..end {
            let lane = match &track.steps[(step % count) as usize] {
                Step::Hold => continue,
                Step::Rest => None,
                Step::Note(pitch) => Some(Lane::Pitch(*pitch)),
                Step::Named(name) => Some(self.drum(name)),
            };
            if let Some((lane, struck)) = sounding.take() {
                self.mark(
                    number,
                    lane,
                    struck..step,
                    (first + count, count),
                    from,
                    speed,
                );
            }
            sounding = lane.map(|lane| (lane, step));
        }
        if let Some((lane, struck)) = sounding {
            self.mark(
                number,
                lane,
                struck..end,
                (first + count, count),
                from,
                speed,
            );
        }
    }

    /// Adds the part of a note that lies in the roll. `steps` count from the
    /// beginning of the piece, as does `again`, the first one that repeats a
    /// track of `count`.
    fn mark(
        &mut self,
        track: usize,
        lane: Lane,
        steps: Range<u64>,
        (again, count): (u64, u64),
        from: u64,
        speed: u64,
    ) {
        let place = |step: u64| {
            let frame = (step * speed).saturating_sub(from);
            frame.min(u64::from(self.frames)) as u32
        };
        let frames = place(steps.start)..place(steps.end);
        if !frames.is_empty() {
            self.marks.push(Mark {
                track,
                lane,
                frames,
                again: steps.start >= again,
                step: (steps.start % count) as usize,
            });
        }
    }

    fn drum(&mut self, name: &str) -> Lane {
        let known = self.drums.iter().position(|drum| drum == name);
        Lane::Drum(known.unwrap_or_else(|| {
            self.drums.push(name.to_owned());
            self.drums.len() - 1
        }))
    }
}
