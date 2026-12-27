//! Sprites whose frames are sent when they are drawn, seen on every machine.

mod common;

use common::machine;
use rivet_machine::{Machine, Pad, encode_png};
use rivet_project::{MANIFEST, Target, Unsaved};
use rivet_sample::Wave;

/// A sheet of `frames` frames side by side, each of white dots on black that are like
/// no other's and look different from every side. `seed` makes another sheet.
fn sheet(width: usize, height: usize, frames: usize, seed: usize) -> Vec<u8> {
    let mut rgba = Vec::new();
    for at in 0..width * frames * height {
        let (x, y) = (at % (width * frames), at / (width * frames));
        let (frame, x) = (x / width, x % width);
        // Mixes the bits of the place, the frame and the seed (Knuth's multiplier).
        let place = (seed * 64 + frame) * 4096 + y * 64 + x;
        let on = (place as u32).wrapping_mul(2_654_435_769).rotate_left(11) & 0x700 > 0x300;
        rgba.extend(if on { [255; 4] } else { [0, 0, 0, 255] });
    }
    encode_png((width * frames) as u32, height as u32, &rgba).expect("a picture")
}

/// What is white in the part of the screen that all machines show.
fn seen(machine: &dyn Machine) -> Vec<bool> {
    let width = machine.size().0 as usize;
    let rows = machine.picture().chunks(width * 4).take(224);
    let pixels = rows.flat_map(|row| row[..256 * 4].chunks(4));
    pixels.map(|pixel| pixel[0] > 128).collect()
}

fn step(machine: &mut dyn Machine) {
    machine.step([Pad(0); 2]).expect("it runs");
}

/// The first `frames` pictures of `source` from the one on that shows something: a
/// console takes some time before it.
fn played(source: &str, files: &Unsaved, target: Target, frames: usize) -> Vec<Vec<bool>> {
    let mut machine = machine(source, files, target);
    let pictures = std::iter::repeat_with(|| {
        step(machine.as_mut());
        seen(machine.as_ref())
    });
    let shown = pictures
        .take(frames + 60)
        .skip_while(|p| !p.contains(&true));
    let pictures: Vec<_> = shown.take(frames).collect();
    assert_eq!(pictures.len(), frames, "{} shows them", target.title());
    pictures
}

/// Runs `source` for `frames` frames, and compares each of them with the PC's: what is
/// missing, wrong or late by a single frame makes them differ.
fn same_everywhere(source: &str, files: &Unsaved, frames: usize) {
    let pc = played(source, files, Target::Pc, frames);
    let changes = pc.windows(2).filter(|two| two[0] != two[1]).count();
    assert!(changes > frames / 8, "{changes} pictures differ");
    for target in [Target::MegaDrive, Target::Snes] {
        let own = played(source, files, target, frames);
        for (frame, (own, pc)) in own.iter().zip(&pc).enumerate() {
            let wrong = (0..pc.len()).filter(|&i| own[i] != pc[i]);
            let places: Vec<_> = wrong.map(|i| (i % 256, i / 256)).collect();
            assert!(
                places.is_empty(),
                "frame {frame} on {}: {} pixels, from {:?}",
                target.title(),
                places.len(),
                places[0]
            );
        }
    }
}

fn files(sheets: &[(&str, Vec<u8>)]) -> Unsaved {
    let entry = |(name, file): &(&str, Vec<u8>)| ((*name).into(), file.clone());
    sheets.iter().map(entry).collect()
}

#[test]
fn every_frame_is_as_on_pc() {
    // Flipped, over all four edges, off the screen, and more often than there are rooms.
    let source = r#"
        let HERO = image("hero.png", 24, 32, 3);
        let STAR = image("star.png", 8, 8, 2);
        let FOE = image("foe.png", 16, 16);
        let mut time: u16 = 0;
        system show {
            time += 1;
            let t = time as i16;
            let walk = (time / 3 % 12) as u8;
            screen.draw(HERO, walk, t * 2 - 40, 60, 0);
            screen.draw(HERO, (walk + 5) % 12, 100, t * 3 - 60, 1);
            screen.draw(HERO, walk, 200, 180 - t, 3);
            screen.draw(HERO, (walk + 1) % 12, 400, 60, 0);
            screen.draw(HERO, (walk + 2) % 12, 60, -32, 0);
            screen.draw(HERO, (walk + 3) % 12, -24, 60, 0);
            for i in 0..4 { screen.draw(STAR, (time / 2 % 9) as u8, 250 - t + 9 * i as i16, 10, 0); }
            screen.draw(STAR, 8, 5, 215, 2);
            screen.draw(FOE, (time / 8 % 4) as u8, 120, 100, 0);
        }
    "#;
    let files = files(&[
        ("hero.png", sheet(24, 32, 12, 0)),
        ("star.png", sheet(8, 8, 9, 1)),
        ("foe.png", sheet(16, 16, 4, 2)),
    ]);
    same_everywhere(source, &files, 150);
}

#[test]
fn rooms_stay_through_a_change_of_stage() {
    // The hero is in both stages, the wolf in one and the boat in the other: these two
    // may have their rooms in the same place. Each stage is entered twice.
    let source = r#"
        let HERO = image("hero.png", 24, 32, 2);
        let WOLF = image("wolf.png", 32, 24, 2);
        let BOAT = image("boat.png", 32, 24, 2);
        let LAND = tiles("land.png");
        let WATER = tiles("water.png");
        let FIELD = stage(HERO, WOLF, LAND);
        let LAKE = stage(HERO, BOAT, WATER);
        let mut time: u16 = 0;
        fn both(lake: bool) {
            for i in 0..4 { back.put(2 + i, 20, if lake { WATER.at(i) } else { LAND.at(i) }); }
        }
        on start { both(false); }
        system show {
            time += 1;
            let lake = time / 25 % 2 == 1;
            let walk = (time / 4 % 6) as u8;
            screen.draw(HERO, walk, 20 + (time % 50) as i16, 40, 0);
            if time % 25 == 0 {
                if lake { screen.stage(LAKE); } else { screen.stage(FIELD); }
                both(lake);
            }
            // The one that is not there is not drawn.
            screen.draw(WOLF, walk, 100, 100, 1);
            screen.draw(BOAT, walk, 160, 100, 0);
            screen.draw(HERO, 5 - walk, 100, 40, 2);
        }
    "#;
    let files = files(&[
        ("hero.png", sheet(24, 32, 6, 3)),
        ("wolf.png", sheet(32, 24, 6, 4)),
        ("boat.png", sheet(32, 24, 6, 5)),
        ("land.png", sheet(32, 8, 1, 6)),
        ("water.png", sheet(32, 8, 1, 7)),
    ]);
    // More stages than one or three registers have bits lie between them.
    for others in [40, 100] {
        let others: String = (0..others)
            .map(|n| format!("let OTHER_{n} = stage(HERO, LAND);\n"))
            .collect();
        shows_the_same(&source.replace("let LAKE", &(others + "let LAKE")), &files);
    }
}

/// Compares the pictures of the consoles with the PC's, but not when they come: loading
/// takes the consoles time, in which the screen is dark or stays.
fn shows_the_same(source: &str, files: &Unsaved) {
    let pc = distinct(played(source, files, Target::Pc, 90));
    for target in [Target::MegaDrive, Target::Snes] {
        let own = distinct(played(source, files, target, 90));
        let seen: Vec<_> = own.iter().filter(|p| p.contains(&true)).collect();
        assert!(seen.len() > 20, "{}", target.title());
        for (number, (own, pc)) in seen.iter().zip(&pc).enumerate() {
            assert!(*own == pc, "picture {number} on {}", target.title());
        }
    }
}

/// Whether two pictures are the same but for one pixel. A Mega Drive whose program
/// divides may send the colour of a line late, which shows as a dot, with or without
/// frames to send. A wrong frame is far more.
fn alike(one: &[bool], other: &[bool]) -> bool {
    one.iter().zip(other).filter(|(a, b)| a != b).count() <= 1
}

/// The pictures without those that are as the one before.
fn distinct(mut pictures: Vec<Vec<bool>>) -> Vec<Vec<bool>> {
    pictures.dedup_by(|one, before| alike(one, before));
    pictures
}

/// Eight sprites of 32x32 pixels that change `together` at once every sixth frame, and
/// one that moves, so that every picture differs from the last.
fn crowd(together: usize) -> (String, Unsaved) {
    let mut source = String::from("let DOT = image(\"dot.png\", 8, 8);\n");
    let mut shown = String::new();
    let mut entries = vec![("dot.png".into(), sheet(8, 8, 1, 30))];
    for i in 0..8 {
        source += &format!("let C{i} = image(\"c{i}.png\", 32, 32, 2);\n");
        let turn = i / together;
        shown += &format!(
            "screen.draw(C{i}, ((time + {turn}) / 6 % 6) as u8, {}, {}, 0);\n",
            i % 4 * 40,
            i / 4 * 40,
        );
        entries.push((format!("c{i}.png"), sheet(32, 32, 6, 10 + i)));
    }
    source += &format!(
        "let mut time: u16 = 0;
         system show {{ time += 1; screen.draw(DOT, 0, time as i16, 200, 0); {shown} }}"
    );
    (source, entries.into_iter().collect())
}

/// How many of the first `frames` blanks after the first picture show the last picture
/// again. The others are like the PC's one after the other.
fn late(source: &str, files: &Unsaved, target: Target, frames: usize) -> usize {
    let pc = played(source, files, Target::Pc, frames);
    let own = played(source, files, target, frames);
    let shown = distinct(own);
    for (number, (own, pc)) in shown.iter().zip(&pc).enumerate() {
        assert!(alike(own, pc), "picture {number} on {}", target.title());
    }
    frames - shown.len()
}

#[test]
fn what_a_blank_cannot_send_makes_a_frame_late() {
    // A frame costs 20 of the 160 that a Mega Drive's blank has, and 22 of the Super
    // Nintendo's 120. In 60 blanks 52 pictures and 8 changes fit if each takes one more.
    for (target, together, expected) in [
        (Target::MegaDrive, 2, 0),
        (Target::MegaDrive, 8, 0),
        (Target::Snes, 2, 0),
        (Target::Snes, 5, 0),
        (Target::Snes, 8, 8),
    ] {
        let (source, files) = crowd(together);
        let late = late(&source, &files, target, 60);
        assert_eq!(late, expected, "{together} on {}", target.title());
    }
}

#[test]
fn letters_and_lines_go_up_with_the_frames() {
    let source = r#"
        let HERO = image("hero.png", 32, 32, 3);
        let SKY: gradient = gradient(0, color(0, 0, 80), 223, color(60, 0, 0));
        let mut time: u16 = 0;
        on start { screen.gradient(SKY, 0); }
        system show {
            time += 1;
            front.write_number(3, 20, (time % 1000) as i32);
            for i in 0..3 { screen.draw(HERO, ((time + i as u16) % 12) as u8, 40 * i, 40, 0); }
        }
    "#;
    let mut files = files(&[("hero.png", sheet(32, 32, 12, 8))]);
    let manifest = "title = \"Test\"\n[font]\nletters = 100\n";
    files.insert(MANIFEST.into(), manifest.into());
    same_everywhere(source, &files, 100);
}

#[test]
fn a_canvas_gets_there_beside_the_frames() {
    let source = r#"
        let HERO = image("hero.png", 64, 64, 2);
        let mut time: u16 = 0;
        system show {
            time += 1;
            if time < 80 {
                canvas.clear();
                canvas.rect(8, 8, 10 + (time % 60) as i16, 50, 1);
                front.canvas(0, 0);
            }
            let walk = if time < 100 { time % 6 } else { 3 };
            screen.draw(HERO, walk as u8, 120, 100, 0);
        }
    "#;
    let mut files = files(&[("hero.png", sheet(64, 64, 6, 9))]);
    let manifest = "title = \"Test\"\n[canvas]\nwidth = 96\nheight = 96\ninks = [\"#ffffff\"]\n";
    files.insert(MANIFEST.into(), manifest.into());
    let pictures = |target| played(source, &files, target, 200).pop();
    let pc = pictures(Target::Pc);
    for target in [Target::MegaDrive, Target::Snes] {
        assert!(pictures(target) == pc, "{}", target.title());
    }
}

#[test]
fn late_frames_disturb_nothing_else() {
    // Recordings, for which the Z80 reads the ROM too, music that is played at blanks,
    // lines of their own, letters and cells, while more frames change than fit.
    let (crowd, mut files) = crowd(8);
    let sounds = "
        instrument HELD { sample { file: \"held.wav\" } }
        music TUNE { speed: 2, track { instrument: HELD, volume: 12, notes: \"A4 C5 E5 -\" }
                     track { instrument: bass, volume: 12, notes: \"A2 - E2 -\" } }";
    // The sky changes where the program waits: a Mega Drive that computes may be late with
    // the colour of a line, and show it as a dot, with or without frames to send.
    let extra = r#"
        let SKY: gradient = gradient(112, color(0, 0, 80), 223, color(60, 0, 0));
        on start { screen.gradient(SKY, 0); play_music(TUNE); }
        system tell {
            front.write_number(3, 20, (time % 1000) as i32);
            back.put((time % 32) as i16, 22, letter(65 + (time % 26) as u8));
        }
    "#;
    let wave = Wave {
        rate: 22_000,
        samples: (0..22_000).map(|i| (i % 50 * 400) as i16).collect(),
        root: Some(69 * 16),
        repeat: Some(11_000),
    };
    files.insert("held.wav".into(), wave.to_bytes());
    files.insert("src/sound.snd".into(), sounds.into());
    let manifest = "title = \"Test\"\n[font]\nletters = 100\n";
    files.insert(MANIFEST.into(), manifest.into());
    let source = crowd + extra;
    for (target, expected) in [(Target::MegaDrive, 8), (Target::Snes, 8)] {
        let late = late(&source, &files, target, 60);
        assert_eq!(late, expected, "{}", target.title());
    }
}

/// `large` sprites of 32x32 pixels and `small` ones of 16x16 below line 100, all with
/// another frame in every picture, and `more` for the system that draws them.
fn busy(large: usize, small: usize, more: &str) -> (String, Unsaved) {
    let mut source = String::from("let mut time: u16 = 0;\n");
    let mut shown = String::new();
    let mut files = Unsaved::new();
    for i in 0..large + small {
        let size = if i < large { 32 } else { 16 };
        source += &format!("let C{i} = image(\"c{i}.png\", {size}, {size}, 2);\n");
        let (x, y) = (i % 4 * 40, 100 + i / 4 * 40);
        shown += &format!("screen.draw(C{i}, (time % 6) as u8, {x}, {y}, 0);\n");
        files.insert(format!("c{i}.png"), sheet(size, size, 6, 10 + i));
    }
    source += &format!("system show {{ time += 1; {shown} {more} }}");
    (source, files)
}

#[test]
fn colours_are_in_time_beside_as_many_frames_as_fit() {
    let (source, files) = busy(8, 0, "screen.fade(15 - (time % 2) as u8);");
    assert_eq!(late(&source, &files, Target::MegaDrive, 60), 0);
}

#[test]
fn frames_that_fill_every_blank_do_not_hold_up_cells() {
    // The scroll of the lines goes up before the cells too.
    let more = "back.wave(0, 224, SWAY, 0); front.wave(0, 224, SWAY, 0);
        if time == 20 { for x in 0..20 { back.put(x, 2, letter(65)); } }";
    let (source, files) = busy(8, 0, more);
    let source = format!("let SWAY: wave = wave(3, 32);\n{source}");
    let pc = played(&source, &files, Target::Pc, 60);
    let own = distinct(played(&source, &files, Target::MegaDrive, 60));
    // The cells may come a picture late, and make the next one late.
    assert!(own.len() >= 59, "{} pictures", own.len());
    let wrong = own.iter().zip(&pc).filter(|(own, pc)| !alike(own, pc));
    assert!(wrong.count() <= 1);
}

#[test]
fn a_cell_that_fits_beside_the_frames_makes_none_late() {
    let cell = "front.put(3, 3, letter(65 + (time % 9) as u8));";
    for (large, small, more) in [
        (8, 0, "screen.fade(15 - (time % 2) as u8);"),
        (6, 1, "back.wave(0, 224, SWAY, 0);"),
    ] {
        let (source, files) = busy(large, small, &format!("{more} {cell}"));
        let source = format!("let SWAY: wave = wave(3, 32);\n{source}");
        let late = late(&source, &files, Target::MegaDrive, 60);
        assert_eq!(late, 0, "{more}");
    }
}

/// `busy` with a canvas of 96x96 pixels.
fn busy_canvas(large: usize, small: usize, more: &str) -> (String, Unsaved) {
    let (source, mut files) = busy(large, small, more);
    let manifest = "title = \"Test\"\n[canvas]\nwidth = 96\nheight = 96\ninks = [\"#ffffff\"]\n";
    files.insert(MANIFEST.into(), manifest.into());
    (source, files)
}

#[test]
fn frames_that_fill_every_blank_do_not_hold_up_a_canvas() {
    let more = "if time == 5 { canvas.rect(0, 0, 96, 96, 1); front.canvas(0, 0); }";
    // A large one costs 20 of the 160 on a Mega Drive, and 22 of the Super Nintendo's
    // 120, where a small one costs 8.
    for (target, large, small) in [
        (Target::MegaDrive, 7, 0),
        (Target::MegaDrive, 8, 0),
        (Target::Snes, 4, 0),
        (Target::Snes, 5, 0),
        (Target::Snes, 4, 4),
    ] {
        let (source, files) = busy_canvas(large, small, more);
        let last = played(&source, &files, target, 40).pop().expect("pictures");
        let canvas = last.chunks(256).take(96).flat_map(|row| &row[..96]);
        let title = target.title();
        assert!(
            canvas.copied().all(|white| white),
            "{large}+{small} {title}"
        );
    }
}

#[test]
fn a_canvas_that_gets_on_makes_no_frame_late() {
    let more = "if canvas.ready() { canvas.clear(); front.canvas(0, 0); }";
    for (target, large) in [(Target::MegaDrive, 7), (Target::Snes, 5)] {
        let (source, files) = busy_canvas(large, 0, more);
        assert_eq!(late(&source, &files, target, 60), 0, "{}", target.title());
    }
}
