//! Stages of 3D projects: what each has is shown on both machines, however large it is, and
//! what it does not have on neither.

use std::fmt::Write as _;

use rivet_machine::{Machine, Pad, encode_png};
use rivet_project::{Game, Target, Unsaved};

use crate::common::{game, machine, project};
use crate::levels;
use crate::nintendo::looks_like;
use crate::{ALIKE, alike};

/// The points along each side of a hill.
const SIDE: usize = 30;

/// Two stages with a hill and a picture each, and a crate that is always there.
const NAMES: &str = "let RED = mesh(\"red.mesh\"); let BLUE = mesh(\"blue.mesh\");
    let SUNSET = texture(\"sunset.png\"); let NIGHT = texture(\"night.png\");
    let CRATE = mesh(\"models/crate.mesh\"); let TREE = texture(\"gfx/tree.png\");
    let DAY_STAGE = stage(RED, SUNSET); let NIGHT_STAGE = stage(NIGHT, BLUE);
    let WHITE = color(255, 255, 255);";

/// Shows all there is, and says so once a stage has been there for a while. Each comes
/// twice.
const TOUR: &str = "let mut tick: u16 = 0; let mut turn: u8 = 0;
    system tour {
        tick += 1;
        if tick == 8 { log(turn as i32); }
        if tick == 12 {
            tick = 0; turn += 1;
            screen.stage(if turn % 2 == 1 { NIGHT_STAGE } else { DAY_STAGE });
        }
        screen.draw(SUNSET, 0, 0, 0, WHITE);
        screen.draw(NIGHT, 0, 160, 0, WHITE);
        screen.draw(TREE, 0, 136, 20, WHITE);
        space.draw(RED, vec(-3.0, -2.0, 8.0), 0, 0, 0, WHITE);
        space.draw(BLUE, vec(3.0, -2.0, 8.0), 0, 0, 0, WHITE);
        space.draw(CRATE, vec(0.0, -3.0, 8.0), 0, 0, 0, WHITE);
    }";

/// A hill with a texture, which takes about 50 KiB of a console's memory.
fn hill(texture: &str) -> String {
    let mut text = format!("texture skin {texture}\n");
    let along = |n: usize| n as f64 * 4.0 / (SIDE - 1) as f64 - 2.0;
    for (row, column) in (0..SIDE * SIDE).map(|n| (n / SIDE, n % SIDE)) {
        let (x, z) = (along(column), -along(row));
        let y = 2.0 - (x * x + z * z) / 4.0;
        let _ = writeln!(text, "point p{row}_{column} {x:.3} {y:.3} {z:.3}");
    }
    let last = SIDE - 1;
    for (row, column) in (0..last * last).map(|n| (n / last, n % last)) {
        text += "face";
        for (down, right) in [(1, 0), (1, 1), (0, 1), (0, 0)] {
            let (row, column) = (row + down, column + right);
            let _ = write!(text, " p{row}_{column}:{},{}", column * 4, row * 3);
        }
        text += " texture=skin\n";
    }
    text
}

/// A picture of 160x120 with as many shades of a colour as it is told.
fn shades(color: [usize; 3], count: usize) -> Vec<u8> {
    let pixel = |at: usize| {
        let shade = (at % 160 * 7 + at / 160 * 3) % count * 224 / count + 31;
        color.map(|part| (part * shade) as u8)
    };
    let pixels = (0..160 * 120).flat_map(|at| {
        let [red, green, blue] = pixel(at);
        [red, green, blue, 255]
    });
    encode_png(160, 120, &pixels.collect::<Vec<u8>>()).expect("a picture")
}

fn files() -> Unsaved {
    let mut files = levels::files();
    files.insert("red.mesh".into(), hill("sunset.png").into());
    files.insert("blue.mesh".into(), hill("night.png").into());
    files.insert("sunset.png".into(), shades([1, 0, 0], 15));
    files.insert("night.png".into(), shades([0, 0, 1], 28));
    files
}

/// What a machine shows each time that the program says something.
fn shown(machine: &mut dyn Machine, times: usize) -> Vec<Vec<[u8; 4]>> {
    let mut pictures = Vec::new();
    for _ in 0..1500 {
        machine.step([Pad(0); 2]).expect("it runs");
        if !machine.take_log().is_empty() {
            pictures.push(machine.picture().as_chunks::<4>().0.to_vec());
        }
        if pictures.len() == times {
            return pictures;
        }
    }
    panic!("it says something only {} times", pictures.len());
}

/// The pixels of a picture's right or left half, in some lines, that are more of one part of
/// a colour than of the other.
fn lit(picture: &[[u8; 4]], part: usize, lines: std::ops::Range<usize>) -> usize {
    let pixels = &picture[lines.start * 320..lines.end * 320];
    let lit = pixels.iter().filter(|p| p[part] > 40 && p[2 - part] < 20);
    lit.count()
}

#[test]
fn each_stage_shows_what_it_has() {
    let files = files();
    let source = format!("{NAMES}\n{TOUR}");
    let [pc, console] = ALIKE.map(|target| {
        let mut machine = alike(&source, &files, target);
        shown(machine.as_mut(), 4)
    });
    let (red, blue) = (0, 2);
    for (turn, (pc, console)) in pc.iter().zip(&console).enumerate() {
        let (there, not) = if turn % 2 == 0 {
            (red, blue)
        } else {
            (blue, red)
        };
        for lines in [0..120, 120..240] {
            assert!(lit(pc, there, lines.clone()) > 2000, "turn {turn} on PC");
            assert_eq!(lit(pc, not, lines.clone()), 0, "turn {turn} on PC");
            assert_eq!(lit(console, not, lines), 0, "turn {turn}");
        }
        // Flat pictures are the same to the pixel, and hills almost.
        let differ = |lines: std::ops::Range<usize>| {
            let lines = lines.start * 320..lines.end * 320;
            lines.filter(|at| pc[*at] != console[*at]).count()
        };
        assert_eq!(differ(0..110), 0, "turn {turn}");
        assert!(
            differ(120..240) < 1500,
            "{} in turn {turn}",
            differ(120..240)
        );
    }
    assert_eq!(console[0], console[2]);
    assert_eq!(console[1], console[3]);
}

/// A picture that the stage does not have is left out, and what is drawn after it is not.
#[test]
fn stages_look_alike_on_a_nintendo_64() {
    let files = files();
    let source = format!("{NAMES}\n{TOUR}");
    let [pc, nintendo] = [Target::Pc3d, Target::Nintendo64].map(|target| {
        let mut machine = machine(&source, &files, target);
        shown(machine.as_mut(), 4)
    });
    for (turn, (pc, nintendo)) in pc.iter().zip(&nintendo).enumerate() {
        looks_like(pc, nintendo, 5, &format!("turn {turn}"));
    }
}

#[test]
fn a_song_and_the_last_picture_last_while_a_stage_comes() {
    let mut files = files();
    let song = "instrument SINE { fm { algorithm: 7, operator { }
        operator { level: 127 } operator { level: 127 } operator { level: 127 } } }
        music SONG { speed: 3, track { instrument: SINE, notes: \"A4 A5\" } }";
    files.insert("src/sound.snd".into(), song.into());
    let source = format!(
        "{NAMES} let mut tick: i32 = 0;
        on start {{ play_music(SONG); }}
        system wait {{
            tick += 1; log(tick);
            if tick == 100 {{ screen.stage(NIGHT_STAGE); }}
            screen.draw(SUNSET, 0, 0, 0, WHITE); screen.draw(NIGHT, 0, 160, 0, WHITE);
        }}"
    );
    let mut console = machine(&source, &files, Target::Ps1);
    let mut said = Vec::new();
    let mut pause = Vec::new();
    for _ in 0..1500 {
        console.step([Pad(0); 2]).expect("it runs");
        let lines = console.take_log().len();
        let mut heard = Vec::new();
        console.take_audio(&mut heard);
        if said.iter().sum::<usize>() == 100 && lines == 0 {
            let loudest = heard
                .iter()
                .fold(0.0, |most: f32, two| most.max(two[0].abs()));
            pause.push((console.picture().to_vec(), loudest));
        }
        said.push(lines);
        if said.iter().sum::<usize>() > 130 {
            break;
        }
    }
    // Some 30 sectors at 150 a second, and the drive has to find them first.
    assert!((10..200).contains(&pause.len()), "{} frames", pause.len());
    // The song goes on: another note begins every 3 frames.
    let steps = pause.windows(2).filter(|two| two[1].1 > two[0].1 * 1.02);
    assert!(steps.count() >= 3);
    // The picture that was made before is the last to come.
    let last = &pause[2].0;
    assert!(lit(last.as_chunks().0, 0, 0..120) > 2000);
    let all = pause.len() - 2;
    assert!(pause[2..all].iter().all(|(picture, _)| picture == last));
    // No tick is made up for.
    assert!(said.iter().all(|ticks| *ticks <= 2), "{said:?}");
}

#[test]
fn a_stage_that_is_there_takes_no_time() {
    let source = format!(
        "{NAMES} let mut tick: i32 = 0;
        system wait {{
            tick += 1; log(tick);
            if tick == 50 {{ screen.stage(DAY_STAGE); }}
            screen.draw(SUNSET, 0, 0, 0, WHITE);
        }}"
    );
    let mut console = machine(&source, &files(), Target::Ps1);
    let mut silent = 0;
    let mut ticks = 0;
    while ticks < 100 {
        console.step([Pad(0); 2]).expect("it runs");
        let lines = console.take_log().len();
        ticks += lines;
        silent += usize::from(ticks >= 49 && lines == 0);
    }
    assert!(silent <= 2, "{silent} frames");
    assert!(lit(console.picture().as_chunks().0, 0, 0..120) > 2000);
}

/// The names of eight large pictures, for a stage.
fn eight(letter: char) -> String {
    (0..8).map(|n| format!("{letter}{n}, ")).collect()
}

#[test]
fn a_stage_has_room_for_itself_only() {
    let mut files = files();
    let mut source = String::new();
    for name in ["A", "B"]
        .iter()
        .flat_map(|l| (0..8).map(move |n| format!("{l}{n}")))
    {
        // More than 16 colours, so that each pixel takes a byte.
        let pixels = (0..256 * 256).flat_map(|at| [(at % 200 + 20) as u8, 80, 80, 255]);
        let picture = encode_png(256, 256, &pixels.collect::<Vec<u8>>()).expect("a picture");
        files.insert(format!("{name}.png"), picture);
        source += &format!("let {name} = texture(\"{name}.png\");");
    }
    let [a, b] = ['A', 'B'].map(eight);
    let two = format!("{source} let ONE = stage({a}); let TWO = stage({b}); on start {{ }}");
    game(&two, &files, Target::Ps1);
    let full = format!("{source} let ONE = stage({a}); let TWO = stage({a} {b}); on start {{ }}");
    files.insert("src/main.rv".into(), full.into());
    let program = project(&files).check(Target::Ps1, &files);
    let problem = Game::build(&program.expect("it is right")).expect_err("it is too much");
    let expected = "stage 2: the textures do not fit in the video memory";
    assert!(problem.to_string().contains(expected), "{problem}");
}

#[test]
fn a_disc_is_two_files() {
    let folder = std::env::temp_dir().join(format!("rivet-disc-{}", std::process::id()));
    let source = format!("{NAMES} on start {{ screen.stage(NIGHT_STAGE); }}");
    let disc = game(&source, &files(), Target::Ps1);
    let opened = disc.save(&folder.join("caves.exe")).expect("it is saved");
    assert_eq!(opened, folder.join("caves.cue"));
    let sheet = std::fs::read_to_string(&opened).expect("the sheet");
    assert!(sheet.starts_with("FILE \"caves.bin\" BINARY"), "{sheet}");
    let image = std::fs::read(folder.join("caves.bin")).expect("the image");
    assert_eq!(image, disc.bytes);
    assert!(!folder.join("caves.exe").exists());
    std::fs::remove_dir_all(&folder).expect("it is gone");
}
