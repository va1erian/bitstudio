//! Previewing a WAV file.

use crate::common::{Driver, Fixture, drive, save};
use bitstudio::ui::{Cmd, Msg};
use bitstudio_sound::WaveMsg;
use rivet_sample::Wave;
use std::path::Path;
use xui::Theme;
use xui::message::Key;

/// A tone that swells and fades, for `seconds`, repeating from its middle.
fn tone(seconds: f32) -> Vec<u8> {
    let rate = 8000;
    let count = (seconds * rate as f32) as usize;
    let sample = |i: usize| {
        let part = i as f32 / count as f32;
        let loud = (part * std::f32::consts::PI).sin();
        ((i as f32 * 0.35).sin() * loud * 30_000.0) as i16
    };
    let wave = Wave {
        rate,
        samples: (0..count).map(sample).collect(),
        root: Some(60 * 16),
        repeat: Some(count / 2),
    };
    wave.to_bytes()
}

fn project(fixture: &Fixture, seconds: f32) -> std::path::PathBuf {
    let root = fixture.starter();
    std::fs::create_dir_all(root.join("sfx")).unwrap();
    std::fs::write(root.join("sfx/tone.wav"), tone(seconds)).unwrap();
    std::fs::write(root.join("sfx/broken.wav"), "not a sound").unwrap();
    root
}

/// The number of the first tab that was opened after the project's source.
const FIRST: u64 = 1;

#[test]
fn a_wav_file_is_previewed_in_one_tab_and_a_broken_one_is_reported() {
    let fixture = Fixture::new("wave-open");
    let root = project(&fixture, 1.0);
    let (image, state) = drive(Theme::light(), fixture.config(Some(&root)), |d: &Driver| {
        d.checked();
        d.open("sfx/broken.wav");
        assert_eq!(d.state().form.as_deref(), Some("Cannot open the file"));
        d.send(Msg::FormButton(0));
        assert_eq!(d.state().tabs.len(), 1, "only the source");
        d.open("sfx/tone.wav");
        d.open("sfx/tone.wav");
        assert_eq!(d.state().tabs.len(), 2);
    });
    assert_eq!(state.current.as_deref(), Some("sfx/tone.wav"));
    assert_eq!(state.tabs[1], ("sfx/tone.wav".to_owned(), false));
    save(&image, "wave");
}

#[test]
fn it_plays_until_it_is_stopped_or_its_tab_is_left() {
    let fixture = Fixture::new("wave-play");
    let root = project(&fixture, 30.0);
    let (image, _) = drive(Theme::dark(), fixture.config(Some(&root)), |d: &Driver| {
        d.checked();
        d.open("sfx/tone.wav");
        let playing = || d.state().recording.map(|(name, _)| name);
        d.send(Msg::Wave(FIRST, WaveMsg::Toggle));
        assert_eq!(playing().as_deref(), Some("sfx/tone.wav"));
        assert!(d.state().status.contains("Sound is turned off"));
        d.send(Msg::Wave(FIRST, WaveMsg::Toggle));
        assert_eq!(playing(), None);
        // The keyboard is on the picture.
        d.key(Key::SPACE, true);
        assert!(playing().is_some(), "space plays");
        d.send(Msg::Wave(FIRST, WaveMsg::From(80_000)));
        d.until("the playhead", |s| {
            s.recording.as_ref().is_some_and(|(_, at)| *at > 84_000)
        });
        d.open("src/main.rv");
        assert_eq!(playing(), None, "another tab is in sight");
        d.open("sfx/tone.wav");
        d.send(Msg::Wave(FIRST, WaveMsg::From(100_000)));
        d.until("the playhead", |s| {
            s.recording.as_ref().is_some_and(|(_, at)| *at > 102_000)
        });
    });
    save(&image, "wave-playing");
}

#[test]
fn it_ends_by_itself_and_its_tab_follows_a_new_name() {
    let fixture = Fixture::new("wave-end");
    let root = project(&fixture, 0.2);
    let moved = root.join("sfx/beep.wav");
    drive(Theme::light(), fixture.config(Some(&root)), |d: &Driver| {
        d.checked();
        d.open("sfx/tone.wav");
        d.send(Msg::Wave(FIRST, WaveMsg::Toggle));
        d.until("the end", |s| s.recording.is_none());
        d.send(Msg::Do(Cmd::Rename));
        d.send(Msg::FieldText(0, "sfx/beep.wav".into()));
        d.send(Msg::FormButton(0));
        assert_eq!(d.state().current.as_deref(), Some("sfx/beep.wav"));
    });
    assert!(Path::new(&moved).is_file());
}
