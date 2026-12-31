//! Meshes are drawn by a program on the PC and by the chips of the PlayStation. Both
//! show the same.

use std::path::Path;

use crate::common::machine;
use crate::nintendo::looks_like;
use crate::{ALIKE, alike};
use rivet_machine::{Button, Machine, Pad};
use rivet_project::{MANIFEST, Target, Unsaved};

const MANIFEST_3D: &str = "title = \"Test\"\nkind = \"3d\"\nrate = 30\n";

/// A box with a texture on it, one with colours that differ in the corners, and a sheet
/// of four squares, two of which are as deep as two others. A room of 12 by 12 units to
/// stand in, with textures on its floor and two walls, and colours on the others.
const FILES: [(&str, &str); 5] = [
    (MANIFEST, MANIFEST_3D),
    (
        "crate.mesh",
        include_str!("../../../../examples/crate/models/crate.mesh"),
    ),
    (
        "gem.mesh",
        include_str!("../../../../examples/crate/models/gem.mesh"),
    ),
    (
        "flat.mesh",
        "point a -1 1 0
         point b 1 1 0
         point c 1 -1 0
         point d -1 -1 0
         face a:#ff0000 b:#00ff00 c:#0000ff d:#ffffff
         face a b c d #808080
         face a c d #ff8000",
    ),
    (
        "room.mesh",
        "texture wood gfx/wood.png
         point a -6 0 6
         point b 6 0 6
         point c 6 0 -6
         point d -6 0 -6
         point e -6 4 6
         point f 6 4 6
         point g 6 4 -6
         point h -6 4 -6
         face a:0,0 b:32,0 c:32,32 d:0,32 texture=wood
         face e:0,0 f:32,0 b:32,32 a:0,32 texture=wood
         face f:#ff8080 g:#80ff80 c:#8080ff b:#ffffff
         face g h d #c0a000
         face g d c #00a0c0
         face h:0,0 e:32,0 a:32,32 d:0,32 #80c0ff texture=wood",
    ),
];

/// What is in the example of a yard, whose meshes and boards are for a game.
const YARD: [&str; 8] = [
    "models/ground.mesh",
    "models/walls.mesh",
    "models/gem.obj",
    "models/gem.mtl",
    "gfx/grass.png",
    "gfx/wall.png",
    "gfx/tree.png",
    "gfx/wisp.png",
];

fn files() -> Unsaved {
    let wood = include_bytes!("../../../../examples/crate/gfx/wood.png");
    let texts = FILES.map(|(path, text)| (path.into(), text.into()));
    let mut files = Unsaved::from(texts);
    files.insert("gfx/wood.png".into(), wood.to_vec());
    let yard = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/yard");
    for path in YARD {
        let bytes = std::fs::read(yard.join(path)).expect("it is in the example");
        files.insert(path.into(), bytes);
    }
    files
}

/// A scene that stands still.
fn scene(setup: &str, draw: &str) -> String {
    format!(
        "let CRATE = mesh(\"crate.mesh\"); let GEM = mesh(\"gem.mesh\");
         let FLAT = mesh(\"flat.mesh\"); let ROOM = mesh(\"room.mesh\"); let WHITE = color(255, 255, 255);
         on start {{ {setup} }}
         system show {{ {draw} }}"
    )
}

type Pixels = Vec<[u8; 4]>;

fn picture(source: &str, target: Target) -> Pixels {
    shown(machine(source, &files(), target).as_mut())
}

fn shown(machine: &mut dyn Machine) -> Pixels {
    for _ in 0..24 {
        machine.step([Pad(0); 2]).expect("it runs");
    }
    machine.picture().as_chunks::<4>().0.to_vec()
}

/// Checks that both show the same but for so many pixels, and returns what the PC shows.
///
/// The emulator takes the texel or the shade beside the right one where a step between
/// corners is exactly half way, so that a few may differ. It also mixes colours before it
/// dithers them, which gives a shade beside the right one (`docs/ps1-hardware.md`).
fn same_but_for(pixels: usize, setup: &str, draw: &str) -> Pixels {
    compared(pixels, &scene(setup, draw))
}

/// The same for a whole program.
fn compared(pixels: usize, source: &str) -> Pixels {
    let [pc, console] = ALIKE.map(|target| shown(alike(source, &files(), target).as_mut()));
    let wrong = difference(&pc, &console);
    let first = wrong.first().map(|at| (at % 320, at / 320));
    let count = wrong.len();
    let straight = [Target::Pc3d, Target::Nintendo64].map(|target| picture(source, target));
    // One texel may be larger than a square, and its edge a pixel beside the other's.
    looks_like(&straight[0], &straight[1], 20, source);
    assert!(
        count <= pixels,
        "{count} differ, the first {first:?}: {source}"
    );
    pc
}

/// The pixels that are not the same on both.
pub fn difference(pc: &[[u8; 4]], console: &[[u8; 4]]) -> Vec<usize> {
    let differ = |at: &usize| {
        let parts = pc[*at].iter().zip(console[*at]);
        parts.into_iter().any(|(a, b)| a.abs_diff(b) > ONE_STEP)
    };
    (0..pc.len()).filter(differ).collect()
}

/// From one of the 32 shades of the console to the next, as it is shown with 8 bits.
const ONE_STEP: u8 = 9;

fn lit(picture: &Pixels) -> usize {
    picture.iter().filter(|p| p[..3] != [0; 3]).count()
}

const CAMERA: &str = "camera.at = vec(0.0, 2.0, -6.0); camera.pitch = 2600;
    space.light(vec(0.35, -0.76, 0.54), color(255, 240, 210), color(70, 70, 110));";

#[test]
fn a_turned_box_is_the_same_but_for_a_few_texels() {
    for turn in [0, 5000, 23456, 50000] {
        let draw = format!("space.draw(CRATE, vec(-0.5, 0.3, 0.0), {turn}, 1234, 777, WHITE);");
        assert!(lit(&same_but_for(80, CAMERA, &draw)) > 8000);
    }
}

#[test]
fn shades_are_the_same_but_for_a_few_pixels() {
    for turn in [0, 5000, 23456, 50000] {
        let draw = format!(
            "space.draw(GEM, vec(-1.0, 0.0, 0.0), {turn}, 60000, 0, WHITE);
             space.draw(FLAT, vec(1.5, 0.0, 0.0), {turn}, 3000, 40000, color(255, 160, 200));"
        );
        let lit = lit(&same_but_for(8, CAMERA, &draw));
        assert!(lit > 1500, "{lit} pixels for {turn}");
    }
}

#[test]
fn what_is_nearer_covers_the_rest() {
    let draw = "space.draw(GEM, vec(0.0, 0.0, 0.0), 0, 0, 0, WHITE);
        space.draw(FLAT, vec(0.4, 0.0, 1.0), 0, 0, 0, WHITE);
        space.draw(GEM, vec(0.8, 0.0, 0.0), 9000, 0, 0, color(255, 0, 0));
        screen.text(150, 110, \"FRONT\");";
    assert!(lit(&same_but_for(8, CAMERA, draw)) > 3000);
}

#[test]
fn what_is_too_far_or_behind_the_camera_is_left_out() {
    // One that goes through the camera, some at the edges and one at the end of sight.
    let draw = "space.draw(GEM, vec(0.0, 0.0, 0.4), 100, 200, 0, WHITE);
        space.draw(GEM, vec(3.0, 0.0, 4.0), 100, 200, 0, WHITE);
        space.draw(GEM, vec(-9.0, 5.0, 12.0), 100, 200, 0, WHITE);
        space.draw(GEM, vec(0.0, 9.0, 12.0), 100, 200, 0, WHITE);
        space.draw(GEM, vec(5.0, 0.0, 255.5), 100, 200, 0, WHITE);
        space.draw(GEM, vec(0.0, 0.0, -8.0), 100, 200, 0, WHITE);";
    assert!(lit(&same_but_for(20, "", draw)) > 200);
}

#[test]
fn a_room_has_no_gaps_wherever_one_stands_in_it() {
    // The larger a texture is seen, the farther do its pixels go astray in the emulator.
    for (at, yaw, pitch, lens, pixels) in [
        ("0.0, 1.5, 0.0", 0, 0, 256, 700),
        ("5.5, 1.5, 5.0", 40_000, 3000, 200, 700),
        ("-5.7, 0.3, -5.7", 9000, 61_000, 160, 700),
        ("2.0, 3.7, -5.9", 4321, 12_000, 300, 2500),
        ("-1.0, 1.3, 2.1", 51_234, 15_000, 110, 6000),
    ] {
        let setup = format!(
            "camera.at = vec({at}); camera.yaw = {yaw}; camera.pitch = {pitch};
             space.lens({lens});"
        );
        let draw = "space.draw(ROOM, vec(0.0, 0.0, 0.0), 0, 0, 0, WHITE);
             space.draw(CRATE, vec(1.0, 1.0, 3.0), 3000, 0, 0, WHITE);";
        let shown = same_but_for(pixels, &setup, draw);
        // The way up is open.
        if pitch < 32_768 {
            assert!(lit(&shown) > 50_000, "{at}: {}", lit(&shown));
        }
    }
}

#[test]
fn fog_takes_what_is_far_away() {
    let setup = "camera.at = vec(-3.0, 2.0, -5.5); camera.pitch = 2000;
        screen.backdrop(color(120, 150, 180)); space.fog(3.0, 10.5);";
    let draw = "space.draw(ROOM, vec(0.0, 0.0, 0.0), 0, 0, 0, WHITE);
        space.draw(GEM, vec(-3.0, 1.0, 2.0), 0, 0, 0, WHITE);
        space.draw(CRATE, vec(-1.0, 1.0, 0.0), 5000, 0, 0, WHITE);
        space.draw(CRATE, vec(0.0, 1.0, 9.0), 5000, 0, 0, WHITE);";
    let shown = same_but_for(1000, setup, draw);
    // The far wall is all gone, and what is above it was never there.
    assert_eq!(shown[60 * 320 + 120], shown[5 * 320 + 160]);
}

#[test]
fn boards_stand_on_the_ground_and_face_the_camera() {
    for (at, yaw, pitch) in [("0.0, 1.5, -2.0", 0, 0), ("-6.5, 2.5, 1.0", 8000, 2500)] {
        let source = format!(
            "let GROUND = mesh(\"models/ground.mesh\"); let WALLS = mesh(\"models/walls.mesh\");
             let GEM = mesh(\"models/gem.obj\"); let TREE = texture(\"gfx/tree.png\");
             let WISP = texture(\"gfx/wisp.png\", 16, 16);
             on start {{
                 screen.backdrop(color(88, 80, 112)); space.fog(3.0, 15.0);
                 camera.at = vec({at}); camera.yaw = {yaw}; camera.pitch = {pitch};
                 spawn(Pos {{ }}, Model {{ mesh: GROUND, behind: 3.0 }});
                 spawn(Pos {{ }}, Model {{ mesh: WALLS }});
                 spawn(Pos {{ at: vec(0.7, 0.8, 1.0) }}, Turn {{ yaw: 3000 }}, Model {{ mesh: GEM }});
                 spawn(Pos {{ at: vec(-2.0, 0.0, 3.5) }}, Board {{ texture: TREE, size: 3.3 }});
                 for i in 0..5 {{
                     spawn(Pos {{ at: vec(i as fix - 2.0, 1.0, 2.0) }},
                         Board {{ texture: WISP, frame: i as u8, size: 0.7 }});
                 }}
             }}"
        );
        // Feet are not under the grass, nor heads behind the fog.
        assert!(lit(&compared(700, &source)) == 320 * 240);
    }
}

/// The middle of each is beside the picture, by more than half of its size.
#[test]
fn the_largest_boards_are_seen_up_to_their_edges() {
    for at in ["0.0, 6.6, 20.0", "0.0, -39.0, 20.0", "27.0, -15.0, 20.0"] {
        let source = format!(
            "let WALL = texture(\"gfx/wall.png\");
             system show {{ space.board(WALL, 0, vec({at}), 31.0, color(255, 255, 255)); }}"
        );
        assert!(lit(&compared(700, &source)) > 1000, "{at}");
    }
}

#[test]
fn the_lens_changes_how_much_is_seen() {
    let draw = "space.draw(GEM, vec(0.5, 0.0, 6.0), 100, 200, 0, WHITE);";
    let [wide, narrow] =
        ["space.lens(160);", "space.lens(600);"].map(|setup| lit(&same_but_for(0, setup, draw)));
    assert!(narrow > wide * 8, "{narrow} and {wide} pixels");
}

#[test]
fn a_full_frame_leaves_out_the_same() {
    // 8 faces of 5 or 8 words, or 4 seen of them: more than there is room for.
    let draw = "for row in 0..30 { for at in 0..30 {
            space.draw(GEM, vec(at as fix * 0.5 - 7.0, row as fix * 0.4 - 6.0, 9.0), 100, 200, 0, WHITE);
        } }
        screen.text(150, 110, \"LATE\");";
    assert!(lit(&same_but_for(0, "", draw)) > 10_000);
    // Walls in many pieces, of which some still have room and some have not.
    let draw =
        "for i in 0..60 { space.draw(ROOM, vec(0.0, i as fix * -0.02, 0.0), 0, 0, 0, WHITE); }
        screen.text(150, 110, \"LATE\");";
    let near = "camera.at = vec(5.0, 1.5, -2.0); camera.yaw = 2000;";
    assert!(lit(&same_but_for(150, near, draw)) > 50_000);
}

#[test]
fn systems_run_60_times_a_second_at_every_rate() {
    let source = "let mut taps: i32 = 0;
        system count { if pad.pressed.a { taps += 1; } log(screen.ticks as i32 + taps * 1000); }";
    for target in Target::SPACE {
        let mut machine = machine(source, &files(), target);
        let mut lines: Vec<String> = Vec::new();
        for frame in 0..60 {
            let mut pad = Pad(0);
            pad.set(Button::A, frame >= 30);
            machine.step([pad, Pad(0)]).expect("it runs");
            lines.extend(machine.take_log());
        }
        let ticks: Vec<i32> = lines.iter().map(|l| l.parse().expect("a number")).collect();
        assert!((50..=60).contains(&ticks.len()), "{ticks:?}");
        let steps: Vec<i32> = ticks.windows(2).map(|two| two[1] - two[0]).collect();
        // One for each round, and the button once although it is held in both rounds.
        assert_eq!(
            steps.iter().filter(|step| **step == 1001).count(),
            1,
            "{ticks:?}"
        );
        assert_eq!(
            steps.iter().filter(|step| **step != 1).count(),
            1,
            "{ticks:?}"
        );
    }
}

#[test]
fn the_pc_shows_every_picture_and_the_console_every_second() {
    let source = scene(
        "",
        "space.draw(GEM, vec(0.0, 0.0, 5.0), screen.ticks * 700, 0, 0, WHITE);",
    );
    let [pc, console] = ALIKE.map(|target| {
        let mut machine = machine(&source, &files(), target);
        let mut pictures = Vec::new();
        for _ in 0..60 {
            machine.step([Pad(0); 2]).expect("it runs");
            pictures.push(machine.picture().to_vec());
        }
        let late = &pictures[20..];
        late.windows(2).filter(|two| two[0] != two[1]).count()
    });
    assert_eq!(pc, 39);
    assert!((19..=20).contains(&console), "{console}");
}

#[test]
fn a_game_can_tell_which_rounds_are_shown() {
    let source = "system tell { log(screen.shows as i32); }";
    for target in Target::SPACE {
        let mut machine = machine(source, &files(), target);
        let mut lines: Vec<String> = Vec::new();
        for _ in 0..60 {
            machine.step([Pad(0); 2]).expect("it runs");
            lines.extend(machine.take_log());
        }
        let half = target != Target::Pc3d;
        // The round before the first picture is not shown either.
        let wanted = (0..lines.len()).map(|n| if half && n % 2 == 0 { "0" } else { "1" });
        assert!(lines.len() > 40);
        assert!(lines.iter().eq(wanted), "{}: {lines:?}", target.title());
    }
}

#[test]
fn a_mesh_with_a_high_number_is_the_right_one() {
    let draw = "space.draw(LAST, vec(0.0, 0.0, 3.0), 9000, 3000, 0, WHITE);";
    let last = "let LAST = mesh(\"models/gem.obj\");";
    let source = format!("{}\n{last}", scene("", draw));
    // The frames of a picture of 32 by 32, which are 1016 together.
    let sizes = [(2, 1), (2, 2), (4, 2), (4, 4), (8, 4), (8, 8), (16, 8)];
    let pictures = sizes.map(|(wide, high)| {
        format!("let T{wide}_{high} = texture(\"gfx/grass.png\", {wide}, {high});\n")
    });
    let many = compared(60, &format!("{}{source}", pictures.concat()));
    assert!(lit(&many) > 500, "{}", lit(&many));
    assert!(many == compared(60, &source));
}
