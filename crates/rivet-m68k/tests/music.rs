//! Music keeps its tempo whatever the program does: the vertical interrupt plays it
//! while a frame takes longer than one of the screen.

mod console;

use console::Console;
use rivet_compiler::{Canvas, Files, Font, Ink, Options, Source, compile};
use rivet_machine::Machine;
use rivet_mir::{Program, Target};

/// What the loudness of a stretch of sound is measured over, in samples: 5 ms.
const HOP: usize = 240;

struct NoFiles;

impl Files for NoFiles {
    fn read(&self, path: &str) -> Result<Vec<u8>, String> {
        Err(format!("no file {path}"))
    }
}

fn program(sounds: &str, code: &str, canvas: Option<Canvas>) -> Program {
    let source = |name: &str, text: &str| Source {
        name: name.into(),
        text: text.into(),
    };
    let sources = [source("main.rv", code), source("sound.snd", sounds)];
    let options = Options {
        target: Target::MegaDrive,
        title: "TEST".into(),
        entities: 16,
        font: Font::default(),
        canvas,
        rate: Default::default(),
        pack_pictures: false,
    };
    compile(&sources, &NoFiles, &options).unwrap_or_else(|problems| panic!("{problems:#?}"))
}

/// How far samples are apart. The chip rests at a constant that is not 0.
fn swing(samples: &[[f32; 2]]) -> f32 {
    let values = || samples.iter().map(|sample| sample[0]);
    values().fold(f32::MIN, f32::max) - values().fold(f32::MAX, f32::min)
}

/// When notes begin after silence, in seconds.
fn onsets(samples: &[[f32; 2]]) -> Vec<f64> {
    let loud: Vec<bool> = samples.chunks(HOP).map(|hop| swing(hop) > 0.02).collect();
    (8..loud.len())
        .filter(|&at| loud[at] && !loud[at - 8..at].contains(&true))
        .map(|at| (at * HOP) as f64 / f64::from(rivet_machine::SAMPLE_RATE))
        .collect()
}

#[test]
fn music_keeps_its_tempo_in_frames_of_any_length() {
    // A note every 24 frames, while each turn of the main loop counts for long.
    for work in [0, 1, 3, 8, 20] {
        let sounds =
            "music TUNE { speed: 12, track { instrument: lead, volume: 12, notes: \"A4 .\" } }";
        let source = format!(
            "let mut sum: u16 = 0;
             on start {{ play_music(TUNE); }}
             system work {{
                 for i in 0..{work} as u16 {{ for j in 0..3000 as u16 {{ sum += i ^ j; }} }}
                 front.number(0, 0, sum as i32, 5);
             }}"
        );
        let mut console = Console::boot(&program(sounds, &source, None));
        console.run(480, 0);
        let heard = onsets(&console.audio);
        let gaps: Vec<f64> = heard.windows(2).map(|two| two[1] - two[0]).collect();
        println!("work {work}: {gaps:.3?}");
        assert!(gaps.len() >= 17, "work {work}: only {} notes", gaps.len());
        // The first may wait for the start of the program.
        let wrong = gaps[1..]
            .iter()
            .find(|gap| (*gap - 24.0 / 59.92).abs() > 0.011);
        assert!(
            wrong.is_none(),
            "work {work}: {wrong:?} s between two notes"
        );
    }
}

/// A song and effects that use all voices, and fades, slides and swings.
const NOISY_SOUNDS: &str = "
    instrument HISS { decay: 5, slide: 40, note: \"D5\", fm { noise: true } }
    music TUNE { speed: 3,
        track { instrument: lead, volume: 12, vibrato: 9, notes: \"A4 - C5 - . E5\" }
        track { instrument: bass, volume: 12, slide: 3, notes: \"A2 A3\" }
        track { instrument: strings, volume: 9, decay: 1, notes: \"A3 - - - E3 -\" }
        track { notes: \"HISS . HISS HISS\" } }
    sound FIRST { instrument: bell, volume: 12, speed: 9, slide: -9, notes: \"C5 G5\" }
    sound SECOND { instrument: noise, volume: 12, speed: 7, decay: 2, notes: \"C5 C4\" }";

const NOISY: &str = "
    on start { play_music(TUNE); }
    system sounds {
        for i in 0..9 as u16 { play(FIRST); play(SECOND); }
        if rounds & 7 == 0 { stop_music(); play_music(TUNE); }
    }";

/// Work with all that an interrupt could disturb: registers, the variables of
/// functions, arguments of the hardware, long multiplications and divisions, and
/// the canvas.
const WORK: &str = "
    let mut rounds: u16 = 0;
    let mut sum: i32 = 1;
    let mut far: fix = 1.0;
    let mut many: [i32; 64] = [0; 64];
    fn mixed(a: i32, b: i32, c: u16) -> i32 {
        let d = a * 31 + b;
        let e = d / (c as i32 + 3);
        let f = d % 1009;
        many[c & 63] = many[(c + 7) & 63] + e - f;
        d ^ e + f * 5
    }
    system work if rounds < 24 {
        rounds += 1;
        canvas.clear();
        for i in 0..260 as u16 {
            sum = mixed(sum, many[i & 63], i) % 1000003;
            far = far * 1.25 + (sum & 15) as fix / 7.0;
            if far > 900.0 { far = 1.0; }
            back.put((i % 40) as i16, (12 + i / 40) as i16, letter(97 + (sum & 15) as u8));
            if i % 26 == 0 {
                let x = (sum & 31) as i16;
                canvas.triangle(x, 2, 90 - x, 9 + x, x + 9, 60, (i % 3 + 1) as u8);
                canvas.line(0, x, 95, 63 - x, 2);
            }
        }
        front.number(0, 0, sum, 9);
        front.number(0, 1, far as i32, 9);
        if rounds == 24 { front.canvas(20, 0); }
    }";

/// The canvas that `WORK` draws into.
fn canvas() -> Canvas {
    Canvas {
        width: 96,
        height: 64,
        inks: vec![Ink([255, 0, 0]), Ink([0, 255, 0]), Ink([0, 0, 255])],
    }
}

#[test]
fn the_interrupt_leaves_the_program_as_it_was() {
    let after = |sounds: &str, more: &str| {
        let code = format!("{WORK}{more}");
        let mut console = Console::boot(&program(sounds, &code, Some(canvas())));
        console.run(1500, 0);
        let shown = console.machine.picture().to_vec();
        (console, shown)
    };
    let (quiet, alone) = after("", "");
    quiet.shot("music_work");
    let (noisy, interrupted) = after(NOISY_SOUNDS, NOISY);
    noisy.shot("music_work_interrupted");
    let last = &noisy.audio[noisy.audio.len() - 48_000..];
    assert!(swing(last) > 0.02, "no music");
    assert!(alone == interrupted, "the pictures differ");
}

/// The pixels of a line that may keep the colour before. A single division would take
/// nearly all of them (docs/language.md, "What it costs"), so the music has none.
const MARGIN: usize = 20;

#[test]
fn lines_keep_their_colours_beside_music() {
    let sky = "let SKY: gradient = gradient(0, color(0, 0, 0), 223, color(255, 170, 90));
        on start { screen.gradient(SKY, 0); }
        let mut rounds: u16 = 0;
        let mut sum: u16 = 0;
        system work {
            rounds += 1;
            for i in 0..8 as u16 { for j in 0..3000 as u16 { sum += i ^ j; } }
        }";
    let mut quiet = Console::boot(&program("", sky, None));
    quiet.run(60, 0);
    let code = format!("{sky}{NOISY}");
    let mut noisy = Console::boot(&program(NOISY_SOUNDS, &code, None));
    noisy.run(60, 0);
    noisy.shot("music_lines");
    assert_ne!(quiet.pixel(9, 9), quiet.pixel(9, 200));
    for frame in 0..200 {
        noisy.run(1, 0);
        let differs = |i: &usize| {
            let (x, y) = (i % 320, i / 320);
            x >= MARGIN && noisy.pixel(x, y) != quiet.pixel(x, y)
        };
        let wrong = (0..320 * 224).find(differs);
        assert_eq!(wrong.map(|i| (i % 320, i / 320)), None, "frame {frame}");
    }
}
