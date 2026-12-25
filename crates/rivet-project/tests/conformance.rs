//! The same program shows the same thing on every machine.

mod common;

use std::collections::BTreeSet;

use common::machine;
use rivet_machine::{Button, Machine, Pad, encode_png};
use rivet_project::{MANIFEST, Target, Unsaved};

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
    let pictures = Target::ALL.map(|target| {
        let mut machine = machine(source, files, target);
        for frame in 0..frames {
            machine.step([pad(frame), Pad(0)]).expect("it runs");
        }
        bright(machine.as_ref())
    });
    let lit = pictures[0].iter().filter(|p| **p).count();
    assert!(lit > 10, "only {lit} pixels are bright on the PC");
    for (target, picture) in Target::ALL.iter().zip(&pictures).skip(1) {
        if let Some(what) = difference(&pictures[0], picture) {
            panic!("{} differs from the PC: {what}", target.title());
        }
    }
}

/// A manifest that gives letters so many tiles.
fn letters(tiles: u16, file: &str) -> (String, Vec<u8>) {
    let file = match file {
        "" => String::new(),
        name => format!("file = \"{name}\""),
    };
    let text = format!("title = \"Test\"\n[font]\nletters = {tiles}\n{file}");
    (MANIFEST.into(), text.into())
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
    let source = format!(
        "{SHOW}
        let mut a: fix = 3.75; let mut b: fix = -1.3; let mut n: i32 = -100007;
        let mut s: i16 = -7; let mut u: u16 = 50000; let mut c: u8 = 200;
        let T: [i16; 4] = [5, -6, 700, -8000];
        on start {{
            bits(a * b); bits(a / b); bits(b / a); bits(a + b); bits(-a - b); bits(a * 0.1);
            show(n / 7); show(n % 7); show(n * 31); show(n >> 3); show(n << 2);
            show((s / 2) as i32); show((s % 3) as i32); show((s >> 1) as i32); show((s * s) as i32);
            show((u / 7) as i32); show((u % 7) as i32); show((u + 20000) as i32); show((u >> 5) as i32);
            show((c + 100) as i32); show((c / 9) as i32); show((c ^ 0x55) as i32);
            show(s as u16 as i32); show(c as i16 as i32); show(u as i16 as i32); show(b as i32);
            show((a > b) as i32); show((s < 3) as i32); show((u > 3) as i32); show((n >= -100007) as i32);
            for i in 0..4 {{ show(T[i] as i32); }}
            bits(sin(20)); bits(cos(100)); show(random(1000) as i32); show(random(7) as i32);
            show(n.abs()); show(s.max(-3) as i32); show(a.min(1.5) as i32); show((1 / s.max(0)) as i32);
        }}"
    );
    same_everywhere(&source, 60, |_| Pad(0));
}

#[test]
fn entities_and_events_are_the_same() {
    let source = format!(
        "{SHOW}
        struct Hp {{ n: i32 = 3, step: fix = 0.5 }} struct Marked;
        let mut sum: i32 = 0;
        fn gone(n: i32, by: u8);
        on gone(n, by) {{ sum += n * by as i32; }}
        on gone(n, by) {{ sum += 1; }}
        on start {{
            for i in 0..40 {{ spawn(Hp {{ n: i as i32 * 3 }}, Pos {{ x: i as fix, y: 0.0 }}); }}
            for (e: Entity, h: mut Hp) {{
                if h.n % 2 == 0 {{ e.add(Marked); }}
                if h.n % 5 == 0 {{ gone(h.n, 3); e.despawn(); }}
                h.step *= 1.5;
            }}
            show(sum);
            let mut n: i32 = 0;
            for (Hp, Marked) {{ n += 1; }} show(n); n = 0;
            for (h: Hp, p: Pos, !Marked) {{ n += h.n + (p.x * h.step) as i32; }} show(n); n = 0;
            for i in 0..20 {{ if spawn(Marked) != none {{ n += 1; }} }}
            for (Marked) {{ n += 100; }} show(n);
        }}"
    );
    same_everywhere(&source, 60, |_| Pad(0));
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
    // Shift counts and widths that the backends have short ways for, summed up
    // over values from the whole range.
    let shifts: String = (1..16)
        .map(|n| {
            format!(
                "sum = 0; for i in 0..200 {{ s = i * 331;
                    sum = sum * 3 + (s >> {n}) as i32 + ((s >> {n}) as u8) as i32
                        + ((s as u16 >> {n}) as u8) as i32; }} show(sum);"
            )
        })
        .collect();
    let source = format!(
        "{SHOW}
        let mut s: i16 = 0; let mut sum: i32 = 0;
        let mut a: [u8; 4] = [0, 1, 200, 255]; let mut b: [u8; 4] = [255, 128, 3, 0];
        let mut out: [u8; 4] = [7; 4];
        on start {{
            {shifts}
            for i in 0..4 {{
                let p = a[i]; let q = b[3 - i];
                show((p as u16 * q as u16) as i32); show((p as i16 * q as i16) as i32);
                show((p * q) as i32);
                out[i] = ((p as u16 * q as u16 + 999) >> 8) as u8;
                out[3 - i] = (out[i] as i16 - 300) as u8;
            }}
            for i in 0..4 {{ show(out[i] as i32); }}
        }}"
    );
    same_everywhere(&source, 120, |_| Pad(0));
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
fn letters_of_their_own_width_are_the_same() {
    let source = "
        let LINES: [text; 4] = [\"Will it fill the little inn?\", \"WIMMIW (0123456789) <~>\",
            \"iiiiiiiiiiiiiiiiiiiiiiiiiiiiii\", \"Quick, jump! 'Tis a wyvern.\"];
        on start {
            // Every place in a tile, on both playfields and over the edge of the map.
            for i in 0..8 {
                front.write(i * 9 + 3, i + 1, LINES[i & 3]);
                if i & 1 == 0 { back.write(100 - i, i + 10, \"behind\"); }
            }
            front.write(500, 9, \"wrap\");
            back.write(-20, 9, \"wrap\");
        }
        system show {
            // Freed and taken again and again, and drawn over without clearing.
            front.fill(0, 20, 12, 1, blank);
            front.write(screen.ticks as i16 & 7, 20, \"again\");
            front.write(8, 22, if screen.ticks & 1 == 0 { \"MMMM\" } else { \"ii!l\" });
            let end = front.write(8, 24, \"ends here\");
            front.write_letter(end, 24, if end - 8 == \"ends here\".width() { 33 } else { 63 });
            if screen.ticks > 40 {
                front.fill(0, 20, 12, 3, blank);
                front.write(5, 21, \"still\");
            }
        }";
    let files = Unsaved::from([letters(256, "")]);
    same_with(&files, source, 80, |_| Pad(0));
}

#[test]
fn more_text_than_there_are_tiles_loses_the_oldest() {
    let source = "on start { for i in 0..6 { front.write(8, i * 2 + 1, \"MMMM\"); } }";
    let files = Unsaved::from([letters(10, "")]);
    same_with(&files, source, 60, |_| Pad(0));
    let mut machine = machine(source, &files, Target::Pc);
    for _ in 0..3 {
        machine.step([Pad(0); 2]).expect("it runs");
    }
    let picture = bright(machine.as_ref());
    let shown = |x: usize, y: usize| {
        (y * 8..y * 8 + 8).any(|row| picture[row * WIDTH..][x * 8..x * 8 + 8].contains(&true))
    };
    // Ten tiles: the last two lines, and the half before them.
    let tiles = [1, 3, 5, 7, 9, 11].map(|y| (1..5).filter(|x| shown(*x, y)).count());
    assert_eq!(tiles, [0, 0, 0, 2, 4, 4]);
}

/// A font of bars, narrow and wide, in the seven colours every machine shows
/// alike: more than two bit planes hold.
fn colourful_font() -> Vec<u8> {
    let pixels = (0..128 * 48_usize).flat_map(|i| {
        let (x, y) = (i % 128, i / 128);
        let letter = y / 8 * 16 + x / 8;
        let ink = letter > 0 && (1..2 + letter % 7).contains(&(x % 8)) && y % 8 < 7;
        let colour = if ink { 1 + (letter + y) % 7 } else { 0 };
        let part = |bit: usize| if colour >> bit & 1 == 1 { 255 } else { 0 };
        [part(0), part(1), part(2), 255]
    });
    let pixels: Vec<u8> = pixels.collect();
    encode_png(128, 48, &pixels).expect("a picture")
}

/// Which of red, green and blue are on in each pixel of the left 256 columns.
fn colours(machine: &dyn Machine) -> Vec<[bool; 3]> {
    let width = machine.size().0 as usize;
    let rows = machine.picture().chunks(width * 4).take(HEIGHT);
    let pixels = rows.flat_map(|row| row[..WIDTH * 4].chunks(4));
    pixels.map(|p| [0, 1, 2].map(|i| p[i] > 128)).collect()
}

#[test]
fn letters_of_many_colours_are_the_same() {
    let source = "on start { for i in 0..8 { front.write(i * 9 + 3, i + 1, \"Colour, all\"); } }";
    let pictures = Target::ALL.map(|target| {
        let font = ("many.png".into(), colourful_font());
        let files = Unsaved::from([font, letters(90, "many.png")]);
        let mut machine = machine(source, &files, target);
        for _ in 0..60 {
            machine.step([Pad(0); 2]).expect("it runs");
        }
        colours(machine.as_ref())
    });
    let shown: BTreeSet<_> = pictures[0].iter().collect();
    assert_eq!(shown.len(), 8, "all colours and the paper");
    for (target, picture) in Target::ALL.iter().zip(&pictures).skip(1) {
        let wrong = (0..picture.len()).find(|&i| picture[i] != pictures[0][i]);
        assert_eq!(wrong, None, "a pixel differs on {}", target.title());
    }
}

/// The bars again, and below some of them more bars in a second half.
fn font_with_tails() -> Vec<u8> {
    let pixels = (0..128 * 96_usize).flat_map(|i| {
        let (x, y) = (i % 128, i / 128);
        let letter = y / 8 * 16 + x / 8;
        let long = letter < 96 || letter % 3 == 0;
        let ink = letter % 96 > 0 && long && (1..2 + letter % 7).contains(&(x % 8)) && y % 8 < 7;
        [if ink { 255 } else { 0 }, 0, 0, 255]
    });
    encode_png(128, 96, &pixels.collect::<Vec<u8>>()).expect("a picture")
}

#[test]
fn letters_with_tails_are_the_same() {
    let source = "let LINES: [text; 2] = [\"abcdefghijklmnop\", \"ponmlk jih, gfedcba\"];
        on start { for i in 0..8 { front.write(i * 9 + 3, i * 2 + 1, LINES[i & 1]); } }
        system change {
            // Tails must go when other letters come.
            front.write(9 + screen.ticks as i16 % 5, 20, LINES[screen.ticks as i16 >> 2 & 1]);
            if screen.ticks > 40 { front.write(12, 1, \"aaaaaaaaaaaa\"); }
        }";
    let pictures = Target::ALL.map(|target| {
        let font = ("tails.png".into(), font_with_tails());
        let files = Unsaved::from([font, letters(200, "tails.png")]);
        let mut machine = machine(source, &files, target);
        let mut early = Vec::new();
        for frame in 0..90 {
            machine.step([Pad(0); 2]).expect("it runs");
            if frame == 30 {
                early = colours(machine.as_ref());
            }
        }
        let line = 16 * WIDTH;
        let late = colours(machine.as_ref())[..line].to_vec();
        assert_ne!(early[..line], late, "the first line changes");
        // From the third on, nothing changes but line 20.
        let ink = |rows: &[[bool; 3]]| rows.iter().any(|p| p[0]);
        assert!(ink(&early[8 * WIDTH..16 * WIDTH]), "it has letters");
        assert!(ink(&early[16 * WIDTH..24 * WIDTH]), "and tails below");
        (early[line..160 * WIDTH].to_vec(), late)
    });
    for (target, picture) in Target::ALL.iter().zip(&pictures).skip(1) {
        assert!(
            picture == &pictures[0],
            "a pixel differs on {}",
            target.title()
        );
    }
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
    for target in Target::ALL {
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
fn text_that_changes_all_the_time_keeps_no_row_back() {
    // More tiles every frame than a blank can take, and a row that waits.
    let source = "let mut turns: u16 = 0;
        system flood {
            for y in 0..6 {
                front.fill(0, y, 32, 1, blank);
                front.write(screen.ticks as i16 & 7, y, \"MMMMMMMMMMMMMMMMMMMMMMMM\");
            }
            turns += 1;
            if turns == 4 { front.text(1, 20, \"MMMM\"); }
        }";
    let files = Unsaved::from([letters(256, "")]);
    for target in Target::ALL {
        let mut machine = machine(source, &files, target);
        for _ in 0..120 {
            machine.step([Pad(0); 2]).expect("it runs");
        }
        let row = &bright(machine.as_ref())[20 * 8 * WIDTH..21 * 8 * WIDTH];
        assert!(row.contains(&true), "the row waits on {}", target.title());
    }
}

#[test]
fn ticks_and_sound_run_on_every_machine() {
    let sounds = "music M { speed: 6, track { instrument: lead, volume: 12, notes: \"A4 C5\" } }";
    let files = Unsaved::from([("src/sound.snd".into(), sounds.into())]);
    let source = "on start { play_music(M); }
        system count { front.number(1, 1, screen.ticks as i32, 5); }";
    for target in Target::ALL {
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
