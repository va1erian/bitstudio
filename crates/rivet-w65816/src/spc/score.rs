//! The tracks of a program as bytes for the driver, which describes them.

use std::collections::HashMap;

use rivet_mir::instruments::NoteRange;
use rivet_mir::score::{Score, Step, Style, Track};

/// What the sound processor gets of a score: its bytes, and where in them things
/// are.
#[derive(Default)]
pub(super) struct Packed {
    pub(super) bytes: Vec<u8>,
    /// Where each effect begins.
    pub(super) effects: Vec<u16>,
    /// Where each song begins.
    pub(super) songs: Vec<u16>,
    /// Where the styles with a note of their own begin.
    pub(super) hits: u16,
}

/// Marks the step of a style with a note of its own.
const HIT: u8 = 0x80;
/// Behind the last step of a track.
const END: u8 = 0xFF;
/// A byte of a step from 1 to this holds for so many steps. Notes are above it: the
/// lowest that can be written is B0, MIDI number 23.
pub(super) const LONGEST_HOLD: u8 = 16;

/// The instruments that steps strike by name, in the order of their numbers.
#[derive(Default)]
struct Hits {
    numbers: HashMap<(Style, u8), u8>,
    bytes: Vec<u8>,
}

impl Hits {
    fn number(&mut self, style: Style, note: u8) -> Result<u8, String> {
        if let Some(number) = self.numbers.get(&(style, note)) {
            return Ok(*number);
        }
        let number = self.numbers.len() as u8;
        if number >= END - HIT {
            return Err(format!("notes name more than {} instruments", END - HIT));
        }
        self.numbers.insert((style, note), number);
        self.bytes.extend(style_bytes(style));
        self.bytes.push(note);
        Ok(number)
    }
}

fn style_bytes(style: Style) -> [u8; 5] {
    let [slide, slide_high] = style.slide.to_le_bytes();
    [
        style.instrument,
        style.decay,
        slide,
        slide_high,
        style.vibrato,
    ]
}

/// Packs `score`, to be at the address `at`. Every instrument that is struck has to
/// have one of `ranges`.
pub(super) fn pack(score: &Score, at: u16, ranges: &[Option<NoteRange>]) -> Result<Packed, String> {
    let mut packed = Packed::default();
    let mut hits = Hits::default();
    let place = |bytes: &[u8]| {
        let end = usize::from(at) + bytes.len();
        u16::try_from(end).map_err(|_| "the songs and sounds are too long".to_string())
    };
    let mut put = |out: &mut Vec<u8>, track: &Track| {
        let start = place(out)?;
        check(track, ranges)?;
        out.extend(style_bytes(track.style));
        out.extend([track.volume * 4, track.speed]);
        put_steps(out, &track.steps, &mut hits)?;
        out.push(END);
        Ok::<u16, String>(start)
    };
    for track in &score.effects {
        packed.effects.push(put(&mut packed.bytes, track)?);
    }
    for song in &score.songs {
        let tracks = song.iter().map(|track| put(&mut packed.bytes, track));
        let tracks = tracks.collect::<Result<Vec<u16>, String>>()?;
        if tracks.is_empty() || tracks.len() > 4 {
            return Err("a song has between 1 and 4 tracks".into());
        }
        packed.songs.push(place(&packed.bytes)?);
        packed.bytes.push(tracks.len() as u8);
        packed
            .bytes
            .extend(tracks.into_iter().flat_map(u16::to_le_bytes));
    }
    packed.hits = place(&packed.bytes)?;
    packed.bytes.extend(hits.bytes);
    Ok(packed)
}

/// Puts down the steps of a track. Those in which nothing new happens, holds and
/// the rests behind a rest, are only counted.
fn put_steps(out: &mut Vec<u8>, steps: &[Step], hits: &mut Hits) -> Result<(), String> {
    let mut held = 0;
    let mut resting = false;
    for &step in steps {
        if step == Step::Hold || resting && step == Step::Silence {
            held += 1;
            if held == LONGEST_HOLD {
                out.push(std::mem::take(&mut held));
            }
            continue;
        }
        if held > 0 {
            out.push(std::mem::take(&mut held));
        }
        resting = step == Step::Silence;
        out.push(match step {
            Step::Silence => 0,
            // It is counted above.
            Step::Hold => continue,
            Step::Note(note) => note,
            Step::Hit(style, note) => HIT | hits.number(style, note)?,
        });
    }
    if held > 0 {
        out.push(held);
    }
    Ok(())
}

/// Whether the driver can play it.
fn check(track: &Track, ranges: &[Option<NoteRange>]) -> Result<(), String> {
    let struck = |style: Style, note: u8| {
        let range = ranges.get(usize::from(style.instrument));
        matches!(range, Some(Some(_))) && (LONGEST_HOLD + 1..HIT).contains(&note)
    };
    let steps = track.steps.iter().all(|step| match *step {
        Step::Silence | Step::Hold => true,
        Step::Note(note) => struck(track.style, note),
        Step::Hit(style, note) => struck(style, note),
    });
    if steps && !track.steps.is_empty() && track.volume < 16 && track.speed > 0 {
        Ok(())
    } else {
        Err("a track is malformed".into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_goes_on_is_counted() {
        use Step::{Hold, Note, Silence};
        let longest = usize::from(LONGEST_HOLD);
        let mut steps = vec![Hold, Note(60), Hold, Hold, Silence, Hold, Silence, Silence];
        steps.push(Note(62));
        steps.extend(vec![Hold; 2 * longest + 1]);
        steps.extend([Note(64), Silence]);
        let mut bytes = Vec::new();
        put_steps(&mut bytes, &steps, &mut Hits::default()).expect("no hits");
        let full = LONGEST_HOLD;
        assert_eq!(bytes, [1, 60, 2, 0, 3, 62, full, full, 1, 64, 0]);
    }
}
