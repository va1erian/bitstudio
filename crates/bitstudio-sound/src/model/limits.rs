//! Notes that a machine does not play as they are written.

use std::sync::Arc;

use rivet_project::Target;

use super::{Instrument, Lane, Mark, Piece, Roll, Step};

/// The highest note of the FM chip, G#8. Higher ones sound as that one, also where
/// the chip is only imitated (`rivet_fm::LAST_PITCH`).
pub const TOP: u8 = 116;

/// What a machine cannot do with a note.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Limit {
    /// The Mega Drive has one noise generator, which follows the loudest voice
    /// (`noise_update` in `rivet-m68k/runtime/voice.s`).
    OneNoise,
    /// The Mega Drive plays one recording at a time, the last one struck, and beside it
    /// one that is a drum (`rivet-m68k/runtime/sample.s`).
    OneSample,
    /// The note is above [`TOP`].
    TooHigh,
    /// All noise of the Super Nintendo has the pitch that was set last
    /// (`noise_pitch` in `rivet-w65816/src/runtime/sound.s`).
    OnePitch,
}

impl Limit {
    /// All there are.
    pub const ALL: [Limit; 4] = [
        Limit::OneNoise,
        Limit::OneSample,
        Limit::TooHigh,
        Limit::OnePitch,
    ];

    /// Whether `target` has it.
    pub fn is_on(self, target: Target) -> bool {
        match self {
            Limit::OneNoise | Limit::OneSample => target == Target::MegaDrive,
            Limit::OnePitch => target == Target::Snes,
            Limit::TooHigh => true,
        }
    }

    /// What is to be said about `count` notes.
    pub fn says(self, count: usize) -> String {
        let notes = if count == 1 { "note" } else { "notes" };
        match self {
            Limit::OneNoise => format!("{count} {notes} at once for the one noise generator"),
            Limit::OneSample => {
                format!("{count} recorded {notes} at once, of which one is heard, and one drum")
            }
            Limit::TooHigh => format!("{count} {notes} above G#8, which sound as that"),
            Limit::OnePitch => format!("{count} noise {notes} at once, which get one pitch"),
        }
    }
}

/// A noise and until when it sounds.
struct Noise {
    mark: usize,
    end: u32,
    /// Its rate on the Super Nintendo.
    rate: u8,
    /// Whether that plays a recording in its place.
    recorded: bool,
}

/// What is wrong with the notes of `roll`, by their position in
/// [`Roll::marks`]. `band` has the instruments that `piece` can use.
pub fn limits(roll: &Roll, piece: &Piece, band: &[Arc<Instrument>]) -> Vec<(usize, Limit)> {
    let mut found = Vec::new();
    let mut order: Vec<usize> = (0..roll.marks.len()).collect();
    order.sort_by_key(|at| roll.marks[*at].frames.start);
    let mut sounding: Vec<Noise> = Vec::new();
    // The last recording at any pitch, and the last drum.
    let mut recorded: [Option<(usize, u32)>; 2] = [None; 2];
    for at in order {
        let mark = &roll.marks[at];
        let Some((instrument, pitch)) = played(mark, roll, piece, band) else {
            continue;
        };
        // With a voice too, it is not a recording that the Mega Drive plays.
        if let (Some(recording), None) = (&instrument.recorded, &instrument.fm) {
            let old = recorded[usize::from(recording.drum)].replace((at, mark.frames.end));
            if let Some((old, _)) = old.filter(|(_, end)| *end > mark.frames.start) {
                found.extend([(old, Limit::OneSample), (at, Limit::OneSample)]);
            }
            continue;
        }
        let Some(voice) = &instrument.fm else {
            continue;
        };
        if !voice.noise.on {
            if pitch > TOP {
                found.push((at, Limit::TooHigh));
            }
            continue;
        }
        let new = Noise {
            mark: at,
            end: mark.frames.end,
            // Three rates make an octave, so four notes share one.
            rate: pitch / 4,
            recorded: instrument.recorded.is_some(),
        };
        sounding.retain(|noise| noise.end > mark.frames.start);
        for old in &sounding {
            found.extend([(old.mark, Limit::OneNoise), (at, Limit::OneNoise)]);
            if old.rate != new.rate && !old.recorded && !new.recorded {
                found.extend([(old.mark, Limit::OnePitch), (at, Limit::OnePitch)]);
            }
        }
        sounding.push(new);
    }
    found.sort_by_key(|(at, limit)| (*at, *limit as u8));
    found.dedup();
    found
}

/// What plays a note, and its MIDI number.
fn played<'a>(
    mark: &Mark,
    roll: &Roll,
    piece: &Piece,
    band: &'a [Arc<Instrument>],
) -> Option<(&'a Instrument, u8)> {
    let named = |name: &str| band.iter().find(|i| i.name == name).map(Arc::as_ref);
    match mark.lane {
        Lane::Pitch(pitch) => {
            let track = piece.tracks.get(mark.track)?;
            debug_assert!(matches!(track.steps.get(mark.step), Some(Step::Note(_))));
            Some((named(track.instrument.as_ref()?)?, pitch))
        }
        Lane::Drum(drum) => {
            let instrument = named(roll.drums.get(drum)?)?;
            Some((instrument, instrument.key() + super::LOWEST_KEY))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Book;
    use rivet_compiler::Source;

    /// The limits that the first song of `text` meets, by the frame.
    fn met(text: &str) -> Vec<(u32, Limit)> {
        let book = Book::read(
            rivet_project::Kind::Flat,
            &[Source {
                name: "a.snd".into(),
                text: text.into(),
            }],
            &crate::Recordings::default(),
        );
        let piece = &book.pieces("a.snd")[0];
        assert_eq!(piece.problems.everywhere(), None);
        let roll = Roll::new(piece, 0, &[]);
        let found = limits(&roll, piece, &book.band());
        let start = |(at, limit): (usize, Limit)| (roll.marks[at].frames.start, limit);
        found.into_iter().map(start).collect()
    }

    #[test]
    fn two_tracks_want_the_noise_generator() {
        let song = |other: &str| {
            format!(
                "music M {{ speed: 1, track {{ notes: \"hat . hat .\" }}
                    track {{ notes: \"{other}\" }} }}"
            )
        };
        assert_eq!(met(&song("kick . . hat")), []);
        assert_eq!(
            met(&song(". . hat .")),
            [(2, Limit::OneNoise), (2, Limit::OneNoise)]
        );
        // A crash is a lower noise than the hat, so it also takes its pitch.
        let long = met(&song("crash - - -"));
        for limit in [Limit::OneNoise, Limit::OnePitch] {
            let hats = |frame| long.contains(&(frame, limit));
            assert!(hats(0) && hats(2), "{long:?}");
        }
    }

    #[test]
    fn noise_and_tones_have_limits_of_their_own() {
        let track = |instrument: &str, notes: &str| {
            format!("track {{ instrument: {instrument}, notes: \"{notes}\" }}")
        };
        let song = |a: &str, b: &str| format!("music M {{ speed: 1, {a} {b} }}");
        let high = song(&track("noise", "A8 . ."), &track("lead", ". G#8 A8"));
        assert_eq!(met(&high), [(2, Limit::TooHigh)]);
        let near = met(&song(&track("noise", "C4"), &track("noise", "D4")));
        assert_eq!(near, [(0, Limit::OneNoise), (0, Limit::OneNoise)]);
    }
}
