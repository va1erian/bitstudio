//! Pictures for certain machines: which one each gets, and all the colours of those that
//! have more palettes than a Mega Drive.

use rivet_machine::Machine;
use rivet_project::{MANIFEST, Target};

use super::Folder;

/// The most a colour changes when a machine shows it.
const COARSE: i32 = 32;
/// Levels that every machine tells apart.
const SHADES: [u8; 6] = [0, 52, 116, 172, 206, 255];

/// The colour of a pixel in a sheet whose tiles have 15 colours each, all of them different.
fn color(x: usize, y: usize) -> [u8; 3] {
    let number = x / 8 * 15 + (x % 8 + y * 8) % 15;
    [number, number / 6, number / 36].map(|part| SHADES[part % 6])
}

fn picture(width: usize, height: usize, color: impl Fn(usize, usize) -> [u8; 3]) -> Vec<u8> {
    let pixels = (0..width * height).flat_map(|at| color(at % width, at / width));
    let mut file = Vec::new();
    let mut encoder = png::Encoder::new(&mut file, width as u32, height as u32);
    encoder.set_color(png::ColorType::Rgb);
    let mut writer = encoder.write_header().expect("a picture");
    let pixels: Vec<u8> = pixels.collect();
    writer.write_image_data(&pixels).expect("a picture");
    writer.finish().expect("a picture");
    file
}

fn plain(color: [u8; 3]) -> Vec<u8> {
    picture(8, 8, |_, _| color)
}

const SHOWS_A_TILE: &str =
    "let ROOFS = tiles(\"gfx/roofs.png\");\non start { back.fill(0, 0, 64, 32, ROOFS); }";

/// The machine of `folder` after a second.
fn shown(folder: &Folder, target: Target) -> Box<dyn Machine> {
    let game = folder.project().build(target).expect("it builds");
    let mut machine = game.machine().expect("it loads");
    for _ in 0..60 {
        machine.step(Default::default()).expect("it runs");
    }
    machine
}

/// Checks the pixel at (`x`, `y`) of the screen.
fn is_there(machine: &dyn Machine, (x, y): (usize, usize), wanted: [u8; 3]) {
    let at = (y * machine.size().0 as usize + x) * 4;
    let seen = &machine.picture()[at..at + 3];
    let close = |(a, b): (&u8, &u8)| (i32::from(*a) - i32::from(*b)).abs() <= COARSE;
    let all = seen.iter().zip(&wanted).all(close);
    assert!(all, "{x}, {y} is {seen:?}, not {wanted:?}");
}

#[test]
fn each_machine_gets_its_picture_in_the_place_of_the_common_one() {
    let folder = Folder::of_bytes(&[
        ("src/main.rv", SHOWS_A_TILE.as_bytes()),
        ("gfx/roofs.png", &plain([255, 0, 0])),
        ("gfx/roofs.snes.pc.png", &plain([0, 0, 255])),
        ("gfx/roofs_wet.md.png", &plain([0, 255, 0])),
    ]);
    for (target, wanted) in [
        (Target::Pc, [0, 0, 255]),
        (Target::MegaDrive, [255, 0, 0]),
        (Target::Snes, [0, 0, 255]),
    ] {
        is_there(shown(&folder, target).as_ref(), (100, 100), wanted);
    }
}

#[test]
fn wrong_versions_of_a_picture_are_told_where_it_is_named() {
    let small = plain([255, 0, 0]);
    let wide = picture(16, 8, |_, _| [255, 0, 0]);
    let place = "src/main.rv:1:19: cannot read `gfx/roofs.png`: ";
    for (names, wanted) in [
        (
            &["roofs.png", "roofs.sness.png"][..],
            "gfx/roofs.sness.png: there is no machine `sness`; between the dots are the \
             machines that a file is for, of `pc`, `md`, `snes`",
        ),
        (
            &["roofs.md.png", "roofs.snes.md.png"],
            "gfx/roofs.snes.md.png: gfx/roofs.md.png is for `md` already",
        ),
        (
            &["roofs.md.png", "roofs.pc.png"],
            "gfx/roofs.md.png: there is no version of this for `snes`; add gfx/roofs.png for \
             all machines that have none of their own",
        ),
        (
            &["roofs.png", "roofs.wide.png"],
            "gfx/roofs.wide.png is 16x8 pixels, but gfx/roofs.png 8x8; versions of a picture \
             are of the same size",
        ),
    ] {
        let paths: Vec<String> = names.iter().map(|name| format!("gfx/{name}")).collect();
        let mut files = vec![("src/main.rv", SHOWS_A_TILE.as_bytes())];
        for path in &paths {
            let bytes = if path.contains("wide") { &wide } else { &small };
            files.push((path, bytes));
        }
        let folder = Folder::of_bytes(&files);
        assert_eq!(folder.wrong(Target::Pc), [format!("{place}{wanted}")]);
    }
}

#[test]
fn what_is_wrong_in_a_version_is_told_with_its_name() {
    let folder = Folder::of_bytes(&[
        ("src/main.rv", SHOWS_A_TILE.as_bytes()),
        ("gfx/roofs.png", &plain([255, 0, 0])),
        ("gfx/roofs.md.png", b"no picture"),
    ]);
    assert_eq!(folder.wrong(Target::Snes), [""; 0]);
    let wrong = folder.wrong(Target::MegaDrive);
    assert!(
        wrong.len() == 1 && wrong[0].starts_with("src/main.rv:1:19: gfx/roofs.md.png: "),
        "{wrong:?}"
    );
}

/// Six palettes of a sheet, one of the font and four of sprites are 11, and all are on the
/// screen together; the common sheet has the 4 that a Mega Drive has.
#[test]
fn a_super_nintendo_and_a_pc_show_eleven_palettes_at_once() {
    let program = r#"
        let ROOFS = tiles("gfx/roofs.png");
        let A = image("a.png", 8, 8);
        let B = image("b.png", 8, 8);
        let C = image("c.png", 8, 8);
        let D = image("d.png", 8, 8);
        on start {
            for i in 0..6 { front.put(2 + i, 2, ROOFS.at(i)); }
            front.write(2, 10, "MMMMMMMM");
            spawn(Pos { x: 64.0, y: 64.0 }, Sprite { image: A });
            spawn(Pos { x: 72.0, y: 64.0 }, Sprite { image: B });
            spawn(Pos { x: 80.0, y: 64.0 }, Sprite { image: C });
            spawn(Pos { x: 88.0, y: 64.0 }, Sprite { image: D });
        }
    "#;
    let sprite = |number: usize| picture(8, 8, move |x, y| color((6 + number) * 8 + x, y));
    let folder = Folder::of_bytes(&[
        (
            MANIFEST,
            b"title = \"T\"\ntargets = [\"pc\", \"snes\"]\n[font]\nletters = 100\n",
        ),
        ("src/main.rv", program.as_bytes()),
        ("gfx/roofs.snes.pc.png", &picture(48, 8, color)),
        ("a.png", &sprite(0)),
        ("b.png", &sprite(1)),
        ("c.png", &sprite(2)),
        ("d.png", &sprite(3)),
    ]);
    for target in [Target::Pc, Target::Snes] {
        let machine = shown(&folder, target);
        let machine = machine.as_ref();
        for (x, y) in (0..80).flat_map(|x| (0..8).map(move |y| (x, y))) {
            let corner = if x < 48 { (16, 16) } else { (16, 64) };
            is_there(machine, (corner.0 + x, corner.1 + y), color(x, y));
        }
        let width = machine.size().0 as usize;
        let row = |y: usize| &machine.picture()[y * width * 4..][16 * 4..80 * 4];
        let white = |y: usize| {
            row(y)
                .chunks(4)
                .filter(|p| p[..3].iter().all(|&level| level >= 240))
                .count()
        };
        assert!(
            (80..88).map(white).sum::<usize>() > 60,
            "{target:?}: the letters"
        );
    }
}

#[test]
fn models_can_have_textures_with_versions_only() {
    let floor = "texture stone gfx/stone.png\npoint a -1 0 1\npoint b 1 0 1\npoint c 1 0 -1\n\
                 face a:0,0 b:8,0 c:8,8 texture=stone\n";
    let stone = plain([255, 0, 0]);
    let folder = Folder::of_bytes(&[
        (MANIFEST, b"title = \"T\"\nkind = \"3d\"\n"),
        ("floor.mesh", floor.as_bytes()),
        ("gfx/stone.pc.png", &stone),
        ("gfx/stone.ps1.png", &stone),
        ("gfx/stone.n64.png", &stone),
    ]);
    let models = folder.project().models().expect("they are right");
    assert_eq!(models.len(), 1);
}
