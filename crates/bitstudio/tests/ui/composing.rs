//! Making songs on the Sound face, and what concerns the whole project.

use crate::common::{Driver, drive, save};
use crate::sound::{SOUND, edit, plays_beyond, saved, show, with_sounds};
use bitstudio::ui::{Cmd, Msg};
use bitstudio_sound::text::{Edit, Item, Place};
use bitstudio_sound::{Action, Kind, Look, NoteAction, Question, SoundMsg, TrackAction};
use xui::Theme;
use xui::message::Key;

/// The button for step entry, in the picture `song-new`.
const ENTRY: (i32, i32) = (709, 303);

fn click(d: &Driver, (x, y): (i32, i32)) {
    d.stage.click(x, y);
}

/// A key of the computer in what has the keyboard: the notes of a song, once
/// its track was looked at.
fn play_key(d: &Driver, key: u8) {
    d.send(Msg::Sound(SoundMsg::Key(Some(key))));
    d.send(Msg::Sound(SoundMsg::Key(None)));
}

/// The least that can be done without a word of code: `BATTLE_SONG` has a tune, a
/// bass and drums with settings of their own.
#[test]
fn a_song_is_made_without_typing_code() {
    let (fixture, root) = with_sounds("song-new", "");
    let (image, state) = drive(
        Theme::light(),
        fixture.config(Some(&root)),
        move |d: &Driver| {
            show(d, SOUND);
            let act = |action| d.send(Msg::Sound(SoundMsg::Do(action)));
            let look = |look| d.send(Msg::Sound(SoundMsg::Look(look)));
            let song = || Place::of(Item::Piece("SONG".into()));
            act(Action::NewPiece(Kind::Song));
            d.send(edit(vec![Edit::number(song(), "speed", 5)], true));
            // The tune, entered with the piano, and then the same an octave
            // higher.
            click(d, ENTRY);
            for key in [33, 36, 40, 45] {
                play_key(d, key);
            }
            d.send(Msg::Do(Cmd::SelectAll));
            act(Action::Notes(NoteAction::Raise(12)));
            act(Action::Track(TrackAction::Add));
            let bass = song().block(1);
            // The row of a built-in instrument in the list for the track.
            look(Look::Instruments);
            act(Action::Play(12));
            look(Look::Instruments);
            d.send(edit(
                vec![
                    Edit::number(bass.clone(), "volume", 14),
                    Edit::number(bass, "decay", 2),
                ],
                true,
            ));
            play_key(d, 9);
            play_key(d, 9);
            act(Action::Track(TrackAction::Add));
            act(Action::Track(TrackAction::Left));
            look(Look::Mute(1));
            d.checked();
            assert_eq!(d.state().problems, [""; 0]);
            let text = saved(d, &root);
            let tracks: Vec<&str> = text.split("track {").collect();
            assert_eq!(tracks.len(), 4, "{text}");
            assert!(tracks[1].contains("\"A4 C5 E5 A5 . . . . | "), "{text}");
            assert!(tracks[2].contains("\". . . . . . . . | "), "{text}");
            assert!(tracks[3].contains("instrument: bass"), "{text}");
            assert!(tracks[3].contains("volume: 14, decay: 2"), "{text}");
            assert!(tracks[3].contains("\"A1 A1 . ."), "{text}");
            d.send(Msg::Sound(SoundMsg::PlayFrom(20)));
            plays_beyond(d, 30);
            assert_eq!(d.state().playing.unwrap().0, "SONG");
            look(Look::Solo(0));
            plays_beyond(d, 60);
            d.send(Msg::Sound(SoundMsg::PlayFrom(0)));
            assert_eq!(d.state().playing, None);
        },
    );
    assert_eq!(state.sound.unwrap(), "SONG");
    save(&image, "song-new");
}

#[test]
fn notes_and_calls_are_copied_as_text() {
    let text = "sound HIT { notes: \"C4 E4 . .\" }\nmusic TUNE { track { notes: \"C4\" } }\n";
    let (fixture, root) = with_sounds("sound-copy", text);
    let copied = fixture.clipboard.clone();
    drive(
        Theme::light(),
        fixture.config(Some(&root)),
        move |d: &Driver| {
            show(d, SOUND);
            // The list has the keyboard, so this is the call that plays the song.
            d.send(Msg::Do(Cmd::Copy));
            assert_eq!(*copied.borrow(), "play_music(TUNE);");
            d.send(Msg::Sound(SoundMsg::Choose(1)));
            d.send(Msg::Do(Cmd::Copy));
            assert_eq!(*copied.borrow(), "play(HIT);");
            // It is no notes, so nothing comes of it.
            d.send(Msg::Do(Cmd::Paste));
            assert_eq!(saved(d, &root), text);
            click(d, ENTRY);
            d.send(Msg::Do(Cmd::SelectAll));
            d.send(Msg::Do(Cmd::Cut));
            assert_eq!(*copied.borrow(), "C4 E4 . .");
            assert!(saved(d, &root).contains("\". . . .\""));
            "kick | snare".clone_into(&mut copied.borrow_mut());
            d.send(Msg::Do(Cmd::Paste));
            assert!(saved(d, &root).contains("\"kick snare . .\""));
        },
    );
}

/// A name in three files, of code and of sounds: the one that is shown, one that is open and one that
/// is not.
#[test]
fn a_new_name_is_used_in_the_whole_project() {
    let text = "// The bass.\ninstrument DEEP { fm { noise: true } }\n\
        sound HIT { instrument: DEEP, notes: \"C2\" }\n";
    let (fixture, root) = with_sounds("sound-rename", text);
    let song = "music M { track { instrument: DEEP, notes: \"C2\" } }\n";
    std::fs::write(root.join("src/a.snd"), song).unwrap();
    let play = "fn _blow() { play(HIT); }\nfn _other(HIT: i16) -> i16 { return HIT; }\n";
    std::fs::write(root.join("src/b.rv"), play).unwrap();
    drive(
        Theme::light(),
        fixture.config(Some(&root)),
        move |d: &Driver| {
            d.checked();
            d.open("src/a.snd");
            show(d, SOUND);
            let name = |row: usize, new: &str| {
                d.send(Msg::Sound(SoundMsg::Choose(row)));
                d.key(Key::F2, true);
                assert!(d.state().form.unwrap().starts_with("Rename "));
                d.send(Msg::FieldText(0, new.to_owned()));
                d.send(Msg::FormButton(0));
                d.state().form
            };
            for bad in ["M", "piano", "two words", "start", "7", ""] {
                assert!(name(1, bad).is_some(), "{bad}");
                d.send(Msg::FormButton(1));
            }
            assert_eq!(name(1, "LOW"), None);
            assert_eq!(d.state().sound.as_deref(), Some("LOW"));
            assert_eq!(name(0, "BLOW"), None);
            assert_eq!(d.state().current.as_deref(), Some(SOUND));
            assert_eq!(d.state().tabs.len(), 4, "{:?}", d.state().tabs);
            d.checked();
            assert_eq!(d.state().problems, [""; 0]);
            d.send(Msg::Do(Cmd::SaveAll));
            let read = |name: &str| std::fs::read_to_string(root.join(name)).unwrap();
            let expected = text.replace("DEEP", "LOW").replace("HIT", "BLOW");
            assert_eq!(read(SOUND), expected);
            assert_eq!(read("src/a.snd"), song.replace("DEEP", "LOW"));
            assert_eq!(read("src/b.rv"), play.replace("HIT", "BLOW"));
            // Each file has a step to undo.
            d.send(Msg::Do(Cmd::Undo));
            assert_eq!(saved(d, &root), text.replace("DEEP", "LOW"));
        },
    );
}

/// The version of a file for a machine that is not chosen has the same name.
#[test]
fn a_new_name_is_used_for_all_machines() {
    let text = "sound HIT { notes: \"C2\" }\n";
    let (fixture, root) = with_sounds("sound-rename-machines", text);
    let own = SOUND.replace(".snd", ".md.snd");
    std::fs::write(root.join(&own), text.replace("C2", "C3")).unwrap();
    std::fs::write(root.join("src/b.rv"), "fn _blow() { play(HIT); }\n").unwrap();
    drive(
        Theme::light(),
        fixture.config(Some(&root)),
        move |d: &Driver| {
            d.checked();
            show(d, &own);
            // Its sounds are those of another machine.
            d.checked();
            rename(d, 0, "BLOW");
            d.checked();
            assert_eq!(d.state().problems, [""; 0]);
            d.send(Msg::Do(Cmd::SaveAll));
            for name in [SOUND, &own, "src/b.rv"] {
                let now = std::fs::read_to_string(root.join(name)).unwrap();
                assert!(
                    now.contains("BLOW") && !now.contains("HIT"),
                    "{name}: {now}"
                );
            }
        },
    );
}

/// Opens the form for another name of what is in a row, and answers it.
fn rename(d: &Driver, row: usize, new: &str) {
    d.send(Msg::Sound(SoundMsg::Choose(row)));
    d.send(Msg::Sound(SoundMsg::Ask(Question::Name)));
    d.send(Msg::FieldText(0, new.to_owned()));
    d.send(Msg::FormButton(0));
}

const DEEP: &str = "// The bass.\n\n
instrument DEEP { note: \"C2\", fm { noise: true } }
sound HIT { instrument: DEEP, notes: \"C2 DEEP\" }
";

/// An editor's text has neither the line ends of Windows nor a byte order mark.
#[test]
fn a_new_name_goes_to_the_same_place_whatever_the_line_ends() {
    let here = DEEP.replace('\n', "\r\n");
    let (fixture, root) = with_sounds("sound-rename-crlf", &here);
    let song = "\u{feff}// A song.\r\n\r\nmusic M {\r\n    track { notes: \"C2 DEEP\" }\r\n}\r\n";
    for file in ["src/a.snd", "src/b.snd"] {
        let song = song.replace("M {", if file == "src/a.snd" { "M {" } else { "N {" });
        std::fs::write(root.join(file), song).unwrap();
    }
    drive(
        Theme::light(),
        fixture.config(Some(&root)),
        move |d: &Driver| {
            d.checked();
            d.open("src/a.snd");
            show(d, SOUND);
            rename(d, 1, "LOW");
            assert_eq!(d.state().form, None);
            assert_eq!(d.state().sound.as_deref(), Some("LOW"));
            d.checked();
            assert_eq!(d.state().problems, [""; 0]);
            d.send(Msg::Do(Cmd::SaveAll));
            let read = |name: &str| std::fs::read_to_string(root.join(name)).unwrap();
            assert_eq!(read(SOUND), here.replace("DEEP", "LOW"));
            let song = song.replace("DEEP", "LOW");
            assert_eq!(read("src/a.snd"), song);
            assert_eq!(read("src/b.snd"), song.replace("M {", "N {"));
        },
    );
}

#[test]
fn a_name_is_changed_everywhere_or_nowhere() {
    let (fixture, root) = with_sounds("sound-rename-large", DEEP);
    // Before and after the file that is shown.
    let song =
        |name: &str| format!("music {name} {{ track {{ instrument: DEEP, notes: \"C2\" }} }}\n");
    std::fs::write(root.join("src/a.snd"), song("A")).unwrap();
    let large = song("Z") + &"// Too large for an editor.\n".repeat(90_000);
    std::fs::write(root.join("src/z.snd"), &large).unwrap();
    drive(
        Theme::light(),
        fixture.config(Some(&root)),
        move |d: &Driver| {
            show(d, SOUND);
            rename(d, 1, "LOW");
            assert!(d.state().form.unwrap().starts_with("Rename "));
            d.send(Msg::FormButton(1));
            // The first file was opened, so it was the large one that failed.
            let opened = |(name, _): &(String, bool)| name == "src/a.snd";
            assert!(d.state().tabs.iter().any(opened), "{:?}", d.state().tabs);
            assert_eq!(d.state().current.as_deref(), Some(SOUND));
            assert_eq!(d.state().sound.as_deref(), Some("DEEP"));
            assert!(d.state().tabs.iter().all(|(_, dirty)| !dirty));
            d.checked();
            assert_eq!(d.state().problems, [""; 0]);
        },
    );
}

/// The Sound face shows what another program wrote as soon as it is taken up.
#[test]
fn an_edit_is_made_to_the_notes_that_were_read_again() {
    let text = "music OLD { track { notes: \"C4 D4\" } }\n";
    let (fixture, root) = with_sounds("sound-reload", text);
    drive(
        Theme::light(),
        fixture.config(Some(&root)),
        move |d: &Driver| {
            show(d, SOUND);
            let new = "music OLD { track { notes: \"C3 E3 G3\" } }\nsound MORE { notes: \"C4\" }\n";
            std::fs::write(root.join(SOUND), new).unwrap();
            assert_eq!(saved(d, &root), new);
            assert_eq!(d.state().pieces.unwrap(), ["OLD", "MORE"]);
            let raise = SoundMsg::Do(Action::Notes(NoteAction::Raise(1)));
            d.send(Msg::Sound(raise));
            assert_eq!(saved(d, &root), new.replace("C3 E3", "C#3 E3"));
        },
    );
}

#[test]
fn bars_are_laid_out_again_when_asked() {
    let text = "music M {\n    track { notes: \"C4 D4 E4 | F4 G4 . - . hat\" } // Mine\n}\n";
    let (fixture, root) = with_sounds("sound-bars", text);
    let (image, _) = drive(
        Theme::light(),
        fixture.config(Some(&root)),
        move |d: &Driver| {
            show(d, SOUND);
            let ask = |bar: &str, bars: &str| {
                d.send(Msg::Sound(SoundMsg::Ask(Question::Bars)));
                d.send(Msg::FieldText(0, bar.to_owned()));
                d.send(Msg::FieldText(1, bars.to_owned()));
                d.send(Msg::FormButton(0));
            };
            ask("2", "2");
            let new = "\"C4 D4 | E4 F4 |\n        G4 . | - . |\n        hat\"";
            assert_eq!(
                saved(d, &root),
                text.replace("\"C4 D4 E4 | F4 G4 . - . hat\"", new)
            );
            d.checked();
            assert_eq!(d.state().problems, [""; 0]);
            ask("0", "x");
            assert!(d.state().form.is_some());
        },
    );
    save(&image, "sound-bars");
}

/// Everything on the Sound face, without the mouse and without a menu.
#[test]
fn a_song_is_made_with_the_keyboard_alone() {
    let (fixture, root) = with_sounds("sound-keys", "");
    let (image, _) = drive(
        Theme::light(),
        fixture.config(Some(&root)),
        move |d: &Driver| {
            d.checked();
            d.open(SOUND);
            d.key(Key::F6, true);
            let press = |keys: &[Key]| {
                for key in keys {
                    d.key(*key, true);
                    d.key(*key, false);
                }
            };
            let focus = || d.stage.ui().focus_holder().unwrap();
            // From the list back to the tools above it, whose first is "New song".
            let list = focus();
            d.shortcut(Key::TAB, false, true);
            press(&[Key::LEFT, Key::RETURN]);
            assert_eq!(d.state().sound.as_deref(), Some("SONG"));
            // On to the pencil after three buttons, then to the notes.
            let mut stops = vec![focus()];
            loop {
                press(&[Key::TAB]);
                if stops.contains(&focus()) {
                    break;
                }
                stops.push(focus());
            }
            assert!(stops.contains(&list));
            // The list is followed by three machines, the tracks, two rows of
            // settings, two of tools, the notes and the piano.
            let at = stops.iter().position(|stop| *stop == list).unwrap();
            let go = |stop: usize| {
                while focus() != stops[(at + stop) % stops.len()] {
                    press(&[Key::TAB]);
                }
            };
            // The song's tempo.
            go(5);
            d.type_text("5\n");
            // Step entry.
            go(8);
            press(&[Key::RIGHT, Key::RIGHT, Key::RIGHT, Key::RETURN]);
            press(&[Key::Q, Key::W, Key::E]);
            // Another track: a copy of this one.
            go(7);
            press(&[Key::RIGHT, Key::RETURN]);
            let text = saved(d, &root);
            assert!(text.contains("speed: 5"), "{text}");
            assert_eq!(text.matches("\"C4 D4 E4 . ").count(), 2, "{text}");
            // An instrument: another algorithm, further down.
            go(stops.len() - 1);
            press(&[
                Key::LEFT,
                Key::LEFT,
                Key::LEFT,
                Key::LEFT,
                Key::LEFT,
                Key::LEFT,
            ]);
            press(&[Key::RIGHT, Key::RIGHT, Key::RETURN]);
            assert_eq!(d.state().sound.as_deref(), Some("INSTRUMENT"));
            go(3);
            // The pictures of the algorithms are the only row of their height.
            for _ in 0..20 {
                if d.stage.ui().bounds(focus()).height() != 58 {
                    press(&[Key::TAB]);
                }
            }
            press(&[Key::RIGHT]);
            let text = saved(d, &root);
            assert!(text.contains("algorithm: 5"), "{text}");
        },
    );
    save(&image, "sound-keys");
}

#[test]
fn the_forms_of_the_sound_face() {
    let song = "music THEME { track { notes: \"C4 D4\" } }\n";
    for (theme, name) in [
        (Theme::light as fn() -> Theme, "light"),
        (Theme::dark, "dark"),
    ] {
        for (question, form) in [(Question::Name, "rename"), (Question::Bars, "bars")] {
            let (fixture, root) = with_sounds("sound-forms", song);
            let config = fixture.config(Some(&root));
            let (image, state) = drive(theme(), config, move |d: &Driver| {
                show(d, SOUND);
                d.send(Msg::Sound(SoundMsg::Ask(question)));
            });
            assert!(state.form.is_some());
            save(&image, &format!("sound-form-{form}-{name}"));
        }
    }
}
