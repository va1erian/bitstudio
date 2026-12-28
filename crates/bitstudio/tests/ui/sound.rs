//! The Sound face: what it lists and shows, and hearing it.

use crate::common::{Driver, Fixture, drive, save};
use bitstudio::ui::{Cmd, Msg};
use bitstudio_sound::text::{Edit, Item, Place};
use bitstudio_sound::{Action, Kind, Look, SoundMsg};
use rivet_project::Target;
use std::path::{Path, PathBuf};
use xui::Theme;

/// A sound file of the tests' own, beside the starter's.
pub const SOUND: &str = "src/effects.snd";

fn example(name: &str) -> PathBuf {
    let examples = concat!(env!("CARGO_MANIFEST_DIR"), "/../../examples");
    PathBuf::from(examples).join(name)
}

/// The Sound face of the source `name`.
pub fn show(d: &Driver, name: &str) {
    d.checked();
    d.open(name);
    d.send(Msg::Face(true));
}

pub fn plays_beyond(d: &Driver, frames: u64) {
    let playing = |s: &bitstudio::report::State| s.playing.as_ref().is_some_and(|p| p.1 > frames);
    d.until("the preview", playing);
}

#[test]
fn songs_are_shown_and_played() {
    for (name, theme) in [
        ("light", Theme::light as fn() -> Theme),
        ("dark", Theme::dark),
    ] {
        let fixture = Fixture::new("sound-shot");
        let root = example("emberfall");
        let (image, state) = drive(theme(), fixture.config(Some(&root)), |d: &Driver| {
            show(d, "src/sound.snd");
        });
        let pieces = state.pieces.expect("the Sound face");
        assert!(pieces.iter().any(|p| p == "BATTLE_SONG"), "{pieces:?}");
        assert_eq!(state.playing, None);
        save(&image, &format!("sound-{name}"));

        let (image, state) = drive(theme(), fixture.config(Some(&root)), |d: &Driver| {
            show(d, "src/sound.snd");
            let row = d.state().pieces.unwrap();
            let row = row.iter().position(|p| p == "BATTLE_SONG").unwrap();
            d.send(Msg::Sound(SoundMsg::Choose(row)));
            d.send(Msg::Do(Cmd::Listen));
            d.send(Msg::Sound(SoundMsg::Hear(Target::Snes)));
            plays_beyond(d, 60);
        });
        assert_eq!(state.playing.unwrap().0, "BATTLE_SONG");
        save(&image, &format!("sound-playing-{name}"));
    }
}

#[test]
fn an_effect_ends_by_itself_and_a_song_when_out_of_sight() {
    let fixture = Fixture::new("sound-end");
    let root = fixture.starter();
    std::fs::write(
        root.join(SOUND),
        "sound SHORT { notes: \"C4 E4\" }\nmusic LONG { track { notes: \"C4 .\" } }\n",
    )
    .unwrap();
    drive(Theme::light(), fixture.config(Some(&root)), |d: &Driver| {
        show(d, SOUND);
        // Songs come first in the list.
        assert_eq!(d.state().pieces.unwrap(), ["LONG", "SHORT"]);
        d.send(Msg::Sound(SoundMsg::Again(1)));
        assert_eq!(d.state().playing.unwrap().0, "SHORT");
        d.until("the end", |s| s.playing.is_none());
        d.send(Msg::Do(Cmd::Listen));
        d.send(Msg::Sound(SoundMsg::Choose(0)));
        assert_eq!(d.state().playing.unwrap().0, "LONG");
        plays_beyond(d, 20);
        d.send(Msg::Face(false));
        assert_eq!((d.state().playing, d.state().pieces), (None, None));
        d.send(Msg::Do(Cmd::SwitchFace));
        assert_eq!(d.state().playing, None);
        d.send(Msg::Do(Cmd::Listen));
        d.send(Msg::Do(Cmd::CloseTab));
        assert_eq!(d.state().playing, None);
    });
}

#[test]
fn the_text_and_the_sounds_are_the_same_document() {
    let fixture = Fixture::new("sound-text");
    let root = fixture.starter();
    std::fs::write(root.join(SOUND), "music A { track { notes: \"C4\" } }").unwrap();
    drive(Theme::light(), fixture.config(Some(&root)), |d: &Driver| {
        d.checked();
        d.open(SOUND);
        d.type_text("sound FIRST { notes: \"C4\" }\n");
        d.checked();
        d.send(Msg::Face(true));
        d.until("both", |s| s.pieces.as_ref().is_some_and(|p| p.len() == 2));
        // The clipboard is for the notes; undo is for both.
        d.send(Msg::Do(Cmd::SelectAll));
        d.send(Msg::Do(Cmd::Cut));
        d.checked();
        assert_eq!(d.state().pieces.unwrap(), ["A", "FIRST"]);
        for _ in 0..60 {
            d.send(Msg::Do(Cmd::Undo));
        }
        d.until("one", |s| s.pieces.as_deref() == Some(&["A".to_owned()]));
    });
}

#[test]
fn a_running_game_and_a_song_are_not_heard_at_once() {
    let fixture = Fixture::new("sound-game");
    let root = fixture.starter();
    std::fs::write(root.join(SOUND), "music A { track { notes: \"C4\" } }").unwrap();
    drive(Theme::light(), fixture.config(Some(&root)), |d: &Driver| {
        show(d, SOUND);
        d.send(Msg::Do(Cmd::Run));
        d.until("the game", |s| s.frames.is_some_and(|f| f > 5));
        d.send(Msg::Do(Cmd::Listen));
        plays_beyond(d, 10);
        let paused = d.state().frames;
        plays_beyond(d, 30);
        assert_eq!(d.state().frames, paused);
        d.send(Msg::Do(Cmd::Pause));
        assert_eq!(d.state().playing, None);
        d.until("the game again", move |s| s.frames > paused);
    });
}

#[test]
fn a_song_with_a_mistake_is_not_played() {
    let fixture = Fixture::new("sound-mistake");
    let root = fixture.starter();
    std::fs::write(root.join(SOUND), "music A { track { notes: \"C4 X9\" } }").unwrap();
    let (image, state) = drive(Theme::light(), fixture.config(Some(&root)), |d: &Driver| {
        show(d, SOUND);
        d.send(Msg::Do(Cmd::Listen));
        assert_eq!(d.state().playing, None);
    });
    assert_eq!(state.pieces.unwrap(), ["A"]);
    save(&image, "sound-mistake");
    // The problem is in the text, so that is what is shown for it.
    drive(Theme::light(), fixture.config(Some(&root)), |d: &Driver| {
        show(d, SOUND);
        d.send(Msg::Problem(0));
        assert_eq!(d.state().pieces, None);
    });
}

#[test]
fn code_has_no_sound_face() {
    let fixture = Fixture::new("sound-code");
    let root = fixture.starter();
    drive(Theme::light(), fixture.config(Some(&root)), |d: &Driver| {
        d.checked();
        d.open("src/main.rv");
        d.send(Msg::Do(Cmd::SwitchFace));
        d.send(Msg::Face(true));
        assert_eq!(d.state().pieces, None);
        d.open("src/sound.snd");
        d.send(Msg::Do(Cmd::SwitchFace));
        assert_eq!(d.state().pieces.unwrap(), ["TUNE", "CATCH"]);
    });
}

const PLUCK: &str = "// Mine.
instrument PLUCK {
    decay: 1, vibrato: 2, // a little
    fm {
        algorithm: 4, feedback: 3,
        operator { attack: 31, decay: 12, sustain: 4, level: 28, multiple: 2 }
        operator { attack: 31, decay: 10, sustain: 3, fade: SOFT, level: 6 }
        operator { attack: 31, decay: 14, sustain: 6, level: 36, multiple: 3 }
        operator { attack: 31, decay: 10, sustain: 3, fade: 9, level: 8, detune: 1 }
    }
}
";

pub fn with_sounds(name: &str, text: &str) -> (Fixture, PathBuf) {
    let fixture = Fixture::new(name);
    let root = fixture.starter();
    std::fs::write(root.join(SOUND), text).unwrap();
    // A number that the code works out.
    if text.contains("SOFT") {
        std::fs::write(root.join("src/soft.rv"), "let SOFT: i16 = 9;\n").unwrap();
    }
    (fixture, root)
}

pub fn edit(edits: Vec<Edit>, done: bool) -> Msg {
    Msg::Sound(SoundMsg::Edit {
        edits,
        done,
        note: None,
    })
}

pub fn saved(d: &Driver, root: &Path) -> String {
    d.send(Msg::Do(Cmd::Save));
    std::fs::read_to_string(root.join(SOUND)).unwrap()
}

#[test]
fn instruments_have_panels() {
    for (theme, name) in [
        (Theme::light as fn() -> Theme, "light"),
        (Theme::dark, "dark"),
    ] {
        let (fixture, root) = with_sounds("instrument-shot", PLUCK);
        let (image, state) = drive(theme(), fixture.config(Some(&root)), |d: &Driver| {
            show(d, SOUND);
        });
        assert_eq!(state.sound.unwrap(), "PLUCK");
        save(&image, &format!("instrument-fm-{name}"));
        let (image, state) = drive(theme(), fixture.config(Some(&root)), |d: &Driver| {
            show(d, SOUND);
            d.send(Msg::Sound(SoundMsg::Choose(1)));
        });
        assert_eq!(state.sound.unwrap(), "lead");
        save(&image, &format!("instrument-builtin-{name}"));
    }
}

/// The button at the right end of the panel, where `instrument-builtin-light` shows
/// it.
#[test]
fn the_button_of_the_panel_is_where_it_is_drawn() {
    let (fixture, root) = with_sounds("instrument-buttons", PLUCK);
    drive(
        Theme::light(),
        fixture.config(Some(&root)),
        move |d: &Driver| {
            show(d, SOUND);
            d.send(Msg::Sound(SoundMsg::Choose(1)));
            // A click on a number says how to change it, and nothing else.
            d.send(Msg::Sound(SoundMsg::Look(Look::Scroll(20))));
            d.stage.click(448, 461);
            assert!(!saved(d, &root).contains("LEAD"));
            // It has also scrolled up to the button.
            d.stage.click(676, 233);
            assert!(saved(d, &root).contains("instrument LEAD {"));
        },
    );
}

#[test]
fn a_dial_is_heard_while_it_is_dragged_and_written_once() {
    let (fixture, root) = with_sounds("instrument-dial", &PLUCK.replace('\n', "\r\n"));
    let original = std::fs::read_to_string(root.join(SOUND)).unwrap();
    drive(
        Theme::light(),
        fixture.config(Some(&root)),
        move |d: &Driver| {
            show(d, SOUND);
            let place = Place::of(Item::Instrument("PLUCK".into()));
            let decay = |number| vec![Edit::number(place.clone(), "decay", number)];
            for number in 2..9 {
                d.send(edit(decay(number), false));
            }
            plays_beyond(d, 5);
            assert_eq!(d.state().playing.unwrap().0, "PLUCK");
            assert!(d.state().tabs.iter().all(|(_, dirty)| !dirty));
            d.send(Msg::Sound(SoundMsg::Revert));
            assert_eq!(saved(d, &root), original);
            d.send(edit(decay(9), true));
            assert_eq!(
                saved(d, &root),
                original.replace("decay: 1, v", "decay: 9, v")
            );
            d.send(Msg::Do(Cmd::Undo));
            assert_eq!(saved(d, &root), original);
            // Nobody plays any more, so it ends by itself.
            d.until("the end", |s| s.playing.is_none());
            d.send(Msg::Sound(SoundMsg::Key(Some(40))));
            plays_beyond(d, 5);
            d.send(Msg::Sound(SoundMsg::Key(None)));
            d.send(Msg::Face(false));
            assert_eq!(d.state().playing, None);
        },
    );
}

#[test]
fn instruments_are_made_copied_and_deleted() {
    let (fixture, root) = with_sounds("instrument-new", "");
    drive(
        Theme::light(),
        fixture.config(Some(&root)),
        move |d: &Driver| {
            show(d, SOUND);
            let act = |action| d.send(Msg::Sound(SoundMsg::Do(action)));
            // The first one listed comes with the language.
            assert_eq!(d.state().sound.unwrap(), "lead");
            act(Action::Copy);
            assert_eq!(d.state().sound.unwrap(), "LEAD");
            act(Action::Copy);
            assert_eq!(d.state().sound.unwrap(), "LEAD_2");
            act(Action::NewInstrument);
            assert_eq!(d.state().sound.unwrap(), "INSTRUMENT");
            d.checked();
            assert_eq!(d.state().problems, [""; 0]);
            let text = saved(d, &root);
            assert!(text.contains("instrument INSTRUMENT {\n    fm {"), "{text}");
            act(Action::Delete);
            act(Action::NewPiece(Kind::Song));
            assert_eq!(d.state().pieces.unwrap(), ["SONG"]);
            act(Action::Delete);
            for _ in 0..9 {
                d.send(Msg::Do(Cmd::Undo));
            }
            assert_eq!(saved(d, &root), "");
        },
    );
}

const LIMITED: &str = "instrument HISS { note: \"C7\", fm { noise: true } }
music HIGH { track { notes: \"G8 A8 . .\" } }
music BUSY {
    speed: 4,
    track { notes: \"hat - . . | hat . crash -\" }
    track { notes: \"kick . . . | crash - - -\" }
}
music ONLY { track { notes: \"HISS C4 . .\" } }
";

#[test]
fn the_limits_of_the_machines_are_told() {
    let (fixture, root) = with_sounds("sound-limits", LIMITED);
    for (theme, name) in [(Theme::light(), "light"), (Theme::dark(), "dark")] {
        let (image, _) = drive(theme, fixture.config(Some(&root)), move |d: &Driver| {
            show(d, SOUND);
            let told = |row| {
                d.send(Msg::Sound(SoundMsg::Choose(row)));
                d.state().remark.unwrap()
            };
            assert!(told(0).contains("1 note above G#8"), "{}", told(0));
            assert_eq!(told(2), "Song, 1 track, 0:00");
            d.send(Msg::Sound(SoundMsg::Hear(Target::MegaDrive)));
            assert!(told(1).contains("notes at once for the one noise"));
            d.send(Msg::Sound(SoundMsg::Hear(Target::Snes)));
            assert!(told(1).contains("which get one pitch"), "{}", told(1));
            told(if name == "light" { 2 } else { 1 });
        });
        save(&image, &format!("sound-limits-{name}"));
    }
}

/// The scope, the levels and the balance, with a note that is held.
#[test]
fn an_instrument_is_compared_across_the_machines() {
    let (fixture, root) = with_sounds("sound-meters", LIMITED);
    for (theme, name) in [(Theme::light(), "light"), (Theme::dark(), "dark")] {
        let (image, _) = drive(theme, fixture.config(Some(&root)), |d: &Driver| {
            show(d, SOUND);
            d.send(Msg::Sound(SoundMsg::Choose(4)));
            d.send(Msg::Sound(SoundMsg::Key(Some(24))));
            plays_beyond(d, 60);
        });
        save(&image, &format!("sound-meters-{name}"));
    }
}
