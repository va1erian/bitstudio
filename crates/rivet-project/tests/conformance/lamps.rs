//! Lamps in rooms: the same on both machines, for faces of every kind.

use crate::common::machine;
use crate::levels;
use crate::meshes::difference;
use crate::nintendo::looks_like;
use rivet_machine::Pad;
use rivet_project::Target;

/// A room whose faces are of all kinds: with and without a texture, with one colour and
/// with one for each corner, of four corners and of three.
const CELL: &str = "texture stone gfx/wall.png\ntexture grass gfx/grass.png
point a -5 0 5\npoint b 0 0 5\npoint c 5 0 5\npoint d -5 0 0\npoint e 0 0 0\npoint f 5 0 0
point g -5 0 -5\npoint h 0 0 -5\npoint i 5 0 -5\npoint j -5 4 5\npoint k 0 4 5\npoint l 5 4 5
point m 5 4 0\npoint n 5 4 -5\npoint o -5 4 0\npoint p -5 4 -5
face a:0,0 b:32,0 e:32,32 d:0,32 texture=grass
face b c f e #a0a0b0
face d:#ff8080 e:#80ff80 h:#8080ff g:#ffffff
face e:0,0:#ff8080 f:32,0:#80ff80 i:32,32:#8080ff h:0,32:#ffffff texture=stone
face j:0,0 k:32,0 b:32,32 texture=stone
face j:0,0:#c0ffff b:32,32:#ffc0ff a:0,32:#ffffc0 texture=stone
face k l c #b08060\nface k:#ffffff c:#808080 b:#404040
face l:0,0 m:32,0 f:32,32 c:0,32 texture=stone\nface m n i f #8090a0
face p:0,0 o:32,0 d:32,32 g:0,32 texture=stone\nface o j a d #a09080
";

const LEVEL: &str = "mesh cell cell.mesh\nput cell 0 0 0\n";

/// Shows the room in a way, and lamps that move with what is seen of it.
fn walk(way: &str, fog: &str, lamps: usize) -> String {
    let all = [
        "space.lamp(me + vec(0.0, 1.8, 1.0).turned(yaw), 7.0, color(255, 180, 90));",
        "space.lamp(vec(-3.0, 1.0, 14.0), 3.0, color(90, 120, 255));",
        "space.lamp(vec(4.0, 3.0, 13.0), 9.0, color(120, 255, 120));",
        "space.lamp(vec(0.0, 0.5, 8.0), 30.0, color(80, 0, 40));",
    ];
    format!(
        "let CELL = level(\"cell.level\"); let CRATE = mesh(\"models/crate.mesh\");
         let GEM = mesh(\"models/gem.obj\"); let WISP = texture(\"gfx/wisp.png\", 16, 16);
         let WHITE = color(255, 255, 255);
         on start {{
             space.add(CELL, vec(0.5, 0.0, 11.0), {way}); {fog}
             space.light(vec(0.6, -0.7, 0.4), color(40, 44, 64), color(24, 24, 32));
         }}
         system walk {{
             let step = screen.ticks / 32;
             let me = vec(0.0, 0.0, 6.6 + (step as fix) * 0.7);
             let yaw = step * 3000;
             camera.at = me + vec(0.0, 1.9, 0.0);
             camera.yaw = yaw; camera.pitch = 2500;
             {}
             let ahead = me + vec(0.0, 0.0, 3.0).turned(yaw);
             space.draw(CRATE, ahead + vec(1.0, 0.0, 0.0), 3000, 0, 0, color(255, 220, 255));
             space.draw(GEM, ahead + vec(-1.0, 1.0, 0.0), 0, 5000, 0, WHITE);
             space.board(WISP, 0, ahead, 0.8, WHITE);
         }}",
        all[..lamps].concat()
    )
}

/// What both machines show at each stop of a walk, and that it is the same but for so many
/// pixels.
fn compared(pixels: usize, source: &str) -> Vec<Vec<[u8; 4]>> {
    let mut files = levels::files();
    let texts = [("cell.mesh", CELL), ("cell.level", LEVEL)];
    files.extend(texts.map(|(name, text)| (name.into(), text.into())));
    let mut machines = Target::SPACE.map(|target| machine(source, &files, target));
    let mut stops = Vec::new();
    for frame in 0..6 * 32 {
        for machine in &mut machines {
            machine.step([Pad(0); 2]).expect("it runs");
        }
        if frame % 32 == 28 {
            let [pc, console, nintendo] =
                machines.each_ref().map(|m| m.picture().as_chunks::<4>().0);
            // Faces that reach into each other: the PC draws one of them last.
            looks_like(pc, nintendo, 200, &format!("{frame} {source}"));
            let wrong = difference(pc, console).len();
            assert!(wrong <= pixels, "{wrong} differ at {frame}: {source}");
            stops.push(pc.to_vec());
        }
    }
    stops
}

/// How bright a picture is in all.
fn brightness(picture: &[[u8; 4]]) -> u64 {
    let parts = picture.iter().flat_map(|pixel| &pixel[..3]);
    parts.map(|part| u64::from(*part)).sum()
}

#[test]
fn lamps_light_a_room_as_on_the_other_machine() {
    let mut before = [0; 6];
    for lamps in 0..=4 {
        let stops = compared(700, &walk("0, false", "", lamps));
        let now: Vec<u64> = stops.iter().map(|stop| brightness(stop)).collect();
        if lamps == 1 {
            // It goes where the one who looks goes.
            let brighter = now.iter().zip(&before).all(|(now, dark)| *now > dark * 2);
            assert!(brighter, "{before:?} {now:?}");
        }
        assert!(now.iter().zip(&before).all(|(now, before)| now >= before));
        before.copy_from_slice(&now);
    }
}

#[test]
fn lamps_light_rooms_that_are_turned_and_mirrored() {
    for way in ["1, false", "2, true", "3, true"] {
        compared(700, &walk(way, "", 4));
    }
}

#[test]
fn lamps_shine_in_the_fog() {
    let fog = "space.fog(2.0, 9.0); screen.backdrop(color(32, 48, 64));";
    compared(1500, &walk("0, true", fog, 4));
}
