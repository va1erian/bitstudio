//! Faces and pictures that are mixed with what is behind them look the same on both
//! machines.

use rivet_machine::{Machine, Pad};
use rivet_project::{MANIFEST, Target, Unsaved};

use crate::common::machine;
use crate::nintendo::looks_like;
use crate::{ALIKE, alike};

type Pixels = Vec<[u8; 4]>;

/// Two of the 32 shades of the console, as they are shown with 8 bits. The chip dithers a
/// colour and takes 5 bits of it before it mixes it with what is behind; the emulator does
/// so after, which gives up to a shade more or less each time that something is mixed
/// (`docs/ps1-hardware.md`).
const TWO_STEPS: u8 = 17;

/// The pixels that are not the same on both.
fn difference(pc: &Pixels, console: &Pixels) -> Vec<usize> {
    let differ = |at: &usize| {
        let mut parts = pc[*at].iter().zip(console[*at]);
        parts.any(|(a, b)| a.abs_diff(b) > TWO_STEPS)
    };
    (0..pc.len()).filter(differ).collect()
}

/// The ways that a face can be, without its corners and with the places of a texture.
const LOOKS: [&str; 6] = [
    "face a b c d #40c0ff",
    "face a b c #40c0ff",
    "face a:#ff0000 b:#00ff00 c:#0000ff d:#ffffff",
    "face a:#ff0000 b:#00ff00 c:#0000ff",
    "face a:0,0 b:48,0 c:48,64 d:0,64 texture=tree",
    "face a:0,0 b:48,0 c:48,64 texture=tree",
];

const SQUARE: &str = "texture tree gfx/tree.png
    point a -1 1 0\npoint b 1 1 0\npoint c 1 -1 0\npoint d -1 -1 0\n";

/// What is behind all: a wall and a ground of many colours.
const BEHIND: &str = "point a -9 7 6\npoint b 9 7 6\npoint c 9 -1 6\npoint d -9 -1 6
    point e 9 -1 -6\npoint f -9 -1 -6
    face a:#301020 b:#c0b0a0 c:#104050 d:#a0a040\nface d:#804020 c:#208040 e:#c0c0c0 f:#101030";

fn files(mix: &str) -> Unsaved {
    let picture = |name: &str| {
        let folder = concat!(env!("CARGO_MANIFEST_DIR"), "/../../examples/yard/gfx/");
        std::fs::read(format!("{folder}{name}")).expect("it is in the example")
    };
    let mut files = Unsaved::from([
        (
            MANIFEST.into(),
            b"title = \"Test\"\nkind = \"3d\"\nrate = 30\n".to_vec(),
        ),
        ("behind.mesh".into(), BEHIND.into()),
        ("gfx/tree.png".into(), picture("tree.png")),
        ("gfx/wisp.png".into(), picture("wisp.png")),
    ]);
    for (number, look) in LOOKS.iter().enumerate() {
        let text = format!("{SQUARE}{look} {mix}\n");
        files.insert(format!("look{number}.mesh"), text.into_bytes());
    }
    files.insert("many.mesh".into(), many(mix).into_bytes());
    files
}

/// Small squares in 24 rows of 24, of two kinds.
fn many(mix: &str) -> String {
    let mut text = String::new();
    for n in 0..625 {
        let [x, y] = [n % 25, n / 25].map(|n| f64::from(n) * 0.25 - 3.0);
        text += &format!("point p{n} {x} {y} 0\n");
    }
    for n in (0..600).filter(|n| n % 25 != 24) {
        let [a, b, c, d] = [n + 25, n + 26, n + 1, n];
        let color = if n % 2 == 0 { "#203040" } else { "" };
        let first = if n % 2 == 0 { "" } else { ":#403010" };
        text += &format!("face p{a}{first} p{b} p{c} p{d} {color} {mix}\n");
    }
    text
}

fn picture(source: &str, files: &Unsaved, target: Target) -> Pixels {
    shown(machine(source, files, target).as_mut())
}

fn shown(machine: &mut dyn Machine) -> Pixels {
    for _ in 0..24 {
        machine.step([Pad(0); 2]).expect("it runs");
    }
    machine.picture().as_chunks::<4>().0.to_vec()
}

/// Checks that a Nintendo 64 shows about the same where it can.
///
/// The ground begins behind the camera, so that both cut it there. The colours between its
/// corners are then even in space on this console, and even on the screen on a PC.
fn on_nintendo(source: &str, files: &Unsaved, mix: &str) {
    let straight = [Target::Pc3d, Target::Nintendo64];
    let [pc, nintendo] = straight.map(|target| picture(source, files, target));
    // It cannot add light like the others: see `added_light_only_makes_things_brighter`.
    if !mix.contains("add") {
        looks_like(&pc, &nintendo, 550, source);
    }
}

/// What the PC shows of all looks, if the console shows the same but for `most` pixels.
fn compared(mix: &str, most: usize, setup: &str, draw: &str) -> Pixels {
    let names: String = (0..LOOKS.len())
        .map(|n| format!("let L{n} = mesh(\"look{n}.mesh\");\n"))
        .collect();
    let source = format!(
        "{names} let MANY = mesh(\"many.mesh\"); let BEHIND = mesh(\"behind.mesh\"); let WHITE = color(255, 255, 255);
         on start {{
             space.light(vec(0.0, -1.0, 0.0), color(0, 0, 0), WHITE);
             camera.at = vec(0.0, 1.0, -4.0); {setup}
         }}
         system show {{ space.draw(BEHIND, vec(0.0, 0.0, 0.0), 0, 0, 0, WHITE); {draw} }}"
    );
    let files = files(mix);
    let [pc, console] = ALIKE.map(|target| shown(alike(&source, &files, target).as_mut()));
    on_nintendo(&source, &files, mix);
    let wrong = difference(&pc, &console);
    let first = wrong
        .first()
        .map(|at| (at % 320, at / 320, pc[*at], console[*at]));
    let count = wrong.len();
    assert!(count <= most, "{mix}: {count} differ, the first {first:?}");
    pc
}

/// All looks beside each other, `z` away.
fn all_looks(z: &str, tint: &str) -> String {
    let one = |n: usize| {
        let (x, y) = (n as f64 % 3.0 * 2.2 - 2.2, n / 3 * 2);
        format!("space.draw(L{n}, vec({x:?}, {y}.0, {z}), 0, 0, 0, {tint});")
    };
    (0..LOOKS.len()).map(one).collect()
}

const MIXES: [&str; 2] = ["mix=half", "mix=add"];

#[test]
fn every_kind_of_face_is_mixed_with_what_is_behind_it() {
    let draw = all_looks("0.0", "WHITE");
    let shown = ["", MIXES[0], MIXES[1]].map(|mix| compared(mix, 100, "", &draw));
    let bare = compared("", 100, "", "");
    let at = 180 * 320 + 30;
    let [behind, face, half, sum] =
        [&bare, &shown[0], &shown[1], &shown[2]].map(|p| p[at].map(i32::from));
    for part in 0..3 {
        let middle = (behind[part] + face[part]) / 2;
        assert!(
            (half[part] - middle).abs() < 17,
            "{half:?} of {behind:?} and {face:?}"
        );
        let all = (behind[part] + face[part]).min(255);
        assert!(
            (sum[part] - all).abs() < 17,
            "{sum:?} of {behind:?} and {face:?}"
        );
    }
}

#[test]
fn what_is_mixed_lies_over_what_is_as_deep() {
    // Both orders in one file show the same: half of blue over red, all else being equal.
    let corners = "point a -1 1 0\npoint b 1 1 0\npoint c 1 -1 0\npoint d -1 -1 0\n";
    let red = "face a b c d #f00000\n";
    let blue = "face a b c d #0000f0 mix=half\n";
    let source = "let IT = mesh(\"it.mesh\");
        system show { space.draw(IT, vec(0.0, 0.0, 3.0), 0, 0, 0, color(255, 255, 255)); }";
    for faces in [[red, blue], [blue, red]] {
        let mut files = files("");
        files.insert(
            "it.mesh".into(),
            format!("{corners}{}", faces.concat()).into(),
        );
        for target in Target::SPACE {
            let middle = picture(source, &files, target)[120 * 320 + 160];
            // One of the 32 steps of a colour, which a Nintendo 64 also rounds up in places.
            let step = if target == Target::Nintendo64 { 9 } else { 0 };
            let near = |(shown, half): (&u8, u8)| shown.abs_diff(half) <= step;
            let is_half = middle.iter().zip([123, 0, 123, 255]).all(near);
            assert!(is_half, "{middle:?} on {}", target.title());
        }
    }
}

#[test]
fn what_is_mixed_lies_over_what_is_as_deep_in_other_meshes() {
    let red = "space.draw(RED, vec(0.0, 0.0, 3.0), 0, 0, 0, WHITE);";
    let blue = "space.draw(BLUE, vec(0.0, 0.0, 3.0), 0, 0, 0, WHITE);";
    let mut files = files("");
    let corners = "point a -1 1 0\npoint b 1 1 0\npoint c 1 -1 0\npoint d -1 -1 0\n";
    for (name, face) in [("red", "#f00000"), ("blue", "#0000f0 mix=half")] {
        let text = format!("{corners}face a b c d {face}\n");
        files.insert(format!("{name}.mesh"), text.into());
    }
    // Clear, cut into pieces by the fog, and at the nearest place where something is seen.
    let setups = [
        "",
        "space.fog(1.0, 200.0);",
        "space.lens(64); camera.at.z = 2.8;",
    ];
    for (draw, setup) in [[red, blue], [blue, red]]
        .iter()
        .flat_map(|draw| setups.map(|setup| (draw.concat(), setup)))
    {
        let source = format!(
            "let RED = mesh(\"red.mesh\"); let BLUE = mesh(\"blue.mesh\");
             let WHITE = color(255, 255, 255);
             on start {{ {setup} }} system show {{ {draw} }}"
        );
        for target in Target::SPACE {
            let [r, g, b, _] = picture(&source, &files, target)[120 * 320 + 160];
            let is_both = r > 100 && r < 140 && g < 9 && b > 100 && b < 140;
            assert!(is_both, "{r} {g} {b} on {}: {source}", target.title());
        }
    }
}

#[test]
fn tints_and_lamps_change_what_is_mixed() {
    let draw = format!(
        "space.lamp(vec(0.0, 1.0, -1.0), 4.0, color(255, 160, 40)); {}",
        all_looks("0.0", "color(90, 160, 220)")
    );
    for mix in MIXES {
        compared(mix, 100, "", &draw);
    }
}

#[test]
fn fog_takes_what_is_mixed_as_well() {
    let setup = "screen.backdrop(color(120, 150, 180)); space.fog(3.0, 9.0);";
    for mix in MIXES {
        let bare = compared(mix, 700, setup, "");
        // Half gone, and all gone.
        compared(mix, 700, setup, &all_looks("1.5", "WHITE"));
        let gone = compared(mix, 700, setup, &all_looks("5.5", "WHITE"));
        if mix == MIXES[1] {
            assert_eq!(difference(&bare, &gone).len(), 0);
        }
    }
}

#[test]
fn mixed_faces_near_the_camera_are_cut_like_others() {
    let fog = "screen.backdrop(color(120, 150, 180)); space.fog(0.3, 14.0);";
    for (mix, setup) in MIXES
        .into_iter()
        .flat_map(|mix| ["", fog].map(|setup| (mix, setup)))
    {
        let bare = compared(mix, 10, setup, "");
        for (at, turn) in [("-0.4, 1.0, -3.6", 53_000), ("0.6, 0.4, -3.2", 10_000)] {
            for look in 0..LOOKS.len() {
                let draw = format!("space.draw(L{look}, vec({at}), {turn}, 0, 0, WHITE);");
                let shown = compared(mix, 1500, setup, &draw);
                let seen = (0..bare.len()).filter(|at| bare[*at] != shown[*at]).count();
                assert!(seen > 5000, "only {seen} pixels of {look} at {at}");
            }
        }
    }
}

#[test]
fn a_full_frame_leaves_out_the_same_mixed_faces() {
    // 576 faces of 7 or 10 words each, of which 16,384 words hold not even four times all.
    let draw = "for i in 0..5 {
            space.draw(MANY, vec(i as fix * 0.1, 1.0, i as fix * -0.1 + 1.0), 0, 0, 0, WHITE);
        }
        screen.text(150, 110, \"LATE\");";
    for mix in MIXES {
        let bare = compared(mix, 10, "", "");
        let shown = compared(mix, 100, "", draw);
        let seen = (0..bare.len()).filter(|at| bare[*at] != shown[*at]).count();
        assert!(seen > 20_000, "only {seen} pixels");
    }
}

/// Each of these meshes is drawn with something else, which takes most of the room that a
/// Nintendo 64 has for a frame. The orders to draw them come last, and need some as well.
#[test]
fn more_mixed_meshes_than_fit_leave_room_to_draw_them() {
    let source = "let LOOK = mesh(\"look0.mesh\"); let mut turns: i32 = 0;
        system show {
            for row in 0..40 { for at in 0..30 {
                let place = vec(at as fix * 0.5 - 7.0, row as fix * 0.3 - 6.0, 9.0 + at as fix * 0.1);
                space.draw(LOOK, place, 100, 200, 0, color(40, 30, 20));
            } }
            turns += 1;
            log(turns);
        }";
    for mix in MIXES {
        let mut machine = machine(source, &files(mix), Target::Nintendo64);
        let mut turns = Vec::new();
        for _ in 0..30 {
            machine.step([Pad(0); 2]).expect("it runs");
            turns.extend(machine.take_log());
        }
        assert!(turns.len() > 6, "{mix}: only {turns:?}");
        let pixels = machine.picture().as_chunks::<4>().0;
        let lit = pixels.iter().filter(|p| p[..3] != [0; 3]).count();
        assert!(lit > 40_000, "{mix}: only {lit} pixels");
    }
}

#[test]
fn pictures_and_boards_are_mixed_too() {
    for mix in ["half", "add"] {
        let source = format!(
            "let TREE = texture(\"gfx/tree.png\", {mix}); let WISP = texture(\"gfx/wisp.png\", 16, 16, {mix});
             let BEHIND = mesh(\"behind.mesh\"); let WHITE = color(255, 255, 255);
             on start {{
                 space.light(vec(0.0, -1.0, 0.0), color(0, 0, 0), WHITE);
                 camera.at = vec(0.0, 1.0, -4.0);
                 spawn(Pos {{ at: vec(-1.0, 0.0, 0.0) }}, Board {{ texture: TREE, size: 2.0 }});
                 spawn(Pos {{ at: vec(1.0, 0.0, 0.0) }}, Board {{ texture: WISP, size: 1.0 }});
             }}
             system show {{
                 space.draw(BEHIND, vec(0.0, 0.0, 0.0), 0, 0, 0, WHITE);
                 screen.draw(TREE, 0, 20, 30, WHITE);
                 screen.draw(TREE, 0, 40, 50, color(255, 100, 40));
                 for n in 0..4 {{ screen.draw(WISP, n as u8, 200 + n * 9, 60, WHITE); }}
             }}"
        );
        let files = files("");
        let [pc, console] = ALIKE.map(|target| shown(alike(&source, &files, target).as_mut()));
        on_nintendo(&source, &files, mix);
        assert!(difference(&pc, &console).len() <= 100, "{mix}");
    }
}

/// The sums of a Nintendo 64 begin anew at black beyond the brightest. So it takes as much
/// light away from what is behind as it adds, which gives less than the sum, but never less
/// than what is added alone.
#[test]
fn added_light_only_makes_things_brighter() {
    let boards = "space.board(TREE, 0, vec(-1.0, 1.0, 0.0), 2.0, WHITE);
        space.board(WISP, 1, vec(1.0, 1.0, 0.0), 2.0, WHITE);
        screen.draw(TREE, 0, 20, 30, WHITE); screen.draw(TREE, 0, 240, 50, color(255, 100, 40));
        screen.draw(WISP, 2, 200, 60, WHITE);";
    let white = "space.light(vec(0.0, -1.0, 0.0), WHITE, WHITE);";
    let fog = "space.fog(3.0, 9.0);";
    for setup in ["", white, fog] {
        for add in [&all_looks("0.0", "WHITE"), boards] {
            let behind = "space.draw(BEHIND, vec(0.0, 0.0, 0.0), 0, 0, 0, WHITE);";
            let [behind, alone, both] =
                [behind, add, &format!("{behind} {add}")].map(|draw| added(setup, draw));
            let mut lit = 0;
            for at in 0..both.len() {
                for part in 0..3 {
                    let [behind, alone, both] =
                        [&behind, &alone, &both].map(|p| i32::from(p[at][part]));
                    let most = (behind + alone).min(255);
                    let is_between = both >= alone - 17 && both <= most + 17;
                    let place = (at % 320, at / 320);
                    assert!(
                        is_between,
                        "{both} of {behind} and {alone} at {place:?}: {setup} {add}"
                    );
                    lit += usize::from(both > behind + 17);
                }
            }
            assert!(lit > 10_000, "only {lit} are brighter: {setup} {add}");
        }
    }
}

/// What a Nintendo 64 draws where all that is mixed is added.
fn added(setup: &str, draw: &str) -> Pixels {
    let names: String = (0..LOOKS.len())
        .map(|n| format!("let L{n} = mesh(\"look{n}.mesh\");\n"))
        .collect();
    let source = format!(
        "{names} let BEHIND = mesh(\"behind.mesh\"); let WHITE = color(255, 255, 255);
         let TREE = texture(\"gfx/tree.png\", add); let WISP = texture(\"gfx/wisp.png\", 16, 16, add);
         on start {{ camera.at = vec(0.0, 1.0, -4.0); {setup} }}
         system show {{ {draw} }}"
    );
    picture(&source, &files("mix=add"), Target::Nintendo64)
}
