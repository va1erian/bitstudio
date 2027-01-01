//! The same program shows the same thing on every machine.

mod common;
#[path = "conformance/computed.rs"]
mod computed;
#[path = "conformance/figures.rs"]
mod figures;
#[path = "conformance/lacks.rs"]
mod lacks;
#[path = "conformance/lamps.rs"]
mod lamps;
#[path = "conformance/layer.rs"]
mod layer;
#[path = "conformance/letters.rs"]
mod letters;
#[path = "conformance/levels.rs"]
mod levels;
#[path = "conformance/meshes.rs"]
mod meshes;
#[path = "conformance/mixed.rs"]
mod mixed;
#[path = "conformance/moving.rs"]
mod moving;
#[path = "conformance/near.rs"]
mod near;
#[path = "conformance/nintendo.rs"]
mod nintendo;
#[path = "conformance/on_screen.rs"]
mod on_screen;
#[path = "conformance/over.rs"]
mod over;
#[path = "conformance/pictures.rs"]
mod pictures;
#[path = "conformance/poses.rs"]
mod poses;
#[path = "conformance/programs.rs"]
mod programs;
#[path = "conformance/rooms.rs"]
mod rooms;
#[path = "conformance/smooth.rs"]
mod smooth;
#[path = "conformance/sorting.rs"]
mod sorting;
#[path = "conformance/space.rs"]
mod space;
#[path = "conformance/spotlight.rs"]
mod spotlight;
#[path = "conformance/staged.rs"]
mod staged;
#[path = "conformance/structs.rs"]
mod structs;

use common::machine;
use rivet_machine::{Button, Machine, Pad};
use rivet_pc::{Image, PcMachine};
use rivet_project::{Target, Unsaved};

/// The machines of 3D projects that show the same to the pixel, if [`alike`] makes them. The third has a depth for each
/// pixel, and textures that do not bend: `nintendo.rs` looks at its pictures.
const ALIKE: [Target; 2] = [Target::Pc3d, Target::Ps1];

/// What [`machine`] makes, but textures bend on a PC as they do on a PlayStation.
fn alike(source: &str, files: &Unsaved, target: Target) -> Box<dyn Machine> {
    if target != Target::Pc3d {
        return machine(source, files, target);
    }
    let image = Image::from_bytes(&common::game(source, files, target).bytes);
    Box::new(PcMachine::like_playstation(image.expect("it loads")))
}

/// The two that are [`alike`], a Nintendo 64, and a PC as it is, whose textures do not bend
/// either.
fn all(source: &str, files: &Unsaved) -> [Box<dyn Machine>; 4] {
    let [pc, console] = ALIKE.map(|target| alike(source, files, target));
    let straight = [Target::Nintendo64, Target::Pc3d].map(|target| machine(source, files, target));
    let [nintendo, own] = straight;
    [pc, console, nintendo, own]
}

/// Every machine shows at least this much.
const WIDTH: usize = 256;
const HEIGHT: usize = 224;

/// The bright pixels of the left 256 columns.
fn bright(machine: &dyn Machine) -> Vec<bool> {
    let width = machine.size().0 as usize;
    let rows = machine.picture().chunks(width * 4).take(HEIGHT);
    let pixels = rows.flat_map(|row| row[..WIDTH * 4].chunks(4));
    pixels
        .map(|p| p[..3].iter().all(|part| *part > 200))
        .collect()
}

/// Where two pictures first differ, if they do.
fn difference(a: &[bool], b: &[bool]) -> Option<String> {
    let at = (0..a.len()).find(|i| a[*i] != b[*i])?;
    Some(format!(
        "first difference at {}, {}",
        at % WIDTH,
        at / WIDTH
    ))
}

/// Runs `source` for `frames` with the pad held as `pad` says and compares the
/// bright pixels of all machines.
fn same_everywhere(source: &str, frames: u32, pad: impl Fn(u32) -> Pad) {
    same_with(&Unsaved::new(), source, frames, pad);
}

/// The same, with files in place of those of the project.
fn same_with(files: &Unsaved, source: &str, frames: u32, pad: impl Fn(u32) -> Pad) {
    let pictures = Target::FLAT.map(|target| {
        let mut machine = machine(source, files, target);
        for frame in 0..frames {
            machine.step([pad(frame), Pad(0)]).expect("it runs");
        }
        bright(machine.as_ref())
    });
    let lit = pictures[0].iter().filter(|p| **p).count();
    assert!(lit > 10, "only {lit} pixels are bright on the PC");
    for (target, picture) in Target::FLAT.iter().zip(&pictures).skip(1) {
        if let Some(what) = difference(&pictures[0], picture) {
            panic!("{} differs from the PC: {what}", target.title());
        }
    }
}

const SHOW: &str = "let mut line: i16 = 0;
    fn show(value: i32) {
        let x = line / 26 * 12;
        if value < 0 { front.text(x, line % 26 + 1, \"M\"); }
        front.number(x + 1, line % 26 + 1, value, 9);
        line += 1;
    }
    fn bits(value: fix) { show(value as i32); show(((value - (value as i32) as fix) * 1000.0) as i32); }";

#[test]
fn arithmetic_is_the_same() {
    same_everywhere(&programs::arithmetic(SHOW), 60, |_| Pad(0));
}

#[test]
fn entities_and_events_are_the_same() {
    same_everywhere(&programs::entities_and_events(SHOW), 60, |_| Pad(0));
}

/// The other machines are only compared with the PC, so what all of them should
/// show is compared with a program that writes the numbers out.
#[test]
fn entity_fields_without_a_value_are_none_everywhere() {
    let source = format!(
        "{SHOW}
        struct Game {{ target: Entity, team: [Entity; 3] }} let mut game = Game {{}};
        struct Aim {{ at: Entity }}
        on start {{
            show((game.target == none) as i32); show(game.target.alive() as i32);
            for i in 0..3 {{ show((game.team[i] == none) as i32); }}
            let e = spawn(Aim {{}}); show((e[Aim].at == none) as i32);
            show(e[Aim].at.alive() as i32);
        }}"
    );
    let wanted = format!(
        "{SHOW}
        on start {{ show(1); show(0); show(1); show(1); show(1); show(1); show(0); }}"
    );
    same_everywhere(&source, 60, |_| Pad(0));
    let pictures = [&source, &wanted].map(|source| {
        let mut machine = machine(source, &Unsaved::new(), Target::Pc);
        for _ in 0..60 {
            machine.step([Pad(0); 2]).expect("it runs");
        }
        bright(machine.as_ref())
    });
    assert_eq!(difference(&pictures[0], &pictures[1]), None);
}

#[test]
fn pads_and_sprites_are_the_same() {
    let source = "let STAR = image(\"star.png\", 8, 8); struct Me;
        on start { spawn(Pos { x: 100.0, y: 60.5 }, Sprite { image: STAR }, Me); }
        system steer {
            for (p: mut Pos, s: mut Sprite, Me) {
                if pad.left { p.x -= 1.5; } if pad.right { p.x += 1.5; }
                if pad.up { p.y -= 1.0; } if pad.down { p.y += 1.0; }
                if pad.pressed.a { s.flip ^= 1; } if pad.pressed.b { s.flip ^= 2; }
                if pad.c { spawn(Pos { x: p.x, y: p.y + 40.0 }, Sprite { image: STAR }); }
                if pad.pressed.start { p.x = -3.0; }
            }
        }";
    let held = |buttons: &[Button]| {
        let mut pad = Pad(0);
        buttons.iter().for_each(|b| pad.set(*b, true));
        pad
    };
    // Machines start at different speeds: the input begins when all are ready.
    let script = |last: Button| {
        move |frame: u32| match frame {
            60..80 => held(&[Button::Right, Button::Down]),
            80..85 => held(&[Button::Up, Button::A]),
            90..93 => held(&[Button::Left, Button::B]),
            100 => held(&[last]),
            _ => Pad(0),
        }
    };
    same_everywhere(source, 120, script(Button::C));
    same_everywhere(source, 120, script(Button::Start));
}

#[test]
fn shifts_and_products_of_bytes_are_the_same() {
    same_everywhere(&programs::shifts_and_products(SHOW), 120, |_| Pad(0));
}

#[test]
fn pictures_drawn_in_turn_are_the_same() {
    // Drawing the picture of the sprite before has a short way. So pictures,
    // frames and flips alternate here, on the screen and over its edges.
    let source = "let STAR = image(\"star.png\", 8, 8);
        let MARK = image(\"marks.png\", 16, 16);
        let WIDE = image(\"marks.png\", 32, 16);
        system show {
            for i in 0..5 {
                let x = i * 40 + 20;
                screen.draw(MARK, 0, x, 20, 0);
                screen.draw(MARK, 0, x, 40, i as u8 & 3);
                screen.draw(MARK, 0, x + 18, 40, 0);
                screen.draw(MARK, 1, x, 60, 0);
                screen.draw(MARK, i as u8 & 1, x, 80, 0);
                screen.draw(STAR, 0, x, 100, 0);
                screen.draw(STAR, 0, x + 10, 100, 0);
                screen.draw(WIDE, 0, x, 120, 0);
                screen.draw(MARK, 1, x, 140, 0);
            }
            for i in 0..3 { screen.draw(MARK, 0, i * 6 - 12, 160, 0); }
            for i in 0..3 { screen.draw(MARK, 0, 238 + i * 6, 180, 0); }
            for i in 0..3 { screen.draw(MARK, 1, 60 + i * 20, i * 6 - 12, 0); }
            for i in 0..3 { screen.draw(MARK, 1, 60 + i * 20, 206 + i * 6, 0); }
        }";
    same_everywhere(source, 60, |_| Pad(0));
}

#[test]
fn bars_and_waves_are_the_same() {
    let source = "let NIGHT: gradient = gradient(0, color(0, 0, 40), 223, color(60, 0, 60));
        let WHITE: gradient = gradient(0, color(255, 255, 255), 4, color(255, 255, 255));
        let RIPPLE: wave = wave(5, 32);
        on start { for y in 0..28 { for x in 0..8 { back.text(x * 8, y, \"WAVE\"); } } }
        system show {
            let t = screen.ticks;
            screen.gradient(NIGHT, if t < 40 { 0 } else { 3 });
            screen.bar(WHITE, 100);
            // Cut off above and below, and wholly off the screen.
            screen.bar(WHITE, -3);
            screen.bar(WHITE, 221);
            screen.bar(WHITE, 224);
            screen.bar(WHITE, -300);
            back.scroll(7, 0);
            back.scroll_lines(16, 24, 50);
            back.scroll_lines(20, 40, -3);
            back.wave(60, 40, RIPPLE, 11);
            back.wave(-10, 20, RIPPLE, 500);
            back.wave(200, 100, RIPPLE, 0);
            front.text(4, 15, \"stands\");
        }";
    same_everywhere(source, 60, |_| Pad(0));
}

#[test]
fn bars_leave_and_scrolls_come_back() {
    // What has a `y` is gone in the frame after, and what stays is as it was.
    let source = |extra: &str| {
        format!(
            "let WHITE: gradient = gradient(0, color(255, 255, 255), 9, color(255, 255, 255));
            let SWAY: wave = wave(9, 30);
            on start {{ back.text(3, 3, \"BACK\"); front.text(9, 9, \"FRONT\"); screen.gradient(WHITE, -5); }}
            system show {{
                front.scroll(3, 0);
                {extra}
                if screen.ticks > 20 {{ screen.backdrop(color(0, 0, 90)); }}
                if screen.ticks > 30 {{ back.scroll(9, 2); }}
            }}"
        )
    };
    let busy = source(
        "if screen.ticks < 25 { screen.bar(WHITE, 50); back.wave(0, 224, SWAY, 3); front.scroll_lines(70, 9, 0); }",
    );
    same_everywhere(&busy, 60, |_| Pad(0));
    for target in Target::FLAT {
        let pictures = [&busy, &source("")].map(|source| {
            let mut machine = machine(source, &Unsaved::new(), target);
            for _ in 0..60 {
                machine.step([Pad(0); 2]).expect("it runs");
            }
            bright(machine.as_ref())
        });
        let wrong = difference(&pictures[0], &pictures[1]);
        assert_eq!(wrong, None, "something is left on {}", target.title());
    }
}

#[test]
fn ticks_and_sound_run_on_every_machine() {
    let sounds = "music M { speed: 6, track { instrument: lead, volume: 12, notes: \"A4 C5\" } }";
    let files = Unsaved::from([("src/sound.snd".into(), sounds.into())]);
    let source = "on start { play_music(M); }
        system count { front.number(1, 1, screen.ticks as i32, 5); }";
    for target in Target::FLAT {
        let mut machine = machine(source, &files, target);
        let mut sound = Vec::new();
        for _ in 0..90 {
            machine.step([Pad(0); 2]).expect("it runs");
            machine.take_audio(&mut sound);
        }
        let before = bright(machine.as_ref());
        machine.step([Pad(0); 2]).expect("it runs");
        assert!(
            difference(&before, &bright(machine.as_ref())).is_some(),
            "{} stands still",
            target.title()
        );
        let late = &sound[sound.len() / 2..];
        let loudest = late.iter().map(|s| s[0].abs()).fold(0.0, f32::max);
        assert!(loudest > 0.02, "{} is silent: {loudest}", target.title());
    }
}

#[test]
fn scripts_wait_on_every_machine() {
    let source = "struct Talk { what: script }
        let mut frames: i16 = 0;
        system count { frames += 1; if frames == 5 { for (t: Talk) { run(t.what); } } }
        fn say(y: i16, words: text) -> i16 {
            let mut at = 0;
            while at < words.len() { front.put(at, y, letter(words.at(at))); at += 1; wait(2); }
            at
        }
        fn hello() {
            for y in 1..4 { let n = say(y, \"HELLO WORLD\"); front.number(14, y, n as i32, 3); }
            run(after);
        }
        fn after() { say(6, \"AND THEN\"); front.number(14, 6, script.running as i32, 1); }
        on start { spawn(Talk { what: hello }); }";
    same_everywhere(source, 150, |_| Pad(0));
}

#[test]
fn sines_and_short_functions_are_the_same() {
    same_everywhere(&programs::sines_and_short_functions(SHOW), 120, |_| Pad(0));
}

/// A PC stops at such an index and a console goes on, but it has to be built: the number
/// comes out of a variable or a function, where the compiler looks for no mistake.
#[test]
fn a_constant_far_outside_of_an_array_can_be_built() {
    let declared = "let T: [u8; 3] = [1, 2, 3]; let mut words: [i16; 3] = [1, 2, 3];
        let mut longs: [i32; 3] = [1, 2, 3]; let mut sum: i32 = 0;
        fn part(i: u16) -> u8 { T[i] } fn word(i: u16) -> i16 { words[i] }
        fn long(i: u16) -> i32 { longs[i] } fn far() -> u16 { 65535 }";
    let uses = "sum += part(65535) as i32 + word(65535) as i32 + long(65535) + long(9);
        words[far()] = 3; longs[far()] = 3; let i: u16 = 65535; words[i] = words[i] + 1;";
    let source = format!("{declared} on start {{ if sum == 1 {{ {uses} }} log(sum); }}");
    let mut files = Unsaved::new();
    for target in Target::FLAT {
        common::game(&source, &files, target);
    }
    files.insert(
        "rivet.toml".into(),
        "title = \"Test\"\nkind = \"3d\"\n".into(),
    );
    for target in Target::SPACE {
        common::game(&source, &files, target);
    }
}

/// Two expressions that fit on their own may be too deep for a console as one.
#[test]
fn deep_values_for_deep_functions_can_be_built() {
    let nested = |levels: usize, step: &str, inner: &str| {
        (0..levels).fold(inner.to_owned(), |inner, _| step.replace('@', &inner))
    };
    for step in [
        "(k + w[(@) as u16 & 7])",
        "(k << (@) as u16 % 7)",
        "(k + (k < @) as i32)",
    ] {
        let source = format!(
            "let mut w: [i32; 8] = [1, 2, 3, 4, 5, 6, 7, 8]; let mut k: i32 = 3; let mut r: i32 = 0;
            fn deep(x: i32) -> i32 {{ {} }}
            on start {{ r = deep({}); log(r); }}",
            nested(5, step, "x"),
            nested(12, step, "r")
        );
        for target in Target::FLAT {
            common::game(&source, &Unsaved::new(), target);
        }
    }
}
