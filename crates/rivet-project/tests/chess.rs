//! The chess of `examples/chess` on every machine: a game begins, and its music keeps its
//! tempo. Its rules and its player have tests in Rivet, in `examples/chess/tests`.

use rivet_machine::{Pad, script::Script};
use rivet_project::{Chip, Game, Project, Target};

/// Its cartridge with the SA-1 it has, or one without.
const CHIP: Option<Chip> = Some(Chip::Sa1);
const PLAIN: Option<Chip> = None;

/// The game, on a Super Nintendo cartridge with that chip.
fn chess(target: Target, chip: Option<Chip>) -> Game {
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../../examples/chess");
    let mut project = Project::open(root).expect("a manifest");
    assert_eq!(project.manifest.snes_chip, CHIP);
    project.manifest.snes_chip = chip;
    project.build(target).expect("it builds")
}

/// The pixels in the blue that marks the last move.
fn marked(picture: &[u8]) -> usize {
    let blue = |p: &&[u8]| p[0] < 130 && (90..170).contains(&p[1]) && p[2] > 180;
    picture.chunks(4).filter(blue).count()
}

/// Starts a game, moves the king's pawn, and waits for the answer.
fn begins(target: Target, chip: Option<Chip>) {
    let mut machine = chess(target, chip).machine().expect("it loads");
    // The Super Nintendo shows nothing until it has all sounds, for more than two seconds.
    let pads = "190 1 start\n195 1 none\n540 1 a\n545 1 none\n560 1 up\n565 1 none
        580 1 up\n585 1 none\n600 1 a\n605 1 none";
    let pads = Script::parse(pads).expect("a script");
    let mut moves = Vec::new();
    let mut before = 0;
    for frame in 0..1540 {
        machine.step(pads.pads(frame)).expect("it runs");
        // The black pieces have a little of that blue too.
        let now = marked(machine.picture());
        if frame > 540 && now.abs_diff(before) > 100 {
            moves.push(frame);
        }
        before = now;
    }
    assert_eq!(moves.len(), 2, "{moves:?} on {}", target.title());
}

#[test]
fn a_game_begins_on_the_pc() {
    begins(Target::Pc, PLAIN);
}

#[test]
fn a_game_begins_on_the_mega_drive() {
    begins(Target::MegaDrive, PLAIN);
}

#[test]
fn a_game_begins_on_the_super_nintendo() {
    begins(Target::Snes, CHIP);
}

#[test]
fn a_game_begins_on_a_super_nintendo_cartridge_without_a_chip() {
    begins(Target::Snes, PLAIN);
}

/// How loud a game is around every thousandth of a second, with pads that turn the
/// camera for a while, or not; and how many pictures it showed meanwhile.
fn loudness(target: Target, chip: Option<Chip>, turns: bool) -> (Vec<f32>, usize) {
    let mut machine = chess(target, chip).machine().expect("it loads");
    let pads = "150 1 start\n155 1 none\n500 1 c+left\n1100 1 none";
    let pads = Script::parse(pads).expect("a script");
    let mut sound = Vec::new();
    let (mut before, mut pictures) = (Vec::new(), 0);
    for frame in 0..1100 {
        let held = if turns || frame < 400 {
            pads.pads(frame)
        } else {
            [Pad(0); 2]
        };
        machine.step(held).expect("it runs");
        if frame < 500 {
            sound.clear();
        } else if machine.picture() != before {
            before = machine.picture().to_vec();
            pictures += 1;
        }
        machine.take_audio(&mut sound);
    }
    let rate = rivet_machine::SAMPLE_RATE as usize;
    let hops = sound.windows(rate / 50).step_by(rate / 1000);
    // A Mega Drive rests at a constant that is not 0.
    let power = |hop: &[[f32; 2]]| {
        let mean = hop.iter().map(|s| s[0]).sum::<f32>() / hop.len() as f32;
        hop.iter().map(|s| (s[0] - mean).powi(2)).sum::<f32>() / hop.len() as f32
    };
    (hops.map(|hop| power(hop).sqrt()).collect(), pictures)
}

/// How alike two stretches of loudness are: 1 is the same.
fn likeness(a: &[f32], b: &[f32]) -> f32 {
    let mean = |a: &[f32]| a.iter().sum::<f32>() / a.len() as f32;
    let (a_mean, b_mean) = (mean(a), mean(b));
    let pairs = || a.iter().zip(b).map(|(a, b)| (a - a_mean, b - b_mean));
    let sum = |of: fn((f32, f32)) -> f32| pairs().map(of).sum::<f32>();
    sum(|(a, b)| a * b) / (sum(|(a, _)| a * a) * sum(|(_, b)| b * b)).sqrt()
}

/// The most milliseconds that `fits` looks for a part of the song too early or late.
const REACH: usize = 40;

/// Where a quarter of a song is found in another performance of it.
#[derive(Debug)]
struct Fit {
    /// By how many milliseconds it is late there.
    late: i32,
    /// The share of the time in which both are about as loud, within a quarter.
    ///
    /// How alike the curves are says less: voices that begin a millisecond apart add
    /// up or cancel out, and one note that does weighs more than all the others.
    same: f32,
}

/// How each quarter of a song fits another performance.
fn fits(song: &[f32], other: &[f32]) -> Vec<Fit> {
    let quarter = (song.len().min(other.len()) - 2 * REACH) / 4;
    let fit = |part: usize| {
        let from = part * quarter;
        let expected = &song[REACH + from..][..quarter];
        let at = |shift: &usize| &other[from + shift..][..quarter];
        let alike = |shift: &usize| likeness(expected, at(shift));
        let best = (0..=2 * REACH)
            .max_by(|a, b| alike(a).total_cmp(&alike(b)))
            .expect("a shift");
        let pairs = expected.iter().zip(at(&best));
        let same = pairs.filter(|(a, b)| (*a - *b).abs() <= a.max(**b) / 4.0);
        Fit {
            late: best as i32 - REACH as i32,
            same: same.count() as f32 / quarter as f32,
        }
    };
    (0..4).map(fit).collect()
}

/// The share of the whole song in which two performances are about as loud.
fn same(fits: &[Fit]) -> f32 {
    fits.iter().map(|fit| fit.same).sum::<f32>() / fits.len() as f32
}

/// The song is the same whatever the game does. How many different pictures
/// there were meanwhile, of the turning board or with only a piece in another place.
fn keeps_its_tempo(target: Target, chip: Option<Chip>) -> usize {
    let (still, _) = loudness(target, chip, false);
    let (turning, pictures) = loudness(target, chip, true);
    assert!(pictures > 20, "the camera stands still: {pictures}");
    let fits = fits(&still, &turning);
    println!("{target:?}: {fits:.3?}, {pictures} pictures");
    // Uploads may delay a note by a few milliseconds, but that never adds up: a blank
    // without its tick would move all that follows by 17.
    assert!(fits.iter().all(|fit| fit.late.abs() <= 8), "{fits:?}");
    assert!(same(&fits) > 0.95, "{fits:?}");
    pictures
}

/// The measure itself finds a single lost tick, silences and another tune.
#[test]
fn a_song_that_is_not_the_same_is_found() {
    let (song, _) = loudness(Target::MegaDrive, PLAIN, false);
    let mut lost = song.clone();
    lost.drain(song.len() / 2..song.len() / 2 + 17);
    let late = fits(&song, &lost).into_iter().map(|fit| fit.late);
    assert_eq!(late.collect::<Vec<_>>(), [0, 0, -17, -17]);
    let mut gaps = song.clone();
    for second in (0..gaps.len() - 100).step_by(1000) {
        gaps[second..second + 100].fill(0.0);
    }
    assert!(same(&fits(&song, &gaps)) < 0.92);
    let mut other = song.clone();
    other.rotate_left(song.len() / 2);
    assert!(same(&fits(&song, &other)) < 0.8);
}

/// Its sound processor plays by itself; the console's processor sends the notes there, also
/// while an SA-1 draws. That is what the chip is for.
#[test]
fn the_music_keeps_its_tempo_on_the_super_nintendo_and_its_chip_draws_faster() {
    let plain = keeps_its_tempo(Target::Snes, PLAIN);
    let chip = keeps_its_tempo(Target::Snes, CHIP);
    assert!(5 * chip > 6 * plain, "{chip} pictures and {plain}");
}

/// The vertical interrupt plays it.
#[test]
fn the_music_keeps_its_tempo_on_the_mega_drive() {
    keeps_its_tempo(Target::MegaDrive, PLAIN);
}
