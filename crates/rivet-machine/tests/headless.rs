//! Headless runs against a fake machine.

use rivet_machine::headless::{Options, Screenshot, run};
use rivet_machine::script::Script;
use rivet_machine::{Button, Machine, MachineError, Pad, picture_png};
use std::path::PathBuf;

/// Paints its single row with player one's buttons, logs presses and fails on
/// Start.
#[derive(Default)]
struct Fake {
    picture: [u8; 8],
    log: Vec<String>,
    frames: u32,
    audio: Vec<[f32; 2]>,
}

impl Machine for Fake {
    fn size(&self) -> (u32, u32) {
        (2, 1)
    }

    fn step(&mut self, pads: [Pad; 2]) -> Result<(), MachineError> {
        if pads[0].held(Button::Start) {
            return Err(MachineError("boom".into()));
        }
        if pads[0].held(Button::A) {
            self.log.push(format!("a at {}", self.frames));
        }
        self.picture = [pads[0].0 as u8, 0, 0, 255, pads[1].0 as u8, 0, 0, 255];
        self.audio.extend([[0.5, -0.5]; 3]);
        self.frames += 1;
        Ok(())
    }

    fn picture(&self) -> &[u8] {
        &self.picture
    }

    fn take_audio(&mut self, out: &mut Vec<[f32; 2]>) {
        out.append(&mut self.audio);
    }

    fn take_log(&mut self) -> Vec<String> {
        std::mem::take(&mut self.log)
    }

    fn reset(&mut self) {
        *self = Fake::default();
    }
}

/// A file of this test process in the temporary directory.
fn scratch(name: &str) -> PathBuf {
    std::env::temp_dir().join(format!("rivet-headless-{}-{name}", std::process::id()))
}

#[test]
fn script_drives_screenshots_sound_and_log() {
    let (shot, wav) = (scratch("shot.png"), scratch("sound.wav"));
    let options = Options {
        frames: 4,
        script: Script::parse("1 1 a\n2 1 none\n2 2 up").unwrap(),
        screenshots: vec![Screenshot {
            frame: 1,
            path: shot.clone(),
        }],
        wav: Some(wav.clone()),
    };
    let mut machine = Fake::default();
    let report = run(&mut machine, &options).unwrap();
    assert_eq!(report.frames, 4);
    assert_eq!(report.log, ["a at 1"]);
    assert_eq!(report.audio_samples, 12);
    assert_eq!(std::fs::read(&wav).unwrap().len(), 44 + 12 * 4);

    let mut at_frame_1 = Fake::default();
    at_frame_1
        .step([Pad(Button::A as u16), Pad::default()])
        .unwrap();
    assert_eq!(
        std::fs::read(&shot).unwrap(),
        picture_png(&at_frame_1).unwrap()
    );
    std::fs::remove_file(shot).unwrap();
    std::fs::remove_file(wav).unwrap();
}

#[test]
fn a_failing_frame_is_named_and_keeps_the_log() {
    let options = Options {
        frames: 5,
        script: Script::parse("0 1 a\n2 1 start").unwrap(),
        ..Options::default()
    };
    let mut machine = Fake::default();
    let error = run(&mut machine, &options).unwrap_err();
    assert_eq!(error.0, "frame 2: boom");
    assert_eq!(machine.take_log().len(), 2);
}

#[test]
fn impossible_requests_are_errors() {
    let late = Options {
        frames: 2,
        screenshots: vec![Screenshot {
            frame: 2,
            path: scratch("never.png"),
        }],
        ..Options::default()
    };
    assert!(run(&mut Fake::default(), &late).is_err());

    let nowhere = Options {
        frames: 1,
        wav: Some(scratch("no-such-directory").join("sound.wav")),
        ..Options::default()
    };
    assert!(run(&mut Fake::default(), &nowhere).is_err());
}
