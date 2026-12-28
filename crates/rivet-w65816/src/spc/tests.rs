//! The driver on the emulated sound processor, beside the library's sequencer: both
//! play the same program, and after every tick all voices have to be alike.

use std::fmt::Write as _;

use rivet_compiler::{Files, Font, Options, Source, compile};
use rivet_mir::assets::Assets;
use rivet_mir::interp::{Hal, Interp};
use rivet_mir::{HalOp, Program, Target};
use spc700_emu::Spc700;
use spc700_emu::traits::BusInterface;

use super::{DIRECTORY, DRIVER_AT, END, Image, KIND_EFFECT, KIND_SONG, KIND_VOLUME, build};
use rivet_record::UNCHANGED;

use crate::samples::Zones;

mod mixing;

struct NoFiles;

impl Files for NoFiles {
    fn read(&self, path: &str) -> Result<Vec<u8>, String> {
        Err(format!("no file {path}"))
    }
}

fn program(sounds: &str, code: &str, target: Target) -> Program {
    let source = |name: &str, text: &str| Source {
        name: name.into(),
        text: text.into(),
    };
    let sources = [source("main.rv", code), source("sound.snd", sounds)];
    let options = Options {
        target,
        title: "TEST".into(),
        entities: 1,
        font: Font::default(),
        canvas: None,
        rate: Default::default(),
        pack_pictures: false,
    };
    compile(&sources, &NoFiles, &options).unwrap_or_else(|problems| panic!("{problems:#?}"))
}

/// What a program has its machine play, by frames.
struct Recorder {
    frames: usize,
    calls: Vec<Vec<(HalOp, Vec<i32>)>>,
}

impl Hal for Recorder {
    fn call(&mut self, op: HalOp, args: &[i32]) -> Option<i32> {
        match op {
            HalOp::EndFrame if self.calls.len() == self.frames => return None,
            HalOp::EndFrame => self.calls.push(Vec::new()),
            HalOp::Voice | HalOp::Effect | HalOp::Song | HalOp::Volume => {
                let frame = self.calls.last_mut().expect("there is a first frame");
                frame.push((op, args.to_vec()));
            }
            _ => {}
        }
        Some(1)
    }
}

fn record(program: &Program, frames: usize) -> Vec<Vec<(HalOp, Vec<i32>)>> {
    let calls = vec![Vec::new()];
    let mut interp = Interp::new(program, Recorder { frames, calls });
    interp.call(program.entry, &[]);
    interp.hal.calls
}

/// The memory of the sound processor, and what the DSP was told.
struct Bus {
    ram: Vec<u8>,
    ports: [u8; 4],
    echo: [u8; 4],
    /// What the timer has counted since it was read.
    counted: u8,
    /// How often it was read.
    polls: u32,
    dsp_at: u8,
    dsp: [u8; 128],
    /// The voices struck since this was cleared.
    keys: u8,
}

impl BusInterface for Bus {
    fn read(&mut self, address: u16) -> u8 {
        match address {
            0xF2 => self.dsp_at,
            0xF3 => self.dsp[usize::from(self.dsp_at)],
            0xF4..=0xF7 => self.ports[usize::from(address - 0xF4)],
            0xFF => {
                self.polls += 1;
                std::mem::take(&mut self.counted)
            }
            // The processor reads a place before it writes there.
            0xF1 | 0xFC => 0,
            0xF0..=0xFE => panic!("read of ${address:02X}"),
            _ => self.ram[usize::from(address)],
        }
    }

    fn write(&mut self, address: u16, value: u8) {
        match address {
            0xF2 => self.dsp_at = value,
            0xF3 => {
                assert!(self.dsp_at < 128, "a DSP register ${:02X}", self.dsp_at);
                self.dsp[usize::from(self.dsp_at)] = value;
                if self.dsp_at == 0x4C {
                    self.keys |= value;
                }
            }
            0xF4..=0xF7 => self.echo[usize::from(address - 0xF4)] = value,
            0xF1 | 0xFC => {}
            0xF0..=0xFF => panic!("write of ${address:02X}"),
            0x0200.. => panic!("write of ${address:04X}, which is not a variable"),
            _ => self.ram[usize::from(address)] = value,
        }
    }

    fn idle(&mut self) {}
}

struct Driver {
    cpu: Spc700,
    bus: Bus,
    turn: u8,
}

impl Driver {
    fn start(image: &Image) -> Driver {
        // What was there before does not matter.
        let mut ram = vec![0xA5; 0x1_0000];
        let from = usize::from(DIRECTORY);
        ram[from..from + image.bytes.len()].copy_from_slice(&image.bytes);
        let mut cpu = Spc700::new();
        let mut registers = cpu.registers().clone();
        registers.pc = DRIVER_AT;
        cpu.set_registers(registers);
        let bus = Bus {
            ram,
            ports: [0; 4],
            echo: [0; 4],
            counted: 0,
            polls: 0,
            dsp_at: 0,
            dsp: [0; 128],
            keys: 0,
        };
        let mut driver = Driver { cpu, bus, turn: 0 };
        driver.settle();
        assert_eq!(driver.bus.echo[..2], [0, 0x5A]);
        driver
    }

    /// Runs until the driver waits, and returns the cycles that took.
    fn settle(&mut self) -> u32 {
        let polls = self.bus.polls;
        for cycles in 0..100_000 {
            if self.bus.polls >= polls + 3 {
                return cycles;
            }
            self.cpu.tick(&mut self.bus);
        }
        panic!("the driver hangs");
    }

    fn command(&mut self, kind: u16, what: u16) {
        self.turn = self.turn.wrapping_add(1);
        let [low, high] = what.to_le_bytes();
        self.bus.ports = [self.turn, kind as u8, low, high];
        self.settle();
        assert_eq!(self.bus.echo[0], self.turn, "not taken");
    }

    fn tick(&mut self) -> u32 {
        self.bus.keys = 0;
        self.bus.counted = 13;
        self.settle()
    }
}

/// A voice as the library plays it.
#[derive(Clone, Copy, Default)]
struct Voice {
    sounds: bool,
    struck: bool,
    /// Its instrument and zone, once it was struck.
    zone: Option<(usize, usize)>,
    pitch: i32,
    volume: usize,
}

impl Voice {
    fn call(&mut self, zones: &Zones, args: &[i32]) {
        let (instrument, pitch, volume) = (args[1] as usize, args[2], args[3] as usize);
        // The upper half says how much quieter the game wants it.
        let heard = (volume & 15).saturating_sub(volume >> 4);
        if volume == 0 {
            self.sounds = false;
            return;
        }
        if !self.sounds {
            let zones = &zones[instrument];
            let zone = zones
                .iter()
                .position(|zone| i32::from(zone.highest) >= pitch);
            self.zone = Some((instrument, zone.expect("it is in a zone")));
            (self.sounds, self.struck) = (true, true);
        }
        (self.pitch, self.volume) = (pitch, heard);
    }

    /// Checks the registers of voice `number`, and whether it plays noise.
    fn compare(&self, number: usize, zones: &Zones, bus: &Bus) {
        let register = |at: usize| i32::from(bus.dsp[number << 4 | at]);
        let struck = bus.keys >> number & 1 != 0;
        assert_eq!(struck, self.struck, "struck");
        if !self.sounds {
            assert_eq!(register(5), 0, "let go");
            return;
        }
        let (instrument, part) = self.zone.expect("it was struck");
        let zone = &zones[instrument][part];
        let volume = [0, 3, 4, 5, 6, 8, 10, 13, 16, 20, 25, 32, 40, 50, 64, 80][self.volume];
        let noise = bus.dsp[0x3D] >> number & 1 != 0;
        assert_eq!(noise, zone.recording.is_none(), "noise");
        let Some(recording) = &zone.recording else {
            let volume = volume / 4 - volume / 16;
            assert_eq!([register(0), register(1)], [volume; 2], "volume");
            let rate = (self.pitch / 64 + 13).min(31);
            assert_eq!(i32::from(bus.dsp[0x6C]), 0x20 | rate, "rate");
            return;
        };
        assert_eq!([register(0), register(1)], [volume; 2], "volume");
        let [adsr1, adsr2] = recording.envelope.registers().map(i32::from);
        let envelope = [adsr1, adsr2, recording.release.into()];
        assert_eq!([5, 6, 7].map(register), envelope, "envelope");
        let sample = zones
            .iter()
            .flatten()
            .filter(|zone| zone.recording.is_some());
        let sample = sample.take_while(|other| !std::ptr::eq(*other, zone));
        assert_eq!(register(4), sample.count() as i32, "sample");
        let place = (self.pitch.min(2047) + i32::from(recording.offset)).clamp(0, 2047);
        let octaves = f64::from(place - i32::from(UNCHANGED)) / 192.0;
        let wanted = 4096.0 * octaves.exp2();
        let pitch = f64::from(register(2) | register(3) << 8);
        // The DSP plays no faster than four times.
        let near = (pitch - wanted).abs() <= 1.0 || wanted > 16_320.0 && pitch >= 16_320.0;
        assert!(near && pitch < 16_384.0, "pitch {pitch}, not {wanted}");
    }
}

/// Plays `code` with its `sounds` both ways for some frames, and returns the most cycles that a tick
/// of the driver takes.
fn plays_the_same(sounds: &str, code: &str, frames: usize) -> u32 {
    let library = program(sounds, code, Target::Pc);
    let console = program(sounds, code, Target::Snes);
    let (image, zones) = build(&console.assets).unwrap_or_else(|error| panic!("{error}"));
    let mut driver = Driver::start(&image);
    let mut voices = [Voice::default(); 6];
    let mut slowest = 0;
    let place = |places: &[u16], number: i32| match number {
        0 => 0,
        _ => places[number as usize - 1],
    };
    let both = record(&library, frames)
        .into_iter()
        .zip(record(&console, frames));
    for (frame, (notes, commands)) in both.enumerate() {
        voices.iter_mut().for_each(|voice| voice.struck = false);
        // The calls before the first frame come before the first tick.
        if frame > 0 {
            slowest = slowest.max(driver.tick());
        }
        for (op, args) in commands {
            match op {
                HalOp::Effect => driver.command(KIND_EFFECT, place(&image.effects, args[0])),
                HalOp::Song => driver.command(KIND_SONG, place(&image.songs, args[0])),
                HalOp::Volume => driver.command(KIND_VOLUME, args[0] as u16),
                _ => panic!("{op:?} on a Super Nintendo"),
            }
        }
        for (op, args) in notes {
            assert_eq!(op, HalOp::Voice);
            voices[args[0] as usize].call(&zones, &args);
        }
        for (number, voice) in voices.iter().enumerate() {
            let check = || voice.compare(number, &zones, &driver.bus);
            let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(check));
            assert!(
                result.is_ok(),
                "frame {frame}, voice {number} of\n{sounds}\n{code}"
            );
        }
    }
    slowest
}

const PLUCK: &str = "instrument PLUCK { decay: 2, slide: -3, vibrato: 9, note: \"C2\", fm {
    algorithm: 4, operator { } operator { decay: 9 } operator { } operator { } } }
    instrument HISS { decay: 5, slide: 40, note: \"D5\", fm { noise: true } }";

#[test]
fn songs_and_effects_sound_as_the_library_plays_them() {
    let sounds = format!(
        "{PLUCK}
        sound RISE {{ instrument: lead, volume: 9, speed: 5, decay: 2, slide: 12, notes: \"C5 G5 - .\" }}
        sound DIVE {{ instrument: bell, volume: 15, speed: 40, slide: -256, notes: \"C2 C8\" }}
        sound FLY {{ instrument: flute, speed: 60, slide: 100, vibrato: 15, notes: \"C7 -\" }}
        sound CRASH {{ instrument: noise, volume: 12, speed: 6, decay: 1, slide: -20, notes: \"C6 . C3\" }}
        music FIRST {{ speed: 7,
            track {{ instrument: strings, vibrato: 5, notes: \"A3 - - - - - C4 . - B7\" }}
            track {{ notes: \"PLUCK . - PLUCK -\" }}
            track {{ instrument: bass, volume: 0, notes: \"E2 -\" }}
            track {{ instrument: harp, decay: 60, speed: 1, notes: \"E1 . G8\" }} }}
        music SECOND {{ track {{ instrument: brass, volume: 1, notes: \"A3 A3 HISS\" }} }}"
    );
    let code = "
        on start { play_music(FIRST); }
        system go {
            let now = screen.ticks;
            if now == 20 { play(RISE); play(DIVE); }
            if now == 25 { play(FLY); }
            if now == 150 { play(CRASH); }
            if now == 180 { play_music(SECOND); }
            if now == 230 { stop_music(); play(RISE); }
            if now == 231 { play(RISE); play(RISE); play(RISE); }
            if now == 260 { play_music(FIRST); play_music(FIRST); }
        }";
    let cycles = plays_the_same(&sounds, code, 500);
    println!("at most {cycles} cycles for a tick");
    // As driver.s says of the timer. There are 1024 in a millisecond.
    assert!(cycles < 5000, "{cycles} cycles for a tick");
}

#[test]
fn long_notes_and_rests_last_as_the_library_has_them() {
    // Around what a byte of the score can count, while a note swings, slides or fades,
    // and in effects that take each other's voices.
    let long = |word: &str, count: usize| format!("{word} ").repeat(count);
    let notes: String = [1, 10, 11, 12, 13, 23, 24, 25, 37]
        .map(|count| format!("C4 {}{} ", long("-", count), long(".", count)))
        .concat();
    let sounds = format!(
        "{PLUCK}
        sound SIREN {{ instrument: lead, speed: 1, slide: 3, vibrato: 9, notes: \"C4 {}. A5\" }}
        sound LATE {{ instrument: bell, speed: 2, decay: 1, notes: \"{}C5 {}{}G4\" }}
        music LONG {{
            track {{ instrument: strings, speed: 1, vibrato: 12, notes: \"{notes}\" }}
            track {{ instrument: lead, speed: 3, slide: -1, notes: \"{notes}\" }}
            track {{ instrument: harp, speed: 2, decay: 1, notes: \"{}{notes}\" }}
            track {{ speed: 5, notes: \"PLUCK {}. PLUCK\" }} }}",
        long("-", 47),
        long(".", 12),
        long("-", 24),
        long(".", 13),
        long(".", 30),
        long("-", 12),
    );
    let code = "
        on start { play_music(LONG); }
        system go {
            let now = screen.ticks;
            if now % 40 == 9 { play(SIREN); }
            if now % 70 == 9 { play(LATE); }
            if now == 1500 { play_music(LONG); }
        }";
    let cycles = plays_the_same(&sounds, code, 2000);
    println!("at most {cycles} cycles for a tick");
}

/// Numbers without a pattern, below `limit`.
fn numbers(mut seed: u32) -> impl FnMut(u32) -> u32 {
    move |limit| {
        seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (seed >> 16) % limit
    }
}

#[test]
fn any_song_sounds_as_the_library_plays_it() {
    for seed in 0..16 {
        let mut below = numbers(seed);
        let mut track = |song: bool| {
            let instrument = ["PLUCK", "lead", "bass", "piano"][below(4) as usize];
            // Only one voice has noise: its rate is that of all.
            let words = ["C2", "D#4", "B8", ".", "-", "PLUCK", "kick", "A3", "-", "-"];
            let mut notes = Vec::new();
            for _ in 0..=below(12) {
                notes.push(words[below(10) as usize]);
                let again = below(4) == 0 && ["-", "."].contains(&notes[notes.len() - 1]);
                let more = if again { below(30) } else { 0 };
                notes.extend(
                    (0..more)
                        .map(|_| notes[notes.len() - 1])
                        .collect::<Vec<_>>(),
                );
            }
            let priority = match song {
                true => String::new(),
                false => format!("priority: {}, ", below(4)),
            };
            format!(
                "{priority}instrument: {instrument}, volume: {}, speed: {}, decay: {}, slide: {},
                 vibrato: {}, notes: \"{}\"",
                below(16),
                if song { below(12) + 1 } else { below(5) + 1 },
                below(5),
                below(81) as i32 - 40,
                below(16),
                notes.join(" "),
            )
        };
        let mut sounds = String::from(PLUCK);
        let (mut effects, mut songs) = (String::new(), String::new());
        for number in 0..3 {
            let _ = writeln!(sounds, "sound E{number} {{ {} }}", track(false));
            let tracks: String = (0..=number + 1)
                .map(|_| format!("track {{ {} }}", track(true)))
                .collect();
            let _ = writeln!(sounds, "music M{number} {{ {tracks} }}");
            let _ = write!(effects, "if what == {number} {{ play(E{number}); }}");
            let _ = write!(songs, "if what == {number} {{ play_music(M{number}); }}");
        }
        let code = format!(
            "on start {{ play_music(M0); }}
             system effects if random(9) == 0 {{ let what = random(3); {effects} }}
             system songs if random(90) == 0 {{ let what = random(4); {songs}
                 if what == 3 {{ stop_music(); }} }}
             system music_volume if random(50) == 0 {{ set_music_volume(random(17) as u8); }}
             system effect_volume if random(50) == 0 {{ set_effect_volume(random(17) as u8); }}"
        );
        plays_the_same(&sounds, &code, 900);
    }
}

#[test]
fn the_footprint_says_how_good_the_recordings_are() {
    let sounds = "music LONG { track { instrument: strings, notes: \"A4 -\" } }";
    let code = "on start { play_music(LONG); }";
    let remarks = |assets: &Assets| -> Vec<String> {
        let (image, _) = build(assets).unwrap_or_else(|error| panic!("{error}"));
        let remarks = image.memory().remarks.into_iter();
        remarks.map(|remark| remark.value).collect()
    };
    let mut assets = program(sounds, code, Target::Snes).assets;
    let first = ["1 of 10", "0.30 s", "22.05 kHz"];
    assert_eq!(remarks(&assets), first);
    let mut with_steps = |step: usize| {
        let steps = &mut assets.score.songs[0][0].steps;
        steps.resize(62_000, steps[step]);
        let remarks = remarks(&assets);
        assets.score.songs[0][0].steps.truncate(2);
        remarks
    };
    assert_eq!(with_steps(1), first, "holds take no room");
    assert_eq!(with_steps(0), ["5 of 10", "0.09 s", "10.5 kHz"]);
    let silent = program("", "", Target::Snes).assets;
    assert!(remarks(&silent).is_empty());
}

#[test]
fn songs_that_are_too_long_are_an_error() {
    let sounds = "music LONG { track { notes: \"A4\" } }";
    let code = "on start { play_music(LONG); }";
    let mut assets = program(sounds, code, Target::Snes).assets;
    let mut with_steps = |count: usize| {
        let steps = &mut assets.score.songs[0][0].steps;
        steps.resize(count, steps[0]);
        build(&assets).map(|(image, _)| image.bytes.len())
    };
    // Shorter recordings make room for as long as they can.
    let mut full = false;
    for count in [1, 30_000].into_iter().chain((61_000..66_000).step_by(100)) {
        match with_steps(count) {
            Ok(bytes) => assert!(!full && bytes <= usize::from(END - DIRECTORY), "{count}"),
            Err(_) => full = true,
        }
        assert!(!full || count > 61_000, "{count} steps do not fit");
    }
    assert!(full && with_steps(200_000).is_err());
}
