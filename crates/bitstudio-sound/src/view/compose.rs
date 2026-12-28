//! What the buttons change in a song or an effect.

use super::actions::Outcome;
use super::msg::TrackAction;
use crate::model::{Book, Kind, Origin, Piece, Track};
use crate::text::{Edit, Notes};

/// What `action` does to the track number `at` of `piece`.
pub(super) fn act(book: &Book, piece: &Piece, at: usize, action: TrackAction) -> Outcome {
    let count = piece.tracks.len();
    let place = piece.track_place(at);
    let room = count < book.project().song_voices();
    let edit = match action {
        _ if piece.kind == Kind::Effect => None,
        TrackAction::Add if room => Some(Edit::Add(piece.place(), silent(piece.tracks.get(at)))),
        TrackAction::Copy if room => book.block(&place).map(|t| Edit::Add(piece.place(), t)),
        TrackAction::Left if at > 0 => Some(Edit::Swap(piece.track_place(at - 1))),
        TrackAction::Right if at + 1 < count => Some(Edit::Swap(place)),
        TrackAction::Remove if count > 1 => Some(Edit::Remove(place)),
        _ => None,
    };
    match edit {
        Some(edit) => Outcome {
            track: Some(action),
            ..Outcome::of(vec![edit])
        },
        None => Outcome::default(),
    }
}

/// A track without notes, as long as `like` and with its bars.
fn silent(like: Option<&Track>) -> String {
    let mut speed = String::new();
    let mut notes = Notes::new("");
    if let Some(like) = like {
        if like.settings[1].origin != Origin::Default {
            speed = format!("speed: {}, ", like.speed);
        }
        notes = Notes::new(&like.notes);
        notes.clear(0..notes.words().len());
    }
    if notes.words().is_empty() {
        notes.resize(16);
    }
    format!(
        "track {{ instrument: lead, {speed}notes: \"{}\" }}",
        notes.text()
    )
}

/// The call that plays `piece`, to be pasted into a program.
pub(super) fn call(piece: &Piece) -> String {
    let play = match piece.kind {
        Kind::Song => "play_music",
        Kind::Effect => "play",
    };
    format!("{play}({});", piece.name)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::text::edited;
    use rivet_compiler::Source;

    /// The song after `action` on its track number `at`.
    fn after(text: &str, at: usize, action: TrackAction) -> Option<String> {
        let book = Book::read(
            rivet_project::Kind::Flat,
            &[Source {
                name: "a.snd".into(),
                text: text.into(),
            }],
            &crate::Recordings::default(),
        );
        let outcome = act(&book, &book.pieces("a.snd")[0], at, action);
        (!outcome.edits.is_empty()).then(|| edited(text, &outcome.edits).expect("it is there"))
    }

    #[test]
    fn tracks_come_go_and_change_places() {
        let text = "music M {\n  track { speed: 3, notes: \"C4 - | D4 .\" } // a\n  \
                    track { notes: \"kick\" }\n}";
        let more = after(text, 0, TrackAction::Add).expect("room");
        let new = "\n  track { instrument: lead, speed: 3, notes: \". . | . .\" }\n}";
        assert!(more.ends_with(new), "{more}");
        let copy = after(text, 1, TrackAction::Copy).expect("room");
        assert_eq!(copy.matches("track { notes: \"kick\" }").count(), 2);
        assert_eq!(
            after(text, 0, TrackAction::Right),
            after(text, 1, TrackAction::Left)
        );
        assert_eq!(after(text, 0, TrackAction::Left), None);
        let less = after(text, 0, TrackAction::Remove).expect("two");
        assert_eq!(after(&less, 0, TrackAction::Remove), None);
        let full = after(&more, 0, TrackAction::Copy).expect("three");
        assert_eq!(after(&full, 0, TrackAction::Add), None);
        assert_eq!(
            after("sound S { notes: \"C4\" }", 0, TrackAction::Add),
            None
        );
    }
}
