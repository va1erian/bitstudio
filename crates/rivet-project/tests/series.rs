//! A number of the game's gives the same series of random numbers on every machine, whatever
//! the player does.

mod common;

use common::machine;
use rivet_machine::Pad;
use rivet_project::{MANIFEST, Target, Unsaved};

/// How many numbers of each series are looked at.
const COUNT: usize = 40;

/// The numbers that series begin from: beside each other, and at both ends.
const SEEDS: [i32; 6] = [0, 1, 2, 4711, i32::MAX, i32::MIN];

/// The series of a number, worked out as in `prelude/numbers.rv`.
fn series(number: i32) -> Vec<u16> {
    let mut x = number as u32;
    x = (x ^ x >> 16).wrapping_mul(0x7FEB_352D);
    x = (x ^ x >> 15).wrapping_mul(0x846C_A68B);
    x ^= x >> 16;
    let (mut shifted, mut steps) = ((x as u16).max(1), (x >> 16) as u16);
    let next = |n: usize| {
        shifted ^= shifted << 7;
        shifted ^= shifted >> 9;
        shifted ^= shifted << 8;
        steps = steps.wrapping_add(0x9E37);
        let mixed = u32::from(shifted.wrapping_add(steps));
        (((mixed >> 1) * limit(n)) >> 15) as u16
    };
    (0..COUNT).map(next).collect()
}

/// What the number with this place in a series has to be below.
fn limit(n: usize) -> u32 {
    [6, 100, 1000, 65535][n % 4]
}

/// Compares a few numbers in each frame. The backdrop is blue meanwhile, then green if all
/// are as they should be and red if not.
fn program() -> String {
    let wanted: Vec<String> = SEEDS
        .iter()
        .flat_map(|seed| series(*seed))
        .map(|number| number.to_string())
        .collect();
    // The lowest number has no literal of its own.
    let seeds = SEEDS.map(|seed| match seed {
        i32::MIN => format!("-{} - 1", i32::MAX),
        _ => seed.to_string(),
    });
    format!(
        "let WANTED: [u16; {}] = [{}];
        let SEEDS: [i32; {}] = [{}];
        let LIMITS: [u16; 4] = [6, 100, 1000, 65535];
        let mut at: u16 = 0;
        let mut wrong = false;
        on start {{ screen.backdrop(color(0, 0, 255)); }}
        system compare if at < {} {{
            for i in 0..5 {{
                if at % {COUNT} == 0 {{ seed_random(SEEDS[at / {COUNT}]); }}
                // What others ask for has no say in it.
                random(9);
                if seeded_random(LIMITS[at % {COUNT} % 4]) != WANTED[at] {{ wrong = true; }}
                at += 1;
            }}
            if at == {} {{ screen.backdrop(if wrong {{ color(255, 0, 0) }} else {{ color(0, 255, 0) }}); }}
        }}",
        wanted.len(),
        wanted.join(", "),
        seeds.len(),
        seeds.join(", "),
        wanted.len(),
        wanted.len(),
    )
}

#[test]
fn a_number_gives_the_same_series_on_every_machine() {
    let space: Unsaved = [(
        MANIFEST.to_owned(),
        b"title = \"Test\"\nkind = \"3d\"\n".to_vec(),
    )]
    .into();
    let flat = Target::FLAT.iter().map(|target| (*target, Unsaved::new()));
    let deep = Target::SPACE.iter().map(|target| (*target, space.clone()));
    for (target, files) in flat.chain(deep) {
        let mut machine = machine(&program(), &files, target);
        for n in 0..120 {
            // Somebody plays, and has a say in `random`.
            let held = Pad((n * 37) & 0x3F);
            machine.step([held; 2]).expect("it runs");
        }
        let shown = &machine.picture()[..3];
        let is_green = shown[0] < 20 && shown[1] > 230 && shown[2] < 20;
        assert!(is_green, "{shown:?} on {}", target.title());
    }
}
