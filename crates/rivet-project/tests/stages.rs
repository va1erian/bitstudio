//! Stages and sheets of many colours, seen on every machine.

mod common;
#[path = "stages/packed.rs"]
mod packed;

use common::machine;
use rivet_machine::{Machine, Pad, encode_png};
use rivet_project::{MANIFEST, Memory, Project, Target, Unsaved};

/// The most a colour changes when a Mega Drive shows it.
const COARSE: i32 = 32;
const SHADES: [u8; 6] = [0, 52, 116, 172, 206, 255];

/// The colour of a pixel of a test picture: three tiles in a row, with twelve
/// colours each, all different. `seed` makes another picture.
fn color(x: usize, y: usize, seed: usize) -> [u8; 3] {
    let number = seed + x / 8 * 12 + (x + y * 3) % 12;
    [
        SHADES[number % 6],
        SHADES[number / 6 % 6],
        SHADES[(number / 36 + number) % 6],
    ]
}

fn picture(width: usize, height: usize, seed: usize) -> Vec<u8> {
    let mut rgba = Vec::new();
    for at in 0..width * height {
        rgba.extend(color(at % width, at / width, seed));
        rgba.push(255);
    }
    let mut file = Vec::new();
    let mut encoder = png::Encoder::new(&mut file, width as u32, height as u32);
    encoder.set_color(png::ColorType::Rgba);
    let mut writer = encoder.write_header().expect("a picture");
    writer.write_image_data(&rgba).expect("a picture");
    writer.finish().expect("a picture");
    file
}

/// Checks a picture of the screen against `color`.
fn shows(machine: &dyn Machine, at: (usize, usize), size: (usize, usize), seed: usize) {
    let width = machine.size().0 as usize;
    for y in 0..size.1 {
        for x in 0..size.0 {
            let pixel = ((at.1 + y) * width + at.0 + x) * 4;
            let seen = &machine.picture()[pixel..pixel + 3];
            let wanted = color(x, y, seed);
            let close = |(a, b): (&u8, &u8)| (i32::from(*a) - i32::from(*b)).abs() <= COARSE;
            assert!(
                seen.iter().zip(&wanted).all(close),
                "{x}, {y} of picture {seed} is {seen:?}, not {wanted:?}"
            );
        }
    }
}

fn run(machine: &mut dyn Machine, frames: u32) {
    for _ in 0..frames {
        machine.step([Pad(0); 2]).expect("it runs");
    }
}

const PROGRAM: &str = r#"
    let DAY = tiles("day.png");
    let NIGHT = tiles("night.png");
    let SUN = image("sun.png", 8, 8);
    let MOON = image("moon.png", 8, 8);
    let DAYTIME = stage(DAY, SUN);
    let NIGHTTIME = stage(NIGHT, MOON);

    fn both(night: bool) {
        for i in 0..3 { back.put(2 + i, 2, if night { NIGHT.at(i) } else { DAY.at(i) }); }
    }
    on start {
        both(false);
        let e = spawn(Pos { x: 64.0, y: 64.0 }, Sprite { image: SUN });
        wait_and_change(e);
    }
    struct Changes { left: u8 }
    fn wait_and_change(e: Entity) { e.add(Changes { left: 80 }); }
    system change {
        for (changes: mut Changes, sprite: mut Sprite) {
            changes.left -= 1;
            if changes.left == 40 {
                screen.stage(NIGHTTIME);
                sprite.image = MOON;
                both(true);
            }
            if changes.left == 0 {
                screen.stage(DAYTIME);
                sprite.image = SUN;
                both(false);
                changes.left = 200;
            }
        }
    }
"#;

#[test]
fn each_stage_has_its_own_tiles_and_colours() {
    // The two stages have 72 + 24 colours, more than a machine holds.
    let files = Unsaved::from([
        ("day.png".into(), picture(24, 8, 0)),
        ("night.png".into(), picture(24, 8, 100)),
        ("sun.png".into(), picture(8, 8, 60)),
        ("moon.png".into(), picture(8, 8, 160)),
    ]);
    // A stage can also have its pictures by way of another one.
    let by_another = PROGRAM.replace(
        "stage(NIGHT, MOON)",
        "stage(SKY, NIGHT); let SKY = stage(MOON)",
    );
    assert_ne!(by_another, PROGRAM);
    let programs = [PROGRAM, &by_another];
    for (target, program) in Target::FLAT.iter().flat_map(|t| programs.map(|p| (*t, p))) {
        println!("{}", target.title());
        let mut machine = machine(program, &files, target);
        for (frames, tiles, sprite) in [(30, 0, 60), (35, 100, 160), (40, 0, 60)] {
            run(machine.as_mut(), frames);
            shows(machine.as_ref(), (16, 16), (24, 8), tiles);
            shows(machine.as_ref(), (64, 64), (8, 8), sprite);
        }
    }
}

/// The stage changes while lines have a colour and a scroll of their own, which
/// go on afterwards as if nothing had happened.
#[test]
fn lines_stay_through_a_change_of_stage() {
    let source = r#"
        let DAY: tiles = tiles("day.png");
        let NIGHT: tiles = tiles("night.png");
        let SHEETS: [tiles; 2] = [DAY, NIGHT];
        let DAYTIME = stage(DAY);
        let NIGHTTIME = stage(NIGHT);
        let SKY: gradient = gradient(0, color(0, 0, 80), 223, color(240, 80, 0));
        let SWAY: wave = wave(9, 32);
        on start { screen.gradient(SKY, 0); show(false); }
        fn show(night: bool) {
            for i in 0..3 { back.put(2 + i, 2, SHEETS[night as u8].at(i)); }
        }
        let mut age: u16 = 0;
        system change {
            age += 1;
            if age == CHANGE { screen.stage(NIGHTTIME); show(true); }
            back.wave(100, 60, SWAY, 0);
        }
    "#;
    let files = Unsaved::from([
        ("day.png".into(), picture(24, 8, 0)),
        ("night.png".into(), picture(24, 8, 100)),
    ]);
    for target in Target::FLAT {
        println!("{}", target.title());
        let after = |change: &str, frames: u32| {
            let mut machine = machine(&source.replace("CHANGE", change), &files, target);
            run(machine.as_mut(), frames);
            machine
        };
        // In the first frame, and when the lines have been there for a while.
        let early = after("1", 70);
        for change in ["37", "38", "39", "40"] {
            let late = after(change, 70);
            shows(late.as_ref(), (16, 16), (24, 8), 100);
            assert!(early.picture() == late.picture(), "changed at {change}");
        }
        // The sky is there: it has no line of the colour below it.
        let row = early.size().0 as usize * 4;
        assert_ne!(early.picture()[..4], early.picture()[223 * row..][..4]);
    }
}

/// 928 different tiles of black and white.
fn noise() -> Vec<u8> {
    let (width, height) = (256, 232);
    let mut rgba = Vec::new();
    for at in 0..width * height {
        let (x, y) = (at % width, at / width);
        let number = y / 8 * 32 + x / 8 + 1;
        // The upper rows count in binary; the lowest corner tells the tile from
        // its mirror images.
        let on = match (x % 8, y % 8) {
            (x, 0) => x == 0,
            (x, 1..5) => number >> x & 1 == 1 || x == 7,
            (x, _) => x < 3 && number >> 7 & (1 << x) != 0,
        };
        let shade = if on { 255 } else { 0 };
        rgba.extend([shade, shade, shade, 255]);
    }
    rivet_machine::encode_png(width as u32, height as u32, &rgba).expect("a picture")
}

#[test]
fn letters_get_the_tiles_a_stage_leaves() {
    // The noise needs many of the tiles for letters, the menu none of them. A
    // letter that went up late would show in the noise.
    let program = r#"
        let NOISE = tiles("noise.png");
        let DAY = tiles("day.png");
        let OUTSIDE = stage(NOISE);
        let MENU = stage(DAY);
        let mut time: u16 = 0;

        fn outside() {
            front.clear();
            for y in 0..28 { for x in 0..32 { back.put(x, y, NOISE.at(y * 32 + x)); } }
            front.write(20, 24, "Outside there is little room.");
        }
        fn menu() {
            front.clear();
            back.clear();
            for y in 0..20 { front.write(y, y + 2, "MENU MENU MENU"); }
        }
        on start { outside(); }
        system change {
            time += 1;
            if time == 60 { screen.stage(MENU); menu(); }
            if time == 160 {
                // Drawn for a stage that is gone in the same frame.
                front.write(0, 27, "MMMMMMMMMMMMMMMMMMMM");
                screen.stage(OUTSIDE);
                outside();
            }
        }
    "#;
    let files = Unsaved::from([
        (
            MANIFEST.into(),
            "title = \"Test\"\n[font]\nletters = 256".into(),
        ),
        ("noise.png".into(), noise()),
        ("day.png".into(), picture(24, 8, 0)),
    ]);
    let mut machines = Target::FLAT.map(|target| machine(program, &files, target));
    let mut seen = Vec::new();
    for frames in [50, 90, 110] {
        let pictures = machines.each_mut().map(|machine| {
            run(machine.as_mut(), frames);
            let width = machine.size().0 as usize;
            let rows = machine.picture().chunks(width * 4).take(224);
            let pixels = rows.flat_map(|row| row[..256 * 4].chunks(4));
            pixels.map(|p| p[0] > 128).collect::<Vec<bool>>()
        });
        for (target, picture) in Target::FLAT.iter().zip(&pictures) {
            let wrong = (0..picture.len()).find(|&i| picture[i] != pictures[0][i]);
            assert_eq!(wrong, None, "after {frames} on {}", target.title());
        }
        seen.push(pictures[0].clone());
    }
    assert!(seen[0] != seen[1], "the menu shows");
    assert!(seen[0] == seen[2], "the picture is as it was");
}

/// Sheets and stages `T0`, `S0` and so on, and what draws the sheet of one.
fn many_stages(count: usize) -> (String, Unsaved) {
    let mut source = String::new();
    let mut files = Unsaved::new();
    for i in 0..count {
        source += &format!("let T{i} = tiles(\"t{i}.png\");\nlet S{i} = stage(T{i});\n");
        files.insert(format!("t{i}.png"), picture(24, 8, seed(i)));
    }
    (source, files)
}

/// What the picture of stage `number` is made from; all differ.
fn seed(number: usize) -> usize {
    number * 3
}

#[test]
fn a_program_may_have_128_stages() {
    let (mut source, files) = many_stages(128);
    // Stages 64 and 100 lie beyond what 64 bits tell apart, and 127 is the last.
    let change = |to: usize| {
        format!("screen.stage(S{to}); for i in 0..3 {{ back.put(2 + i, 2, T{to}.at(i)); }}\n")
    };
    source += &format!(
        "let mut time: u16 = 0;
         on start {{ for i in 0..3 {{ back.put(2 + i, 2, T0.at(i)); }} }}
         system change {{
             time += 1;
             if time == 40 {{ {} }}
             if time == 80 {{ {} }}
             if time == 120 {{ {} }}
         }}",
        change(64),
        change(100),
        change(127)
    );
    for target in Target::FLAT {
        println!("{}", target.title());
        let mut machine = machine(&source, &files, target);
        for (frames, stage) in [(30, 0), (40, 64), (40, 100), (40, 127)] {
            run(machine.as_mut(), frames);
            shows(machine.as_ref(), (16, 16), (24, 8), seed(stage));
        }
    }
}

/// The problems of a program of `count` stages whose colours all differ, so
/// that the sheets of a stage too many would not fit in the others.
fn problems_of(count: usize) -> Vec<Vec<String>> {
    let (source, mut files) = many_stages(count);
    files.insert("src/main.rv".into(), source.into());
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/data");
    let project = Project::open(root).expect("a manifest");
    let lines = |target| {
        let problems = project.check(target, &files).expect_err("too many stages");
        problems.iter().map(ToString::to_string).collect()
    };
    Target::FLAT.map(lines).to_vec()
}

#[test]
fn a_stage_too_many_is_one_error_where_it_is_declared() {
    // Two lines a stage, and the name after `let `.
    let wanted = "src/main.rv:258:5: a program has at most 128 stages and pictures";
    for count in [129, 132] {
        for lines in problems_of(count) {
            assert_eq!(lines, [wanted], "{count} stages");
        }
    }
}

/// A picture of rows of 16 tiles, all of one colour.
fn plain(rows: u32) -> Vec<u8> {
    let rgba = [255, 0, 0, 255].repeat(128 * 8 * rows as usize);
    encode_png(128, 8 * rows, &rgba).expect("a picture")
}

#[test]
fn the_size_report_says_which_stage_has_the_least_room_for_letters() {
    // The forest and the shared sheet are each in two stages, so the forest, written
    // first, lies first, and MENU has the shared sheet behind all of it: the menu
    // loses that room to sheets that it does not even name.
    let manifest = "title = \"Test\"\n[font]\nletters = 200";
    // The letters have the last 200 tiles that a playfield can show, and the
    // forest reaches 72 tiles into them. On a Super Nintendo only as some go to the back.
    for (target, cells) in [(Target::MegaDrive, 1536), (Target::Snes, 1024)] {
        let mut files = Unsaved::from([
            (MANIFEST.into(), manifest.into()),
            ("shared.png".into(), plain(1)),
        ]);
        // More than 256 tiles would make a painting, which stores alike tiles once.
        let rows: u32 = (cells - 200 + 72) / 16;
        let mut forest = Vec::new();
        for (i, from) in (0..rows).step_by(16).enumerate() {
            files.insert(format!("forest{i}.png"), plain((rows - from).min(16)));
            forest.push(format!("FOREST{i}"));
        }
        let declared: String = (0..forest.len())
            .map(|i| format!("let FOREST{i} = tiles(\"forest{i}.png\");\n"))
            .collect();
        let forest = forest.join(", ");
        // As it is, and then with a copy of the shared sheet for the menu alone.
        for (menu, tightest) in [("SHARED", "MENU"), ("OWN", "WOODS")] {
            // A sheet that no stage names is in all of them.
            let own = match menu {
                "OWN" => "let OWN = tiles(\"shared.png\");",
                _ => "",
            };
            let program = format!(
                "{declared}
            let SHARED = tiles(\"shared.png\");
            {own}
            let MENU = stage({menu});
            let WOODS = stage({forest}, SHARED);
            let CAVE = stage({forest});
            on start {{
                screen.stage(WOODS);
                back.put(0, 0, FOREST0.at(0));
                back.put(1, 0, SHARED.at(0));
                back.write(0, 3, \"hello\");
            }}"
            );
            let built = common::game(&program, &files, target).footprint;
            let built = built.expect("a console");
            let tiles = built.area(Memory::Tiles).expect("it has tiles");
            let about_letters = tiles.remarks.iter().filter(|r| r.name.contains("letters"));
            let remarks: Vec<_> = about_letters.map(|r| r.value.clone()).collect();
            let wanted = format!("111 of 200 tiles in `{tightest}`");
            assert_eq!(remarks, [wanted], "{}", target.title());
        }
    }
}

/// What is wrong with a program, on each machine.
fn problems(program: &str, mut files: Unsaved) -> [Vec<String>; 3] {
    files.insert("src/main.rv".into(), program.into());
    Target::FLAT.map(|target| {
        let found = common::project(&files).check(target, &files);
        let found = found.expect_err("it has a problem");
        found.iter().map(ToString::to_string).collect()
    })
}

#[test]
fn a_stage_that_is_too_full_brings_no_other_errors() {
    // RICH has more colours than a palette, so it is `tiles` and not a `tile`,
    // which the program counts on.
    let uses = "
        fn draw(sheet: tiles) { back.put(0, 0, sheet.at(1)); }
        on start { draw(RICH); }";
    // Each of the two needs three palettes, and a Mega Drive has four.
    let colors = format!(
        "let RICH = tiles(\"rich.png\"); let MORE = tiles(\"more.png\");
        let FULL = stage(RICH, MORE); {uses}"
    );
    let files = Unsaved::from([
        ("src/main.rv".into(), colors.into()),
        ("rich.png".into(), picture(24, 8, 0)),
        ("more.png".into(), picture(24, 8, 36)),
    ]);
    for target in Target::FLAT {
        let checked = common::project(&files).check(target, &files);
        if target != Target::MegaDrive {
            assert!(checked.is_ok(), "{}", target.title());
            continue;
        }
        let found = checked.expect_err("it has a problem");
        let found: Vec<String> = found.iter().map(ToString::to_string).collect();
        assert!(
            found.len() == 1 && found[0].contains("stage `FULL` need more than 4 palettes"),
            "{found:#?}"
        );
    }

    // A sheet that is too much by itself is left out, and no other error follows.
    let alone = format!("let RICH = tiles(\"rich.png\"); {uses}");
    let files = Unsaved::from([("rich.png".into(), picture(96, 8, 0))]);
    for found in problems(&alone, files) {
        assert!(
            found.len() == 1 && found[0].contains("different colours"),
            "{found:#?}"
        );
    }

    let mut files = Unsaved::from([("rich.png".into(), picture(16, 8, 0))]);
    let mut sheets = String::new();
    for i in 0..7 {
        files.insert(format!("plain{i}.png"), plain(16));
        sheets += &format!("let P{i} = tiles(\"plain{i}.png\");\n");
    }
    let tiles = format!(
        "let RICH = tiles(\"rich.png\"); {sheets}
        let FULL = stage(RICH, P0, P1, P2, P3, P4, P5, P6); {uses}"
    );
    for found in problems(&tiles, files) {
        assert!(
            found.len() == 1 && found[0].contains("tiles too many") && found[0].contains("`FULL`"),
            "{found:#?}"
        );
    }
}
