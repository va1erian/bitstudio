//! The settings that the panels show, by row. A test compares them with those
//! the compiler accepts.

use rivet_compiler::settings::{FM, MANNER, OPERATOR, PRIORITY, SAMPLE};
use rivet_project::Kind as Project;

use super::cell::Cell;
use super::envelope::SETTINGS;
use crate::model::{Fm, Instrument, Kind, Piece, Recorded, TRACK};
use crate::text::{Edit, Place};

/// The operators of a voice that was noise.
const OPERATORS: [&str; 4] = [
    "operator { decay: 10, sustain: 3, level: 30, multiple: 2 }",
    "operator { decay: 8, sustain: 2, level: 8 }",
    "operator { decay: 10, sustain: 3, level: 36 }",
    "operator { decay: 8, sustain: 2, level: 14 }",
];

/// The settings of a song or an effect as a whole.
pub(super) fn piece(piece: &Piece) -> Vec<Cell> {
    vec![Cell::tempo(&piece.place(), &piece.speed)]
}

/// The settings of a track, and of the effect that it is. Its instrument has a list,
/// and its notes a roll.
pub(super) fn track(project: Project, piece: &Piece, at: usize) -> Vec<Cell> {
    let Some(track) = piece.tracks.get(at) else {
        return Vec::new();
    };
    let place = piece.track_place(at);
    let layered = project == Project::Space && piece.kind == Kind::Song;
    // The layer is the last of them.
    let count = TRACK.len() - usize::from(!layered);
    let mut cells = Cell::numbers(&place, &TRACK[..count], &track.settings[..count]);
    if piece.kind == Kind::Effect {
        cells.push(Cell::number(&place, PRIORITY, &piece.priority));
    }
    cells.push(Cell::steps(&place, &track.notes));
    cells
}

/// How notes are played.
pub(super) fn manner(instrument: &Instrument) -> Vec<Cell> {
    let place = instrument.place();
    let mut cells = vec![Cell::pitch(&place, instrument.note.as_deref())];
    cells.extend(Cell::numbers(&place, &MANNER, &instrument.manner));
    cells
}

fn set(place: &Place, key: &str, value: &str) -> Edit {
    Edit::Set(place.clone(), key.to_owned(), value.to_owned())
}

fn unset(place: &Place, key: &str) -> Edit {
    Edit::Unset(place.clone(), key.to_owned())
}

/// The settings of an FM voice as a whole. Noise has no others.
pub(super) fn fm(fm: &Fm) -> Vec<Cell> {
    let place = &fm.place;
    let settings = FM.iter().map(|field| unset(place, field.name));
    let operators = (0..fm.operators.len()).rev();
    let mut noise: Vec<Edit> = settings
        .chain(operators.map(|at| Edit::Remove(place.block(at))))
        .collect();
    noise.push(set(place, "noise", "true"));
    let mut tone = vec![
        set(place, "algorithm", "4"),
        set(place, "feedback", "3"),
        unset(place, "noise"),
    ];
    let new = OPERATORS.iter().skip(fm.operators.len());
    tone.extend(new.map(|text| Edit::Add(place.clone(), (*text).to_owned())));
    let mut cells = vec![Cell::switch("noise", &fm.noise, [tone, noise])];
    if !fm.noise.on {
        cells.extend(Cell::numbers(place, &FM, &fm.settings));
    }
    cells
}

/// The settings of a recording. Its file and its note are for the text.
pub(super) fn recorded(recorded: &Recorded) -> Vec<Cell> {
    Cell::numbers(&recorded.place, &SAMPLE, &recorded.settings)
}

/// The settings of an operator: those of its envelope, and the others.
pub(super) fn operator(fm: &Fm, at: usize) -> (Vec<Cell>, Vec<Cell>) {
    let Some(values) = fm.operators.get(at) else {
        return (Vec::new(), Vec::new());
    };
    let mut cells = Cell::numbers(&fm.place.block(at), &OPERATOR, values);
    let others = cells.split_off(SETTINGS);
    (cells, others)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::Book;
    use crate::text::edited;
    use rivet_compiler::Source;
    use std::collections::BTreeSet;

    fn read(text: &str) -> Book {
        Book::read(
            Project::Flat,
            &[Source {
                name: "a.snd".into(),
                text: text.into(),
            }],
            &crate::Recordings::default(),
        )
    }

    const VOICE: &str = "instrument I {
    fm { algorithm: 2, operator {} operator { decay: 3 } operator {} operator {} }
}";

    fn names(cells: &[Cell]) -> BTreeSet<String> {
        cells.iter().map(|c| c.name().to_owned()).collect()
    }

    /// The settings that the compiler offers when one is not known.
    fn known(text: &str) -> BTreeSet<String> {
        let sources = [Source {
            name: "a.snd".into(),
            text: text.replace("??", "nonsense: 1,"),
        }];
        let sounds = rivet_compiler::sounds(Project::Flat, &sources, &crate::Recordings::default());
        let mut problems = sounds.problems.iter();
        let problem = problems.find(|(_, p)| p.message.contains("nonsense"));
        let help = problem.expect("a problem").1.help.clone();
        let help = help.expect("the known ones");
        let words = help.split('`').skip(1).step_by(2);
        words.map(str::to_owned).collect()
    }

    /// The compiler reads `noise` before the others, and does not offer it.
    fn with_noise(mut names: BTreeSet<String>) -> BTreeSet<String> {
        names.insert("noise".to_owned());
        names
    }

    #[test]
    fn the_panels_have_every_setting_of_an_instrument() {
        let book = read(VOICE);
        let instrument = &book.instruments("a.snd")[0];
        let voice = instrument.fm.as_ref().unwrap();
        let own = known("instrument I { ?? fm { noise: true } }");
        assert_eq!(own, names(&manner(instrument)));
        let four = "operator {} ".repeat(4);
        let inner = known(&format!("instrument I {{ fm {{ ?? {four} }} }}"));
        assert_eq!(with_noise(inner), names(&fm(voice)));
        let four = four.replacen("{}", "{ ?? }", 1);
        let inner = known(&format!("instrument I {{ fm {{ {four} }} }}"));
        let (pictured, others) = operator(voice, 1);
        assert_eq!(inner, names(&[pictured, others].concat()));
    }

    #[test]
    fn the_panels_have_every_setting_of_a_track() {
        let song = "music M { speed: 7, track { ?? notes: \"C4 . | D4\" } }";
        let mut wanted = known(song);
        // These two have the list of instruments and the roll.
        assert!(wanted.remove("instrument") && wanted.remove("notes"));
        wanted.insert("steps".to_owned());
        let book = read(&song.replace("?? ", ""));
        let shown = &book.pieces("a.snd")[0];
        assert_eq!(names(&track(Project::Flat, shown, 0)), wanted);
        assert_eq!(piece(shown)[0].show(), "7  129 bpm");
        let steps = track(Project::Flat, shown, 0).pop().expect("steps");
        let text = |number| match &steps.edits(number)[..] {
            [Edit::Set(_, key, text)] if key == "notes" => text.clone(),
            other => panic!("{other:?}"),
        };
        assert_eq!(
            (text(2), text(5)),
            ("\"C4 .\"".into(), "\"C4 . | D4 . | .\"".into())
        );
    }

    #[test]
    fn the_panels_have_every_setting_of_a_sound() {
        let sound = "sound S { ?? notes: \"C4\" }";
        let mut wanted = known(sound);
        assert!(wanted.remove("instrument") && wanted.remove("notes"));
        wanted.insert("steps".to_owned());
        let text = sound.replace("?? ", "");
        let book = read(&text);
        let shown = &book.pieces("a.snd")[0];
        assert_eq!(names(&track(Project::Flat, shown, 0)), wanted);
        // The priority is read, changed and written like the others.
        let priority = |book: &Book| {
            let cells = track(Project::Flat, &book.pieces("a.snd")[0], 0);
            cells
                .into_iter()
                .find(|c| c.name() == "priority")
                .expect("it")
        };
        assert_eq!(priority(&book).show(), "1");
        let written = edited(&text, &priority(&book).edits(3)).expect("it is there");
        assert!(written.contains("priority: 3"), "{written}");
        let book = read(&written);
        assert_eq!(priority(&book).show(), "3");
        assert_eq!(book.pieces("a.snd")[0].problems, crate::Problems::default());
    }

    #[test]
    fn noise_and_back_is_always_right() {
        let mut text = VOICE.to_owned();
        for _ in 0..2 {
            text = edited(&text, &noise_edits(&text)).expect("it is there");
            let book = read(&text);
            let problems = &book.instruments("a.snd")[0].problems;
            assert_eq!(*problems, crate::Problems::default(), "{text}");
        }
        assert!(text.contains("decay: 8"), "{text}");
    }

    fn noise_edits(text: &str) -> Vec<Edit> {
        let book = read(text);
        fm(book.instruments("a.snd")[0].fm.as_ref().unwrap())[0].turned()
    }
}
