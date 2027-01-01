//! 3D projects do the same on every machine as in the reference interpreter.

use crate::common::{game, machine};
use crate::programs;
use rivet_machine::{Button, Machine, Pad, encode_png};
use rivet_mir::HalOp;
use rivet_mir::interp::{Hal, Interp};
use rivet_project::{Kind, MANIFEST, Manifest, Project, Target, Unsaved};

const MANIFEST_3D: &str = "title = \"Test\"\nkind = \"3d\"\n";

/// `show` and `bits` for [`programs`].
const LOG: &str = "fn show(value: i32) { log(value); }
    fn bits(value: fix) { show(value as i32); show(((value - (value as i32) as fix) * 1000.0) as i32); }";

/// The files of a 3D project beside its program.
fn files() -> Unsaved {
    Unsaved::from([(MANIFEST.into(), MANIFEST_3D.into())])
}

/// Runs a program for some frames and returns what it logs.
fn logged(machine: &mut dyn Machine, frames: u32, pad: impl Fn(u32) -> Pad) -> Vec<i32> {
    let mut lines = Vec::new();
    for frame in 0..frames {
        machine.step([pad(frame), Pad(0)]).expect("it runs");
        lines.extend(machine.take_log());
    }
    let number = |line: &String| line.parse().expect("a number");
    lines.iter().map(number).collect()
}

/// Hardware for the interpreter that ends the program after some frames.
struct Recorder {
    frames: u32,
    logged: Vec<i32>,
}

impl Hal for Recorder {
    fn call(&mut self, op: HalOp, args: &[i32]) -> Option<i32> {
        match op {
            HalOp::EndFrame => {
                self.frames = self.frames.checked_sub(1)?;
                return Some(1);
            }
            HalOp::Log => self.logged.push(args[0]),
            _ => {}
        }
        Some(0)
    }
}

/// What a program logs in the interpreter.
pub(super) fn interpreted(source: &str, target: Target, frames: u32) -> Vec<i32> {
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/data");
    let mut project = Project::open(root).expect("a manifest");
    project.manifest = Manifest::parse(MANIFEST_3D).expect("a manifest");
    let files = Unsaved::from([("src/main.rv".into(), source.into())]);
    let program = project.check(target, &files).expect("it is right");
    let hal = Recorder {
        frames,
        logged: Vec::new(),
    };
    let mut interp = Interp::new(&program, hal);
    interp.call(program.entry, &[]);
    interp.hal.logged
}

/// Compares every machine of 3D projects with the interpreter. The program has to be
/// done after so many frames.
pub(super) fn as_interpreted(source: &str, frames: u32) {
    for &target in Kind::Space.targets() {
        let wanted = interpreted(source, target, frames);
        assert!(wanted.len() > 3, "it logs only {wanted:?}");
        let mut machine = machine(source, &files(), target);
        let found = logged(machine.as_mut(), frames + 20, |_| Pad(0));
        assert_eq!(found, wanted, "on {}", target.title());
    }
}

#[test]
fn arithmetic_is_as_interpreted() {
    as_interpreted(&programs::arithmetic(LOG), 5);
}

#[test]
fn entities_and_events_are_as_interpreted() {
    as_interpreted(&programs::entities_and_events(LOG), 5);
}

#[test]
fn shifts_and_products_are_as_interpreted() {
    as_interpreted(&programs::shifts_and_products(LOG), 5);
}

#[test]
fn sines_and_short_functions_are_the_same() {
    as_interpreted(&programs::sines_and_short_functions(LOG), 5);
}

#[test]
fn scripts_are_as_interpreted() {
    let source = "struct Talk { what: script }
        let mut frames: i16 = 0;
        system count { frames += 1; if frames == 5 { for (t: Talk) { run(t.what); } } }
        fn say(words: text) -> i16 {
            let mut at = 0;
            while at < words.len() { log(words.at(at) as i32); at += 1; wait(2); }
            at
        }
        fn hello() {
            for y in 1..4 { let n = say(\"HELLO WORLD\"); log(n as i32 * y as i32); }
            run(after);
        }
        fn after() { say(\"AND THEN\"); log(script.running as i32); }
        on start { spawn(Talk { what: hello }); }";
    as_interpreted(source, 150);
}

#[test]
fn the_lowest_and_the_highest_numbers_are_logged() {
    let source = "on start {
        log(-2147483647 - 1); log(2147483647); log(0); log(-1); log(-10); log(1000000000);
    }";
    as_interpreted(source, 3);
}

/// The picture after some frames.
fn picture(source: &str, files: &Unsaved, target: Target) -> Vec<u8> {
    let mut machine = machine(source, files, target);
    logged(machine.as_mut(), 20, |_| Pad(0));
    assert_eq!(machine.size(), (320, 240));
    machine.picture().to_vec()
}

/// Checks that a program shows the same everywhere, to the pixel, and returns that.
fn same_picture(source: &str, files: &Unsaved) -> Vec<u8> {
    let pc = picture(source, files, Target::Pc3d);
    let console = picture(source, files, Target::Ps1);
    let pixels = |picture: &[u8]| picture.as_chunks::<4>().0.to_vec();
    let (pc_pixels, console) = (pixels(&pc), pixels(&console));
    let wrong = (0..pc_pixels.len()).find(|at| pc_pixels[*at] != console[*at]);
    let wrong = wrong.map(|at| (at % 320, at / 320));
    assert_eq!(wrong, None, "the first pixel that differs");
    pc
}

#[test]
fn letters_are_the_same_to_the_pixel() {
    let source = "let mut frames: i32 = 0;
        system show {
            // Every letter but the quote, and places at and over each edge.
            screen.text(3, 60, \" !#$%&'()*+,-./0123456789:;<=>?@ABCDEF\");
            screen.text(3, 71, \"GHIJKLMNOPQRSTUVWXYZ[\\]^_`abcdefg\");
            screen.text(3, 82, \"hijklmnopqrstuvwxyz{|}~\");
            screen.text(3, 4, \"The quick brown fox jumps over\");
            screen.text(5, 13, \"THE LAZY DOG! 0123456789 @#$%&\");
            screen.text(-3, 120, \"left\"); screen.text(301, 120, \"right\");
            screen.text(40, -5, \"above\"); screen.text(40, 236, \"below\");
            screen.text(-8, 130, \"X\"); screen.text(320, 130, \"X\");
            screen.text(60, -8, \"X\"); screen.text(60, 240, \"X\");
            screen.text(-30000, 130, \"X\"); screen.text(60, 30000, \"X\");
            screen.number(100, 150, 42, 5); screen.number(100, 160, -42, 5);
            screen.number(100, 170, -2147483647 - 1, 11); screen.number(100, 180, 123456, 3);
            screen.number(100, 190, 7, 0); screen.number(100, 200, -7, 1);
        }";
    let picture = same_picture(source, &files());
    let lit = picture.as_chunks::<4>().0.iter().filter(|p| p[0] > 200);
    assert!(lit.count() > 1000);
}

#[test]
fn letters_of_their_own_width_are_the_same_to_the_pixel() {
    let source =
        "let LINES: [text; 4] = [\"Will it fill the little inn?\", \"WIMMIW (0123456789) <~>\",
            \"iiiiiiiiiiiiiiiiiiiiiiiiiiiiii\", \"Quick, jump! 'Tis a wyvern.\"];
        system show {
            for i in 0..8 { screen.write(i * 9 + 3, i * 9 + 1, LINES[i & 3]); }
            let end = screen.write(-5, 100, \"over the left edge \");
            screen.write_number(end, 100, -1234567);
            screen.write(296, 110, \"right\"); screen.write(-30000, 110, \"far\");
            screen.write(40, -4, \"above\"); screen.write(40, 236, \"below\");
            // One by one, and in the middle.
            let words = LINES[0];
            let mut x = 160 - words.width() / 2;
            for i in 0..words.len() {
                x = screen.write_letter(x, 130, words.at(i));
            }
            // They take what their text says, to the pixel.
            if x == 160 - words.width() / 2 + words.width() { screen.write(8, 150, \"right\"); }
            else { screen.write(8, 150, \"WRONG\"); }
            screen.write(8, 160, \"iiii|\"); screen.text(8, 170, \"iiii|\");
        }";
    let picture = same_picture(source, &files());
    let lit = |x: usize, y: usize| picture[(y * 320 + x) * 4] > 200;
    let inked = |from: usize, to: usize| -> Vec<usize> {
        let column = |x: &usize| (from..to).any(|y| lit(*x, y));
        (0..320).filter(column).collect()
    };
    // The line in the middle has as much room on its left as on its right, but for its gap.
    let middle = inked(130, 138);
    let [first, last] = [middle[0], middle[middle.len() - 1]];
    assert!((318..=320).contains(&(first + last)), "{first} to {last}");
    let [narrow, wide] = [inked(160, 168), inked(170, 178)];
    assert_eq!(narrow[0], 8, "ink begins where it was asked for");
    assert!(narrow[narrow.len() - 1] + 8 < wide[wide.len() - 1]);
}

#[test]
fn a_font_with_black_covers_what_is_below() {
    let mut font = rivet_assets::font();
    let mut fill = |letter: u8, color: [u8; 4]| {
        let letter = usize::from(letter - b' ');
        for at in 0..64 {
            let (x, y) = (letter % 16 * 8 + at % 8, letter / 16 * 8 + at / 8);
            font.pixels[y * font.width as usize + x] = color;
        }
    };
    fill(b'X', [0, 0, 0, 255]);
    fill(b'Y', [255, 128, 0, 255]);
    let png = encode_png(font.width, font.height, font.pixels.as_flattened()).expect("a picture");
    let manifest = format!("{MANIFEST_3D}[font]\nfile = \"font.png\"\n");
    let files = Unsaved::from([(MANIFEST.into(), manifest.into()), ("font.png".into(), png)]);
    let source = "system show { screen.text(100, 100, \"Y\"); screen.text(104, 104, \"X\"); }";
    let picture = same_picture(source, &files);
    let pixel = |x: usize, y: usize| &picture[(y * 320 + x) * 4..][..3];
    assert!(pixel(102, 102)[0] > 200, "orange");
    assert_eq!(pixel(105, 105), [0, 0, 0], "black over it");
}

#[test]
fn letters_are_gone_in_the_next_frame() {
    let source = "system show { if screen.ticks < 10 { screen.text(50, 50, \"HERE\"); } }";
    let picture = same_picture(source, &files());
    assert!(
        picture
            .as_chunks::<4>()
            .0
            .iter()
            .all(|p| *p == [0, 0, 0, 255])
    );
}

#[test]
fn every_button_is_read() {
    let buttons = Button::ALL.map(|b| b.name());
    let checks: String = buttons
        .iter()
        .enumerate()
        .map(|(n, b)| {
            format!("if pad.pressed.{b} {{ log({n}); }} if pad.{b} {{ held += {n} + 1; }} ")
        })
        .collect();
    let source = format!(
        "let mut held: i32 = 0; system s {{ held = 0; {checks} if held != 0 {{ log(100 + held); }} }}"
    );
    // Each alone for three frames, and then all at once.
    let count = Button::ALL.len();
    let pad = |frame: u32| {
        let mut pad = Pad(0);
        let turn = (frame / 5) as usize;
        for (n, button) in Button::ALL.into_iter().enumerate() {
            pad.set(
                button,
                frame % 5 < 3 && (turn == n + 4 || turn == count + 4),
            );
        }
        pad
    };
    let [pc, consoles @ ..] = Target::SPACE.map(|target| {
        let mut machine = machine(&source, &files(), target);
        logged(machine.as_mut(), 90, pad)
    });
    assert_eq!(pc[..4], [0, 101, 101, 101]);
    assert_eq!(pc.len(), count * 4 + count + 3);
    for console in consoles {
        assert_eq!(console, pc);
    }
}

#[test]
fn ticks_count_the_frames_that_a_slow_program_misses() {
    // More than one frame's work, but less than two.
    let source = "let mut sum: i32 = 0;
        system slow { for i in 0..30000 { sum += i as i32; } log(screen.ticks as i32); }";
    let mut machine = machine(source, &files(), Target::Ps1);
    let ticks = logged(machine.as_mut(), 90, |_| Pad(0));
    assert!((25..60).contains(&ticks.len()), "{} rounds", ticks.len());
    let last = *ticks.last().expect("some");
    assert!((80..=90).contains(&last), "{last} ticks in 90 frames");
}

#[test]
fn a_reset_starts_from_the_beginning() {
    for &target in Kind::Space.targets() {
        let source = "on start { log(7); } system s { screen.text(9, 9, \"ON\"); }";
        let mut machine = machine(source, &files(), target);
        assert_eq!(logged(machine.as_mut(), 9, |_| Pad(0)), [7]);
        machine.reset();
        assert!(
            machine
                .picture()
                .as_chunks::<4>()
                .0
                .iter()
                .all(|p| p[0] == 0)
        );
        assert_eq!(logged(machine.as_mut(), 9, |_| Pad(0)), [7]);
    }
}

#[test]
fn a_program_that_does_not_fit_is_refused() {
    let source: String = (0..40)
        .map(|n| {
            format!("let mut a{n}: [i32; 16000] = [0; 16000]; system s{n} {{ a{n}[1] += 1; }}\n")
        })
        .collect();
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/data");
    let mut project = Project::open(root).expect("a manifest");
    project.manifest = Manifest::parse(MANIFEST_3D).expect("a manifest");
    let files = Unsaved::from([("src/main.rv".into(), source.into())]);
    let program = project.check(Target::Ps1, &files).expect("it is right");
    let problem = rivet_project::Game::build(&program).expect_err("too large");
    assert!(
        problem.message.contains("too large for the memory"),
        "{problem}"
    );
}

#[test]
fn the_memory_is_accounted_for() {
    let source = "let mut a: [i16; 100] = [0; 100]; let mut one: i32 = 5;
        system s { a[1] += 1; one += 1; screen.text(1, 1, \"X\"); }";
    let footprint = game(source, &files(), Target::Ps1).footprint.expect("one");
    let [memory, textures, sounds] = footprint.areas.as_slice() else {
        panic!("{footprint:?}")
    };
    let part = |name: &str| {
        memory
            .parts
            .iter()
            .find(|p| p.name == name)
            .map(|p| p.bytes)
    };
    assert_eq!(part("Variables"), Some(4));
    // Beside its array, `Pos`, `Turn`, `Model` and `Board` for 128 entities.
    // A program without figures has no room for them.
    let components = 128 * (12 + 6 + 20 + 9);
    assert_eq!(part("Arrays and components"), Some(200 + components));
    assert!(part("Code") > Some(100) && part("Library") > Some(1000));
    assert!(part("Faces of two frames") > Some(128 * 1024));
    // The letters: 128 by 48 pixels of 4 bits.
    assert_eq!(textures.used(), 128 * 48 / 2);
    // They lie where the lists of faces come once the program has started.
    assert_eq!(part("Pictures and recordings"), None);
    // A block of silence.
    assert_eq!(sounds.used(), 64);
}
