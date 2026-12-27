//! The tracks of a program as bytes for the driver, which describes them.

use std::collections::HashMap;

use rivet_mir::instruments::NoteRange;
use rivet_mir::score::{LOWEST_NOTE, Score, Step, Style, Track};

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

/// Steps of silence that follow each other are one byte, from 0 for one of them.
const SILENCE: u8 = 0;
/// The same for steps that hold a note. The bytes below the lowest note are shared out
/// about evenly, with which the songs of Emberfall are the shortest.
pub(super) const HOLD: u8 = 11;
const _: () = assert!(SILENCE < HOLD && HOLD < LOWEST_NOTE);
/// Marks the step of a style with a note of its own.
const HIT: u8 = 0x80;
/// Behind the last step of a track.
const END: u8 = 0xFF;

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

/// The bytes of `count` steps that say the same: from `first` for one of them to what
/// is before `end` for as many as a byte can stand for.
fn counted(first: u8, end: u8, count: usize) -> impl Iterator<Item = u8> {
    let most = usize::from(end - first);
    let bytes = (0..count).step_by(most);
    bytes.map(move |before| first + ((count - before).min(most) - 1) as u8)
}

/// Appends the steps of a track.
fn put_steps(out: &mut Vec<u8>, steps: &[Step], hits: &mut Hits) -> Result<(), String> {
    let goes_on = |a: &Step, b: &Step| a == b && matches!(a, Step::Silence | Step::Hold);
    for run in steps.chunk_by(goes_on) {
        match run[0] {
            Step::Silence => out.extend(counted(SILENCE, HOLD, run.len())),
            Step::Hold => out.extend(counted(HOLD, LOWEST_NOTE, run.len())),
            Step::Note(note) => out.push(note),
            Step::Hit(style, note) => out.push(HIT | hits.number(style, note)?),
        }
    }
    Ok(())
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
        out.extend([(track.priority << 6) | (track.volume * 4), track.speed]);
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

/// Whether the driver can play it.
fn check(track: &Track, ranges: &[Option<NoteRange>]) -> Result<(), String> {
    let struck = |style: Style, note: u8| {
        let range = ranges.get(usize::from(style.instrument));
        matches!(range, Some(Some(_))) && (LOWEST_NOTE..HIT).contains(&note)
    };
    let steps = track.steps.iter().all(|step| match *step {
        Step::Silence | Step::Hold => true,
        Step::Note(note) => struck(track.style, note),
        Step::Hit(style, note) => struck(style, note),
    });
    if steps
        && !track.steps.is_empty()
        && track.volume < 16
        && track.priority < 4
        && track.speed > 0
    {
        Ok(())
    } else {
        Err("a track is malformed".into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn packed(steps: &[Step]) -> Vec<u8> {
        let mut out = Vec::new();
        put_steps(&mut out, steps, &mut Hits::default()).expect("few enough");
        out
    }

    #[test]
    fn steps_that_go_on_are_counted() {
        let (note, hold, rest) = (Step::Note(60), Step::Hold, Step::Silence);
        assert_eq!(packed(&[note, note, hold, rest]), [60, 60, HOLD, 0]);
        let steps = [vec![hold; 12], vec![rest; 11], vec![hold; 13]].concat();
        assert_eq!(packed(&steps), [22, 10, 22, HOLD]);
        assert_eq!(packed(&[rest; 25]), [10, 10, 2]);
        for count in 1..60 {
            let of = |byte: &u8| usize::from(byte - HOLD) + 1;
            let bytes = packed(&vec![hold; count]);
            assert_eq!(bytes.iter().map(of).sum::<usize>(), count);
        }
    }
}
