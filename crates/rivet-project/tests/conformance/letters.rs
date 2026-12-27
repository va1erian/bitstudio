//! Letters of their own width look the same on every machine.

use std::collections::BTreeSet;

use rivet_machine::{Machine, Pad, encode_png};
use rivet_project::{MANIFEST, Target, Unsaved};
use rivet_sample::Wave;

use super::common::machine;
use super::{HEIGHT, WIDTH, bright, same_with};

/// A manifest that gives letters so many tiles.
fn letters(tiles: u16, file: &str) -> (String, Vec<u8>) {
    let file = match file {
        "" => String::new(),
        name => format!("file = \"{name}\""),
    };
    let text = format!("title = \"Test\"\n[font]\nletters = {tiles}\n{file}");
    (MANIFEST.into(), text.into())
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
    let pictures = Target::FLAT.map(|target| {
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
    for (target, picture) in Target::FLAT.iter().zip(&pictures).skip(1) {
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
    let pictures = Target::FLAT.map(|target| {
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
    for (target, picture) in Target::FLAT.iter().zip(&pictures).skip(1) {
        assert!(
            picture == &pictures[0],
            "a pixel differs on {}",
            target.title()
        );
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
    for target in Target::FLAT {
        let mut machine = machine(source, &files, target);
        for _ in 0..120 {
            machine.step([Pad(0); 2]).expect("it runs");
        }
        let row = &bright(machine.as_ref())[20 * 8 * WIDTH..21 * 8 * WIDTH];
        assert!(row.contains(&true), "the row waits on {}", target.title());
    }
}

#[test]
fn a_letter_that_changes_all_the_time_keeps_no_other_back() {
    // The words take the last tiles and the first ones, and in every frame one of
    // their ends is drawn again.
    for column in [0, 7] {
        let source = format!(
            "on start {{
                for y in 0..9 {{ front.write(0, y, \"MMMMMMMMMMMMMMMMMMMMMMMMMMMM\"); }}
                front.fill(0, 0, 32, 9, blank);
                front.write(0, 20, \"MMMMMMMM\");
            }}
            system change {{ front.write({column} * 8, 20, \"M\"); }}"
        );
        let files = Unsaved::from([letters(256, "")]);
        same_with(&files, &source, 120, |_| Pad(0));
    }
}

/// A recording to play: a Mega Drive program with one does more in its vertical
/// interrupt than one without.
fn recording() -> Vec<u8> {
    let wave = Wave {
        rate: 22_000,
        samples: (0..400).map(|i| (i % 40 * 800) as i16).collect(),
        root: Some(69 * 16),
        repeat: None,
    };
    wave.to_bytes()
}

/// Two pages of far more letters than a blank sends, `pause` frames between their
/// parts; `rest` frames after each line, a page is drawn with all the time there is.
fn page(target: Target, pause: u16, rest: u16) -> Vec<u8> {
    let source = format!(
        "let LINES: [text; 4] = [\"Firepot, Herb and Moon Dew: 2\", \"Emberblade (+12) More... efg\",
            \"Home Bell, Dagger, Iron Key\", \"The quick wyvern jumps @ 9!\"];
        fn draw(from: u16, to: u16) {{
            for y in from..to {{
                front.write((y * 3) as i16 & 15, y as i16 + 1, LINES[y & 3]);
                if {rest} > 0 {{ wait({rest}); }}
            }}
        }}
        on start {{
            play_music(TUNE);
            // Only a blank after the first frame may interrupt.
            wait(1);
            draw(0, 6);
            if {pause} > 0 {{ wait({pause}); }}
            draw(6, 12);
            if {pause} > 0 {{ wait({pause}); }}
            draw(12, 26);
        }}"
    );
    let sounds = "instrument HELD { sample { file: \"held.wav\" } }
        music TUNE { speed: 60, track { instrument: HELD, volume: 9, notes: \"A4 -\" } }";
    let files = Unsaved::from([
        letters(256, ""),
        ("src/sound.snd".into(), sounds.into()),
        ("held.wav".into(), recording()),
    ]);
    let mut machine = machine(&source, &files, target);
    for _ in 0..200 {
        machine.step([Pad(0); 2]).expect("it runs");
    }
    machine.picture().to_vec()
}

#[test]
fn letters_drawn_in_late_frames_are_those_drawn_slowly() {
    for target in [Target::MegaDrive, Target::Snes] {
        let slow = page(target, 0, 2);
        for pause in 0..10 {
            let wrong = page(target, pause, 0)
                .chunks(4)
                .zip(slow.chunks(4))
                .filter(|(a, b)| a != b)
                .count();
            assert_eq!(wrong, 0, "pixels with pause {pause} on {}", target.title());
        }
    }
}
