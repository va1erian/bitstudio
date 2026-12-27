//! Which effect makes room for which, and what turning music or effects down does to
//! what the machine is told.

use super::*;

/// With this, a Mega Drive keeps one FM voice for effects.
const RECORDING: &str = "instrument TONE { sample { file: \"tone.wav\" } }
    sound KEEP { instrument: TONE, notes: \"C4\" }";

const SOUNDS: &str = "
    sound LOW { instrument: lead, volume: 3, speed: 60, priority: 0, notes: \"C3\" }
    sound MIDDLE { instrument: lead, volume: 4, speed: 60, notes: \"C4\" }
    sound ALSO { instrument: lead, volume: 5, speed: 60, priority: 1, notes: \"C5\" }
    sound HIGH { instrument: lead, volume: 6, speed: 60, priority: 3, notes: \"C6\" }";

/// The volumes of the effects that are struck, by voice, when `first` is played and
/// then `then`, a frame later each.
fn struck(effects: &[&str], sampled: bool, target: Target) -> Vec<(i32, i32)> {
    let mut code = String::from("let mut now: u16 = 0; system go {\n");
    for (frame, effect) in effects.iter().enumerate() {
        code += &format!("if now == {frame} {{ play({effect}); }}\n");
    }
    code += "now += 1; }";
    let sounds = match sampled {
        true => format!("{RECORDING}{SOUNDS}"),
        false => SOUNDS.into(),
    };
    let program = try_sounds(&sounds, &code, target).unwrap_or_else(|p| panic!("{p:#?}"));
    // A strike is the first volume above 0; a note that swings is told of again.
    let mut sounds = [false; 6];
    let mut strikes = Vec::new();
    for (op, args) in run(&program, 20, &[]).calls {
        if op == HalOp::Voice {
            let voice = args[0] as usize;
            if args[3] > 0 && !sounds[voice] {
                strikes.push((args[0], args[3]));
            }
            sounds[voice] = args[3] > 0;
        }
    }
    strikes
}

#[test]
fn the_only_voice_is_kept_from_a_lower_effect() {
    let only = |effects: &[&str]| struck(effects, true, Target::MegaDrive);
    assert_eq!(only(&["MIDDLE", "LOW"]), [(4, 4)]);
    assert_eq!(only(&["MIDDLE", "ALSO"]), [(4, 4), (4, 5)]);
    assert_eq!(only(&["MIDDLE", "HIGH"]), [(4, 4), (4, 6)]);
    assert_eq!(only(&["HIGH", "MIDDLE", "LOW"]), [(4, 6)]);
    assert_eq!(only(&["LOW", "LOW"]), [(4, 3), (4, 3)]);
}

#[test]
fn an_effect_takes_the_voice_of_the_lowest() {
    for target in [Target::Pc, Target::MegaDrive] {
        let two = |effects: &[&str]| struck(effects, false, target);
        // Free voices first, 5 then 4, and among equals the one before the last.
        assert_eq!(two(&["MIDDLE", "ALSO", "MIDDLE"]), [(5, 4), (4, 5), (5, 4)]);
        assert_eq!(two(&["LOW", "HIGH", "MIDDLE"]), [(5, 3), (4, 6), (5, 4)]);
        assert_eq!(two(&["HIGH", "LOW", "MIDDLE"]), [(5, 6), (4, 3), (4, 4)]);
        assert_eq!(two(&["HIGH", "HIGH", "MIDDLE", "LOW"]), [(5, 6), (4, 6)]);
    }
}

#[test]
fn a_priority_is_of_a_sound_and_from_0_to_3() {
    for (sounds, message) in [
        ("sound S { priority: 4, notes: \"C4\" }", "from 0 to 3"),
        (
            "music M { track { priority: 1, notes: \"C4\" } }",
            "only a `sound` has a `priority`",
        ),
        (
            "music M { priority: 1, track { notes: \"C4\" } }",
            "a song has only `speed` and its tracks",
        ),
    ] {
        let found = sound_messages(sounds, "").join("\n");
        assert!(found.contains(message), "`{message}` is not in `{found}`");
    }
}

/// The voices a program is told of, by frames.
#[derive(Default)]
struct Frames {
    frames: Vec<Vec<Vec<i32>>>,
}

impl Hal for Frames {
    fn call(&mut self, op: HalOp, args: &[i32]) -> Option<i32> {
        match op {
            HalOp::EndFrame if self.frames.len() == 60 => return None,
            HalOp::EndFrame => self.frames.push(Vec::new()),
            HalOp::Voice => self.frames.last_mut().expect("a frame").push(args.to_vec()),
            _ => {}
        }
        Some(0)
    }
}

/// What a program that does `start` tells the voices in each frame.
fn told(start: &str) -> Vec<Vec<Vec<i32>>> {
    let sounds = "sound E { volume: 9, speed: 3, decay: 1, notes: \"C5 - - . D5\" }
        music M { speed: 4, track { volume: 10, decay: 2, vibrato: 9, notes: \"C3 - - E3 . G3\" } }";
    let code = format!("on start {{ {start} play_music(M); play(E); }}");
    let program = try_sounds(sounds, &code, Target::Pc).unwrap_or_else(|p| panic!("{p:#?}"));
    let mut interp = Interp::new(
        &program,
        Frames {
            frames: vec![Vec::new()],
        },
    );
    interp.call(program.entry, &[]);
    interp.hal.frames
}

#[test]
fn turning_down_only_marks_the_volume() {
    let as_written = told("");
    assert_eq!(
        told("set_music_volume(15); set_effect_volume(200);"),
        as_written
    );
    for (start, music, effects) in [
        ("set_music_volume(10);", 5, 0),
        ("set_effect_volume(8);", 0, 7),
        ("set_music_volume(0); set_effect_volume(0);", 15, 15),
    ] {
        // The same calls in the same frames: no note ends sooner or later, however
        // quiet, and none is struck again.
        let mut expected = as_written.clone();
        for call in expected.iter_mut().flatten() {
            let quieter = if call[0] < 4 { music } else { effects };
            if call[3] != 0 {
                call[3] |= quieter << 4;
            }
        }
        assert_eq!(told(start), expected, "{start}");
    }
}
