//! Clay Rally: the scenery drawn while a car drives, the speed, and the rules of a race.

use rivet_assets::Picture;
use rivet_machine::script::Script;
use rivet_machine::{Machine, Pad};
use rivet_project::{Project, Target};
use std::path::{Path, PathBuf};

const GAME: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../examples/rally");
/// The size of the PC's picture.
const WIDE: usize = 320;
const HIGH: usize = 224;
/// The signs of the race are in the rows above.
const BELOW_SIGNS: usize = 32;
/// From the first picture of the cars at the start until all of them move the world by a
/// pixel in each frame.
const STARTING: u32 = 240;
/// More than once along the road.
const LAP: u32 = 2700;

fn start(project: &Path, target: Target) -> Box<dyn Machine> {
    let project = Project::open(project).expect("a manifest");
    let game = project.build(target).expect("it builds");
    game.machine().expect("it loads")
}

fn step(machine: &mut dyn Machine, pad: Pad) {
    machine.step([pad, Pad(0)]).expect("it runs");
}

/// The pixels of a picture.
fn pixels(picture: &[u8]) -> std::slice::Iter<'_, [u8; 4]> {
    picture.as_chunks().0.iter()
}

fn is_dark(machine: &dyn Machine) -> bool {
    pixels(machine.picture()).all(|pixel| pixel[..3].iter().all(|&level| level < 8))
}

/// The first picture of the race that begins when nobody touches the title.
fn demonstration(target: Target) -> Box<dyn Machine> {
    let mut machine = start(Path::new(GAME), target);
    for dark in [true, false, true] {
        while is_dark(&*machine) == dark {
            step(&mut *machine, Pad(0));
        }
    }
    machine
}

/// What a screen `wide` pixels wide shows of a picture, without the signs.
fn middle(machine: &dyn Machine, wide: usize) -> Vec<u8> {
    let own = machine.size().0 as usize;
    let left = (own - wide) / 2;
    let rows = machine.picture().chunks_exact(own * 4).skip(BELOW_SIGNS);
    rows.flat_map(|row| row[left * 4..(left + wide) * 4].to_vec())
        .collect()
}

/// Whether two pixels are the same, as far as machines with other levels can show it.
fn alike(a: &[u8], b: &[u8]) -> bool {
    a[..3].iter().zip(b).all(|(a, b)| a.abs_diff(*b) <= 24)
}

/// Shows a lap on a console beside the PC. A late frame would put them out of step.
fn keeps_up_with_the_pc(target: Target) {
    let mut pc = demonstration(Target::Pc);
    let mut console = demonstration(target);
    let wide = console.size().0 as usize;
    let mut before = Vec::new();
    for frame in 0..STARTING + LAP {
        step(&mut *pc, Pad(0));
        step(&mut *console, Pad(0));
        let (shown, wanted) = (middle(&*console, wide), middle(&*pc, wide));
        let mut pairs = pixels(&shown).zip(pixels(&wanted));
        assert!(pairs.all(|(a, b)| alike(a, b)), "frame {frame} differs");
        assert!(frame < STARTING || shown != before, "frame {frame} is late");
        before = shown;
    }
}

#[test]
fn the_mega_drive_keeps_up_with_the_pc() {
    keeps_up_with_the_pc(Target::MegaDrive);
}

#[test]
fn the_super_nintendo_keeps_up_with_the_pc() {
    keeps_up_with_the_pc(Target::Snes);
}

/// A copy of the game with a system that logs, in a folder of this name.
fn with_spy(name: &str, spy: &str) -> PathBuf {
    let copy = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    for folder in ["", "gfx", "maps", "samples", "src"] {
        let to = copy.join(folder);
        std::fs::create_dir_all(&to).expect("a folder");
        for file in std::fs::read_dir(Path::new(GAME).join(folder)).expect("the game") {
            let file = file.expect("a file");
            if file.file_type().expect("its type").is_file() {
                std::fs::copy(file.path(), to.join(file.file_name())).expect("a copy");
            }
        }
    }
    // Systems run in the order of their files.
    std::fs::write(copy.join("src/zz_spy.rv"), spy).expect("the spy");
    copy
}

fn logged(machine: &mut dyn Machine) -> Vec<i32> {
    let log = machine.take_log();
    let last_word = |line: &String| line.split_whitespace().last().map(str::parse);
    log.iter()
        .map(|line| last_word(line).expect("a word").expect("a number"))
        .collect()
}

/// The tiles of the scenery, and which of them is in each cell of the world.
struct World {
    land: Picture,
    cells: Vec<Vec<usize>>,
}

impl World {
    fn read() -> World {
        let gfx = std::fs::read(Path::new(GAME).join("gfx/land.png")).expect("the tiles");
        let map = std::fs::read_to_string(Path::new(GAME).join("maps/world.map")).expect("a map");
        // Without the comments, the size, and the cars below the rows.
        let rows = map
            .lines()
            .filter(|line| line.starts_with(|c: char| c.is_ascii_digit()));
        let numbers = |row: &str| row.split(' ').map(|n| n.parse().expect("a tile")).collect();
        World {
            land: Picture::decode_png(&gfx).expect("a picture"),
            cells: rows.map(numbers).collect(),
        }
    }

    /// The colour of a pixel: that of the top, or of the ground where there is none.
    fn at(&self, x: usize, y: usize) -> [u8; 4] {
        let cell = self.cells[y / 8][x / 8];
        let (wide, high) = (self.land.width as usize, self.land.height as usize);
        let (column, row) = (cell % (wide / 8), cell / (wide / 8));
        let ground = (row * 8 + y % 8) * wide + column * 8 + x % 8;
        let top = self.land.pixels[ground + high / 2 * wide];
        if top[3] > 0 {
            top
        } else {
            self.land.pixels[ground]
        }
    }
}

/// Replaces something that a source of a copied game has once.
fn replace(copy: &Path, file: &str, old: &str, new: &str) {
    let file = copy.join("src").join(file);
    let source = std::fs::read_to_string(&file).expect("a source");
    assert_eq!(source.matches(old).count(), 1, "{old}");
    std::fs::write(&file, source.replace(old, new)).expect("a copy");
}

/// Compares the edges of the screen with the world, while the camera moves as `follow`
/// does. There scenery that is drawn too late would show.
fn scenery_is_there_in_time(name: &str, follow: &str) {
    let spy = "system spy if mode == Mode::Race {
        for (pos: mut Pos) { pos.y = 300.0; }
        log(view.x as i32 * 1024 + view.y as i32);
    }";
    let world = World::read();
    let copy = with_spy(name, &format!("{spy}\n{follow}"));
    let drift = "system drift if mode == Mode::Race";
    replace(&copy, "dust.rv", drift, "system drift if false");
    let camera = "look_at(place_x[0], place_y[0]);";
    replace(&copy, "cars.rv", camera, "follow();");
    let mut machine = start(&copy, Target::Pc);
    let mut seen = 0;
    while seen < STARTING + LAP {
        step(&mut *machine, Pad(0));
        let Some(&view) = logged(&mut *machine).first() else {
            continue;
        };
        seen += 1;
        let (left, top) = (
            view as usize / 1024 + 1024 - WIDE / 2,
            view as usize % 1024 + 1024 - HIGH / 2,
        );
        for (i, pixel) in pixels(machine.picture()).enumerate() {
            let (x, y) = (i % WIDE, i / WIDE);
            if !(8..WIDE - 8).contains(&x) || !(8..HIGH - 8).contains(&y) {
                let wanted = world.at((left + x) % 1024, (top + y) % 1024);
                assert!(alike(pixel, &wanted), "frame {seen} at {x}, {y}");
            }
        }
    }
}

#[test]
fn the_scenery_is_there_before_it_is_seen() {
    let car = "fn follow() { look_at(place_x[0], place_y[0]); }";
    scenery_is_there_in_time("rally-view", car);
}

/// 3.5 pixels a frame over the ground, in each of 32 directions in turn. It begins where
/// the player's car stands.
#[test]
fn the_scenery_is_there_for_the_fastest_camera() {
    let around = "let mut far_x: i32 = 0;
    let mut far_y: i32 = 0;
    fn follow() {
        let heading = (frames / 64 * 8) as u8;
        // In 1/256 of a pixel; up and down are a quarter shorter on the screen.
        far_x += east(heading) as i32 * 14;
        far_y += south(heading) as i32 * 21 / 2;
        look_at((far_x >> 8) as i16 + 278 & 1023, (far_y >> 8) as i16 + 822 & 1023);
    }";
    scenery_is_there_in_time("rally-camera", around);
}

#[test]
fn a_race_ends_with_every_car_in_the_order_of_their_times() {
    // The list of results writes a time for each car that has one.
    let copy = with_spy("rally-finish", "");
    let write = "fn write_time(x: i16, y: i16, car: u16) {";
    let told = "let seconds = done_minutes[car] as i32 * 60 + done_seconds[car] as i32;
        log((seconds * 10 + done_tenths[car] as i32) * 10 + car as i32);";
    replace(&copy, "race.rv", write, &format!("{write} {told}"));
    let mut machine = start(&copy, Target::Pc);
    let mut finished = Vec::new();
    for _ in 0..10_000 {
        step(&mut *machine, Pad(0));
        finished.extend(logged(&mut *machine));
    }
    let times: Vec<i32> = finished.iter().map(|each| each / 10).collect();
    let mut cars: Vec<i32> = finished.iter().map(|each| each % 10).collect();
    assert!(times.is_sorted() && times[0] > 600, "{times:?}");
    cars.sort_unstable();
    assert_eq!(cars, [0, 1, 2, 3, 4, 5]);
}

/// Logs where the player's car is and how many stops of the road it has passed, and 100
/// more, as they are fewer than none before the line.
const WATCH_PLAYER: &str = "system spy if mode == Mode::Race {
    log(place_x[0] as i32 * 1000 + passed_stops[0] as i32 + 100);
}";

/// Straight on leads over the grass around the world, to the start line again and again.
#[test]
fn going_around_the_world_is_no_lap() {
    let script = Script::parse("30 1 start\n40 1 none\n220 1 a").expect("a script");
    let mut machine = start(&with_spy("rally-grass", WATCH_PLAYER), Target::Pc);
    let mut most = 0;
    for frame in 0..4000 {
        step(&mut *machine, script.pads(frame)[0]);
        for told in logged(&mut *machine) {
            most = most.max(told.rem_euclid(1000) - 100);
        }
    }
    // A lap has 288 stops.
    assert!((1..200).contains(&most), "{most} stops");
}

/// Drives over the start line, back over it, and over it again.
#[test]
fn going_back_over_the_line_is_no_lap() {
    let script =
        Script::parse("30 1 start\n40 1 none\n220 1 a\n330 1 b\n560 1 a").expect("a script");
    let mut machine = start(&with_spy("rally-back", WATCH_PLAYER), Target::Pc);
    let mut crossings = 0;
    let (mut before, mut stops) = (0, 0);
    for frame in 0..700 {
        step(&mut *machine, script.pads(frame)[0]);
        for told in logged(&mut *machine) {
            let x = told.div_euclid(1000);
            crossings += i32::from((before < 360) != (x < 360) && before > 0);
            (before, stops) = (x, told.rem_euclid(1000) - 100);
        }
    }
    assert_eq!(crossings, 3);
    assert!((1..100).contains(&stops), "{stops} stops");
}
