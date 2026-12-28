//! The sounds of 3D projects: which voices play them, on which side they are and which
//! layers of a song.

use super::*;

const SOUNDS: &str = "
    sound HUM { instrument: lead, volume: 10, speed: 60, notes: \"C4\" }
    sound LOUD { instrument: lead, volume: 12, speed: 60, priority: 3, notes: \"C5\" }
    music TWO { speed: 60,
        track { instrument: bass, volume: 9, notes: \"C3\" }
        track { instrument: lead, volume: 8, layer: 1, notes: \"C4\" }
    }";

/// What a program of [`SOUNDS`] tells the hardware in some frames.
fn told(code: &str, frames: u32) -> Vec<(HalOp, Vec<i32>)> {
    let program = try_sounds(SOUNDS, code, Target::Pc3d).unwrap_or_else(|p| panic!("{p:#?}"));
    run(&program, frames, &[]).calls
}

/// The last thing said about each voice's sides.
fn sides(code: &str, frames: u32) -> Vec<[i32; 2]> {
    let mut sides = vec![[256; 2]; 16];
    for (op, args) in told(code, frames) {
        if op == HalOp::Sides {
            sides[args[0] as usize] = [args[1], args[2]];
        }
    }
    sides
}

/// The voices that begin a note, with its volume.
fn struck(code: &str, frames: u32) -> Vec<(i32, i32)> {
    let mut sounds = [false; 16];
    let mut strikes = Vec::new();
    for (op, args) in told(code, frames) {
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
fn a_song_and_eight_effects_have_voices_of_their_own() {
    let code = "on start { play_music(TWO); for n in 0..9 { play(HUM); } }";
    let strikes = struck(code, 3);
    let effects = strikes.iter().filter(|(voice, _)| *voice >= 8);
    assert_eq!(effects.count(), 8);
    assert_eq!(strikes[..2], [(0, 9), (1, 8)]);
}

#[test]
fn an_effect_makes_room_only_for_what_is_as_important() {
    let first = "let mut now: u16 = 0; system go { if now == 0 { for n in 0..8 { play(LOUD); } }";
    let late = |effect| format!("{first} if now == 3 {{ play({effect}); }} now += 1; }}");
    assert_eq!(struck(&late("HUM"), 8).len(), 8);
    // The one that has sounded for the longest makes room.
    assert_eq!(struck(&late("LOUD"), 8).len(), 9);
}

#[test]
fn an_effect_is_on_the_side_where_it_is() {
    let place = |at: &str| {
        let code = format!("on start {{ space.play(HUM, vec({at}), 10.0); }}");
        sides(&code, 2)[9]
    };
    assert_eq!(place("0.0, 0.0, 0.0"), [256; 2]);
    // Half as far as it is heard, it has a quarter of its level.
    assert_eq!(place("0.0, 0.0, 5.0"), [64; 2]);
    assert_eq!(place("5.0, 0.0, 0.0"), [8, 64]);
    assert_eq!(place("-5.0, 0.0, 0.0"), [64, 8]);
    assert_eq!(place("0.0, 0.0, -10.0"), [0; 2]);
    // From everywhere, and from nowhere.
    let all =
        "on start { space.play(HUM, vec(5.0, 0.0, 0.0), 10.0); for n in 0..8 { play(HUM); } }";
    assert!(sides(all, 2)[8..].iter().all(|sides| *sides == [256; 2]));
    let none = "on start { space.play(HUM, vec(1.0, 0.0, 0.0), 0.0); }";
    assert_eq!(struck(none, 3), []);
}

#[test]
fn the_camera_hears_from_where_it_looks() {
    let code = "on start { camera.yaw = 16384; space.play(HUM, vec(0.0, 0.0, 5.0), 10.0); }";
    let [left, right] = sides(code, 3)[9];
    let turned = "on start { camera.yaw = 49152; space.play(HUM, vec(0.0, 0.0, 5.0), 10.0); }";
    assert_eq!(sides(turned, 3)[9], [right, left]);
    assert_eq!([left, right], [64, 8]);
}

#[test]
fn an_effect_goes_where_somebody_does_and_stays_when_they_are_gone() {
    let code = |end: &str| {
        format!(
            "let mut who: Entity = none; let mut now: u16 = 0;
            on start {{
                who = spawn(Pos {{ at: vec(0.0, 0.0, 0.0) }});
                space.play_from(HUM, who, 10.0);
            }}
            system go {{
                now += 1;
                if now == 2 {{ who[Pos].at = vec(5.0, 0.0, 0.0); }}
                {end}
            }}"
        )
    };
    assert_eq!(sides(&code(""), 6)[9], [8, 64]);
    let gone = "if now == 4 { who.despawn(); }
        if now == 5 { spawn(Pos { at: vec(0.0, 0.0, 9.0) }); }";
    assert_eq!(sides(&code(gone), 9)[9], [8, 64]);
    // Somebody who gets their number at once does not take the sound along.
    let taken = "if now == 4 { who.despawn(); spawn(Pos { at: vec(0.0, 0.0, 9.0) }); }";
    assert_eq!(sides(&code(taken), 9)[9], [8, 64]);
    let nobody = "on start { space.play_from(HUM, none, 10.0); }";
    assert_eq!(struck(nobody, 3), []);
}

#[test]
fn a_layer_is_turned_down_and_goes_on() {
    let volumes = |code: &str| {
        let mut volumes = [0; 2];
        for (op, args) in told(&format!("on start {{ {code} }}"), 4) {
            if op == HalOp::Voice && args[0] < 2 {
                volumes[args[0] as usize] = args[3];
            }
        }
        volumes
    };
    let quieter = |steps: i32| steps << 4;
    assert_eq!(volumes("play_music(TWO);"), [9, 8]);
    let silent = [9, 8 | quieter(15)];
    assert_eq!(volumes("play_music(TWO); set_layer_volume(1, 0);"), silent);
    assert_eq!(volumes("set_layer_volume(1, 0); play_music(TWO);"), silent);
    let both = "set_music_volume(12); set_layer_volume(1, 10); play_music(TWO);";
    assert_eq!(volumes(both), [9 | quieter(3), 8 | quieter(8)]);
    let back = "play_music(TWO); set_layer_volume(1, 0); set_layer_volume(1, 15);";
    assert_eq!(volumes(back), [9, 8]);
}

#[test]
fn layers_are_for_tracks_of_3d_projects() {
    let found = |sounds: &str, target| {
        let problems = try_sounds(sounds, "", target).expect_err("it is wrong");
        problems[0].message.clone()
    };
    let song = "music A { speed: 9, track { instrument: lead, layer: 1, notes: \"C4\" } }";
    assert_eq!(found(song, Target::Pc), "only 3D projects have layers");
    let sound = "sound A { instrument: lead, layer: 1, notes: \"C4\" }";
    let message = "only a track of a song has a `layer`";
    assert_eq!(found(sound, Target::Pc3d), message);
    let flat = messages("fn f() { set_layer_volume(1, 0); }");
    assert_eq!(flat, ["a 2D project has no `set_layer_volume`"]);
}

#[test]
fn a_song_has_as_many_tracks_as_its_voices() {
    let track = "track { instrument: lead, notes: \"C4\" }";
    let song = |tracks| format!("music A {{ speed: 9, {} }}", track.repeat(tracks));
    for (target, most) in [(Target::Pc, 4), (Target::Pc3d, 8), (Target::Ps1, 8)] {
        assert!(try_sounds(&song(most), "", target).is_ok());
        assert!(try_sounds(&song(most + 1), "", target).is_err());
    }
}
