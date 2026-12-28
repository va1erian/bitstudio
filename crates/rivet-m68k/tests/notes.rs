//! A program with 40 KB of notes plays the right ones: every note struck on the
//! 68000 is compared with what the sound file says.

mod common;

use common::Machine;
use rivet_compiler::{Files, Font, Options, Source, compile};
use rivet_mir::{Program, Target};

/// Songs of four tracks of 1024 steps: 20480 steps, 40 KB at two bytes a step.
const SONGS: usize = 5;
const STEPS: usize = 1024;
/// What the drum of the songs' last tracks is struck at.
const THUD: &str = "D2";

struct NoFiles;

impl Files for NoFiles {
    fn read(&self, path: &str) -> Result<Vec<u8>, String> {
        Err(format!("no file {path}"))
    }
}

/// The name of a MIDI note.
fn name(midi: usize) -> String {
    const NAMES: [&str; 12] = [
        "C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B",
    ];
    format!("{}{}", NAMES[midi % 12], midi / 12 - 1)
}

/// The note of a step; the last track strikes the drum now and then.
fn word(song: usize, track: usize, step: usize) -> String {
    if track == 3 && step % 16 == 15 {
        return "THUD".into();
    }
    name(36 + (song * 7 + track * 3 + step) % 48)
}

fn pitch(word: &str) -> i32 {
    let word = if word == "THUD" { THUD } else { word };
    i32::from(rivet_compiler::pitch(word).expect("a note"))
}

/// An effect of a few notes, one of which a slide moves.
fn effect(of: &str, notes: &str) -> String {
    format!(
        "sound {of} {{ instrument: bell, volume: 12, speed: 9, slide: 2, notes: \"{notes}\" }}\n"
    )
}

/// The effects are at both ends of the table, far from the song at the other.
fn sounds() -> String {
    let mut text = format!("instrument THUD {{ note: \"{THUD}\", fm {{ noise: true }} }}\n");
    text += &effect("EARLY", "C6 E6 G6");
    for song in 0..SONGS {
        text += &format!("music SONG{song} {{ speed: 1,\n");
        for track in 0..4 {
            let words: Vec<String> = (0..STEPS).map(|step| word(song, track, step)).collect();
            text += &format!("track {{ notes: \"{}\" }}\n", words.join(" "));
        }
        text += "}\n";
    }
    text + &effect("LATE", "A3 F3 D3")
}

fn program(sounds: &str, code: &str) -> Program {
    let source = |name: &str, text: &str| Source {
        name: name.into(),
        text: text.into(),
    };
    let sources = [source("main.rv", code), source("sound.snd", sounds)];
    let options = Options {
        target: Target::MegaDrive,
        title: "TEST".into(),
        entities: 1,
        font: Font::default(),
        canvas: None,
        rate: Default::default(),
        pack_pictures: false,
    };
    compile(&sources, &NoFiles, &options).unwrap_or_else(|problems| panic!("{problems:#?}"))
}

/// The pitches struck on each voice in so many ticks of the sequencer, once
/// `on start` has run.
fn strikes(program: &Program, ticks: usize) -> [Vec<i32>; 6] {
    let rom = rivet_m68k::build(program).unwrap_or_else(|e| panic!("{e}"));
    let tick = program.funcs.iter().position(|f| f.name == "__sound_tick");
    let tick = format!("fn{}", tick.expect("the sequencer"));
    let (voice, args) = (rom.symbols["hal_voice"], rom.symbols["rt_args"]);
    let mut machine = Machine::new(&rom);
    machine.bus.io = true;
    machine.call("sound_init");
    machine.call("game_init");
    machine.call_until("game_entry", Some("hal_end_frame"));
    let mut struck: [Vec<i32>; 6] = Default::default();
    let mut on = [false; 6];
    for _ in 0..ticks {
        machine.run(&tick, |pc, bus| {
            if pc == voice {
                let arg = |i: u32| bus.read(args + 2 * i, 2) as usize;
                let (number, sounding) = (arg(0), arg(3) > 0);
                if sounding && !on[number] {
                    struck[number].push(arg(2) as i32);
                }
                on[number] = sounding;
            }
            true
        });
    }
    struck
}

#[test]
fn the_first_and_the_last_of_40_kb_of_songs_play_their_notes() {
    let sounds = sounds();
    // Past the end, so that the songs begin again.
    let ticks = STEPS + 100;
    for (song, effect, notes) in [
        (0, "LATE", ["A3", "F3", "D3"]),
        (SONGS - 1, "EARLY", ["C6", "E6", "G6"]),
    ] {
        let code = format!("on start {{ play_music(SONG{song}); play({effect}); }}");
        let struck = strikes(&program(&sounds, &code), ticks);
        for (track, heard) in struck[..4].iter().enumerate() {
            let wanted: Vec<i32> = (0..ticks)
                .map(|tick| pitch(&word(song, track, tick % STEPS)))
                .collect();
            assert!(*heard == wanted, "track {track} of song {song}");
        }
        // Effects take voice 5 first.
        let effects: Vec<i32> = struck[4].iter().chain(&struck[5]).copied().collect();
        assert_eq!(effects, notes.map(pitch), "{effect} over song {song}");
    }
}

/// A track's drums are found before it, however many of them it names.
#[test]
fn a_track_names_up_to_128_drums() {
    let mut sounds = String::new();
    let mut notes = Vec::new();
    for drum in 0..128 {
        let note = name(24 + drum % 90);
        sounds += &format!("instrument K{drum} {{ note: \"{note}\", fm {{ noise: true }} }}\n");
        notes.push(format!("K{drum}"));
    }
    notes.push("K127 K0 A4".into());
    sounds += &format!(
        "music DRUMS {{ speed: 1, track {{ notes: \"{}\" }} }}",
        notes.join(" ")
    );
    let code = "on start { play_music(DRUMS); }";
    let struck = strikes(&program(&sounds, code), 131);
    let mut wanted: Vec<i32> = (0..128).map(|drum| pitch(&name(24 + drum % 90))).collect();
    wanted.extend([wanted[127], wanted[0], pitch("A4")]);
    assert_eq!(struck[0], wanted);
}
