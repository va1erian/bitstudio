//! `front.part` and `front.part_over`: every cell of a part of a map is what the map and
//! the sheet say, on every machine, and no other cell changes.

mod common;

use std::fmt::Write as _;

use common::machine;
use rivet_machine::{Machine, Pad, encode_png};
use rivet_project::{Target, Unsaved};

/// The sides of the maps in cells: beyond a playfield, odd, and as wide as one can be.
const SIDES: [(i32, i32); 3] = [(70, 40), (33, 35), (1024, 33)];

/// Parts as `x, y, w, h`: long and tall ones, from even and odd places, over the edges
/// of the two halves of a playfield and of the whole, beyond the map, beside it, and
/// without a cell.
const PARTS: [[i32; 4]; 14] = [
    [0, 0, 64, 32],
    [1, 1, 40, 2],
    [27, 6, 1, 25],
    [30, 9, 5, 1],
    [31, 8, 2, 3],
    [59, 21, 11, 19],
    [61, 29, 8, 2],
    [62, 25, 3, 13],
    [-2, -3, 9, 8],
    [28, 30, 12, 9],
    [200, 3, 4, 4],
    [5, 5, 0, 3],
    [700, 2, 64, 3],
    [1017, 9, 11, 20],
];

/// A map of 16 kinds of cells and empty ones, without a pattern that a wrong place in it
/// would fit into.
fn level(wide: i32, high: i32) -> Vec<u8> {
    let mut text = format!("map {wide} {high}\n");
    for y in 0..high {
        for x in 0..wide {
            let kind = (x * x * 7 + y * 13 + x * y * 5) % 17;
            let _ = match kind {
                16 => write!(text, ". "),
                _ => write!(text, "{kind} "),
            };
        }
        text.push('\n');
    }
    text.into_bytes()
}

/// Two maps, a painting, a sheet of 16 tiles and a tile that is in neither.
fn declarations() -> (String, Unsaved) {
    let mut files = Unsaved::new();
    let mut source = String::new();
    for (number, (wide, high)) in SIDES.into_iter().enumerate() {
        files.insert(format!("m{number}.map"), level(wide, high));
        let _ = writeln!(source, "let M{number} = map(\"m{number}.map\");");
    }
    // Each tile has half a row of bright pixels less than the one before it.
    let sheet = (0..16 * 8 * 8).flat_map(|pixel: usize| {
        let (x, y) = (pixel % 128, pixel / 128);
        let lit = y * 8 + x % 8 >= x / 8 * 4;
        if lit { [255; 4] } else { [0, 0, 80, 255] }
    });
    // More tiles than a sheet that is no painting may have, all of three colours.
    let painted = (0..128 * 136).flat_map(|pixel: usize| {
        let tile = pixel / 128 / 8 * 16 + pixel % 128 / 8;
        [[255, 0, 0, 255], [0, 255, 0, 255], [0, 0, 255, 255]][tile * 2 % 3]
    });
    let other = [[255, 255, 0, 255]; 64].concat();
    for (name, wide, high, pixels) in [
        ("PLAIN", 128, 8, sheet.collect::<Vec<u8>>()),
        ("PAINTED", 128, 136, painted.collect()),
        ("OTHER", 8, 8, other),
    ] {
        let png = encode_png(wide, high, &pixels).expect("a picture");
        files.insert(format!("{name}.png"), png);
        let _ = writeln!(source, "let {name} = tiles(\"{name}.png\");");
    }
    (source, files)
}

/// Which of red, green and blue are bright at a pixel.
fn bright(machine: &dyn Machine, (x, y): (usize, usize)) -> [bool; 3] {
    let at = (y * machine.size().0 as usize + x) * 4;
    [0, 1, 2].map(|part| machine.picture()[at + part] > 128)
}

/// Shows a part in a playfield full of another tile and counts the cells that are wrong.
fn check(layer: &str, method: &str, map: usize, sheet: &str, part: [i32; 4]) -> String {
    let [x, y, w, h] = part;
    let over = if method == "part_over" { ".over()" } else { "" };
    format!(
        "{layer}.fill(0, 0, 64, 32, OTHER);
        {layer}.{method}({x}, {y}, {w}, {h}, M{map}, {sheet});
        for row in {y}..{y} + {h} {{
            for column in {x}..{x} + {w} {{
                let cell = M{map}.at(column, row);
                let mut want = blank;
                if cell >= 0 {{ want = {sheet}.at(cell){over}; }}
                if {layer}.get(column, row) != want {{ bad += 1; }}
            }}
        }}
        for i in 0..2048 {{ if {layer}.get(i & 63, i >> 6) != OTHER {{ changed += 1; }} }}
        if changed != {w} * {h} {{ bad += 1; }}
        changed = 0;\n"
    )
}

#[test]
fn a_part_has_the_cells_of_the_map_and_changes_no_others() {
    let (mut source, files) = declarations();
    source += "let mut bad: i16 = 0; let mut changed: i16 = 0;\n";
    let mut calls = String::new();
    for (number, part) in PARTS.into_iter().enumerate() {
        for (kind, (layer, method, sheet)) in [
            ("front", "part", "PLAIN"),
            ("back", "part", "PAINTED"),
            ("back", "part_over", "PLAIN"),
            ("front", "part_over", "PAINTED"),
        ]
        .into_iter()
        .enumerate()
        {
            for map in 0..SIDES.len() {
                let name = format!("check_{number}_{kind}_{map}");
                let body = check(layer, method, map, sheet, part);
                let _ = writeln!(source, "fn {name}() {{ {body} }}");
                calls += &format!("{name}();\n");
            }
        }
    }
    source += &format!(
        "on start {{
            {calls}
            front.clear(); back.clear();
            screen.backdrop(if bad == 0 {{ color(255, 255, 0) }} else {{ color(255, 0, 255) }});
        }}"
    );
    for target in Target::FLAT {
        let mut machine = machine(&source, &files, target);
        let mut frames = 0;
        let backdrop = loop {
            machine.step([Pad(0); 2]).expect("it runs");
            let shown = bright(&*machine, (100, 100));
            if shown[0] {
                break shown;
            }
            frames += 1;
            assert!(frames < 6000, "{} never ends", target.title());
        };
        assert_eq!(backdrop, [true, true, false], "{}", target.title());
    }
}

/// What changes in a frame goes to video memory: more than the list of a Super Nintendo
/// holds at first, and then a row and a column.
#[test]
fn a_part_is_seen_on_every_machine() {
    let (mut source, files) = declarations();
    source += "let mut frame: i16 = 0;
        system draw {
            frame += 1;
            if frame == 10 { back.part(0, 0, 32, 28, M0, PLAIN); }
            if frame == 20 { back.part(32, 5, 32, 1, M0, PLAIN); back.part(33, 0, 1, 28, M0, PLAIN); }
            if frame > 20 { back.scroll(16, 0); }
        }";
    let pictures = Target::FLAT.map(|target| {
        let mut machine = machine(&source, &files, target);
        for _ in 0..60 {
            machine.step([Pad(0); 2]).expect("it runs");
        }
        let spots = (0..224).flat_map(|y| (0..256).map(move |x| (x, y)));
        spots
            .map(|spot| bright(&*machine, spot))
            .collect::<Vec<_>>()
    });
    let lit = pictures[0].iter().filter(|pixel| pixel[0]).count();
    assert!(lit > 10_000, "{lit} bright pixels");
    for (target, picture) in Target::FLAT.iter().zip(&pictures).skip(1) {
        let wrong = (0..picture.len()).find(|&i| picture[i] != pictures[0][i]);
        assert_eq!(wrong, None, "{}: the first wrong pixel", target.title());
    }
}

/// Whether the name of a sheet is a cell depends on its picture. An array of sheets and a
/// function that gets one take both kinds.
#[test]
fn sheets_of_every_kind_are_alike_in_arrays_and_functions() {
    let (mut source, files) = declarations();
    source += "enum Look { Plain, Painted }
        let SHEETS: [tiles; Look] = [Plain: PLAIN, Painted: PAINTED];
        let mut bad: i16 = 0;
        fn check(sheet: tiles, cell: i16, want: tile) { if sheet.at(cell) != want { bad += 1; } }
        on start {
            for cell in 0..16 {
                check(PLAIN, cell, PLAIN.at(cell));
                check(PAINTED, cell, PAINTED.at(cell));
                check(SHEETS[Look::Plain], cell, PLAIN.at(cell));
                check(SHEETS[Look::Painted], cell, PAINTED.at(cell));
            }
            screen.backdrop(if bad == 0 { color(255, 255, 0) } else { color(255, 0, 255) });
        }";
    for target in Target::FLAT {
        let mut machine = machine(&source, &files, target);
        for _ in 0..30 {
            machine.step([Pad(0); 2]).expect("it runs");
        }
        let shown = bright(&*machine, (100, 100));
        assert_eq!(shown, [true, true, false], "{}", target.title());
    }
}
