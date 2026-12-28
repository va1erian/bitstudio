//! Reading pieces and laying them out.

use super::*;
use rivet_compiler::Source;

fn read(text: &str) -> Book {
    Book::read(
        rivet_project::Kind::Flat,
        &[Source {
            name: "a.snd".into(),
            text: text.into(),
        }],
        &crate::Recordings::default(),
    )
}

fn one(text: &str) -> Arc<Piece> {
    read(text).pieces("a.snd")[0].clone()
}

#[test]
fn what_the_text_leaves_out_is_filled_in() {
    let piece = one(
        "music M { track { notes: \"C4 - . | A3\n F#3 kick\" } track { speed: 3, volume: 9, \
         notes: \"kick .\" } }",
    );
    let [tune, drums] = &piece.tracks[..] else {
        panic!("two tracks")
    };
    assert_eq!(tune.instrument.as_deref(), Some("lead"));
    assert_eq!((tune.volume(), tune.speed), (12, 6));
    let kick = Step::Named("kick".into());
    let wanted = [
        Step::Note(60),
        Step::Hold,
        Step::Rest,
        Step::Note(57),
        Step::Note(54),
        kick,
    ];
    assert_eq!(tune.steps, wanted);
    assert_eq!(tune.bars, [3, 4]);
    assert_eq!((drums.instrument.as_ref(), drums.volume()), (None, 9));
    assert_eq!((piece.frames(), drums.frames()), (36, 6));
    assert_eq!(one("sound S { notes: \"C4\" }").frames(), 4);
}

#[test]
fn songs_come_first_and_other_mistakes_do_not_matter() {
    let sounds = "sound A { notes: \"C4\" } music B { track { notes: \"C4\" } }
         sound C { notes: \"X9\" }";
    let book = read(sounds).with("main.rv", "system s { nope(); }");
    let found: Vec<_> = (book.pieces("a.snd").iter())
        .map(|p| (p.name.as_str(), p.problems.everywhere().is_some()))
        .collect();
    assert_eq!(found, [("B", false), ("A", false), ("C", true)]);
    assert!(book.pieces("b.snd").is_empty());
}

#[test]
fn programs_stand_alone() {
    let constants = "let TWO: i16 = 2; let LOUD: i16 = 4 + TWO;";
    let text = "// é\n
        instrument MINE { decay: LOUD, fm { noise: LOUD > 3 } }
        instrument BAD { fm { feedback: 99 } }
        sound S { /* é */ instrument: MINE, volume: LOUD * 2, slide: -4, notes: \"C4\" }";
    let book = read(text).with("main.rv", constants);
    let program = book.script(&book.pieces("a.snd")[0], 0, &[]).sounds;
    assert!(program.contains("instrument MINE { decay: 6, fm { noise: true } }"));
    assert!(program.contains("volume: 12, slide: -4"), "{program}");
    assert!(!program.contains("LOUD") && !program.contains("BAD"));
}

#[test]
fn short_tracks_go_round_under_long_ones() {
    let piece = one(
        "music M { speed: 2, track { notes: \"C4 - E4 . . .\" } track { notes: \"kick - . -\" } }",
    );
    let roll = Roll::new(&piece, 0, &[]);
    let mark = |track, lane, frames, again, step| Mark {
        track,
        lane,
        frames,
        again,
        step,
    };
    assert_eq!(roll.frames, 12);
    let kick = Lane::Drum(0);
    assert_eq!(
        roll.marks,
        [
            mark(0, Lane::Pitch(60), 0..4, false, 0),
            mark(0, Lane::Pitch(64), 4..6, false, 2),
            mark(1, kick, 0..4, false, 0),
            mark(1, kick, 8..12, true, 0),
        ]
    );
    assert_eq!(roll.drums, ["kick"]);
    // Six steps against four: the second round begins in the middle.
    let next = Roll::new(&piece, 1, &[]);
    assert_eq!(next.marks[2..], [mark(1, kick, 4..8, false, 0)]);
}

#[test]
fn a_note_is_held_from_one_round_into_the_next() {
    let piece = one("music M { speed: 1, track { notes: \"- . C4 -\" } }");
    let places = |round| {
        let marks = Roll::new(&piece, round, &[]).marks;
        marks.into_iter().map(|m| m.frames).collect::<Vec<_>>()
    };
    assert_eq!(places(0), vec![2..4]);
    assert_eq!(places(1), vec![0..1, 2..4]);
}
