//! Rooms that are open at once, mirrored and turned, with a door between them that falls
//! shut and pictures over them: the same on both machines.

use crate::common::machine;
use crate::levels;
use crate::meshes::difference;
use crate::nintendo::looks_like;
use rivet_machine::Pad;
use rivet_project::{Target, Unsaved};

/// A room of 8 by 8 units whose far side is open in the middle, seen from inside. The right
/// wall has another texture than the left one.
const CELL: &str =
    "texture stone gfx/wall.png\ntexture wood gfx/crate.png\ntexture grass gfx/grass.png
point a -4 0 4\npoint b -1.5 0 4\npoint c 1.5 0 4\npoint d 4 0 4\npoint e 4 0 -4\npoint f -4 0 -4
point g -4 3 4\npoint h -1.5 3 4\npoint i 1.5 3 4\npoint j 4 3 4\npoint k 4 3 -4\npoint l -4 3 -4
face a:0,0 d:32,0 e:32,32 f:0,32 texture=grass
face g:0,0 h:32,0 b:32,32 a:0,32 texture=stone
face i:0,0 j:32,0 d:32,32 c:0,32 texture=stone
face j:0,0 k:32,0 e:32,32 d:0,32 texture=wood
face k:0,0 l:32,0 f:32,32 e:0,32 texture=stone
face l:0,0 g:32,0 a:32,32 f:0,32 texture=stone
";

/// It closes the opening, and is seen from both sides.
const SHUTTER: &str = "texture wood gfx/crate.png
point a -1.5 0 0\npoint b 1.5 0 0\npoint c 1.5 3 0\npoint d -1.5 3 0
face d:0,0 c:32,0 b:32,32 a:0,32 texture=wood
face c:0,0 d:32,0 a:32,32 b:0,32 texture=wood
";

const LEVEL: &str = "light 0.6 -0.7 0.4 #ffd6aa #605c80
fog 5 16
backdrop #203040
near 60
mesh cell cell.mesh
mesh shutter shutter.mesh
mesh crate models/crate.mesh
put cell 0 0 0
put crate 2.8 0 2.6 yaw=3000
put shutter 0 0 4 name=shutter
thing gem -2 0.8 2 yaw=5000
";

/// Somebody who goes from one room into the other, turns around and finds the door shut.
const WALK: &str = "let CELL = level(\"cell.level\"); let GEM = mesh(\"models/gem.obj\");
    let TREE = texture(\"gfx/tree.png\"); let WISP = texture(\"gfx/wisp.png\", 16, 16);
    let WHITE = color(255, 255, 255);
    let mut feet: vec = vec(0.9, 0.0, -2.6);
    let mut there: u8 = 0;
    @place(GEM) fn gem(at: vec, yaw: u16) -> Entity {
        log(yaw as i32); log((at.x * 256.0) as i32);
        spawn(Pos { at: at }, Turn { yaw: yaw }, Model { mesh: GEM })
    }
    on start {
        let here = space.open(CELL);
        there = space.add(CELL, vec(0.5, 0.0, 8.0), 2, true);
        space.switch(here, \"shutter\", false);
        space.switch(there, \"shutter\", false);
    }
    system walk {
        screen.draw(TREE, 0, -10, 150, WHITE);
        screen.draw(WISP, 1, 290, 20, color(255, 128, 0));
        screen.text(4, 170, \"ROOM\");
        screen.draw(WISP, 0, 20, 160, WHITE);
        // Both show the same while one stands still.
        if screen.ticks & 63 > 40 { return; }
        let ahead = screen.ticks < 200;
        if screen.ticks == 196 { space.switch(there, \"shutter\", true); }
        let way = if ahead { vec(0.004, 0.0, 0.08) } else { vec(0.0, 0.0, -0.08) };
        feet = space.slide(feet + vec(0.0, 0.4, 0.0), way, 0.6, 1.2) - vec(0.0, 0.4, 0.0);
        feet.y = space.floor(feet + vec(0.0, 0.4, 0.0));
        camera.at = feet + vec(0.0, 1.5, 0.0);
        camera.yaw = if ahead { 2000 } else { 34000 };
        if screen.ticks & 7 == 0 {
            log((feet.x * 256.0) as i32); log((feet.y * 256.0) as i32);
            log((feet.z * 256.0) as i32);
        }
    }";

fn files() -> Unsaved {
    let mut files = levels::files();
    for (name, text) in [
        ("cell.mesh", CELL),
        ("shutter.mesh", SHUTTER),
        ("cell.level", LEVEL),
    ] {
        files.insert(name.into(), text.into());
    }
    files
}

#[test]
fn one_goes_through_a_door_into_a_mirrored_room_as_on_the_other_machine() {
    let files = files();
    let mut machines = Target::SPACE.map(|target| machine(WALK, &files, target));
    let mut logs = [const { Vec::new() }; 3];
    for frame in 0..500 {
        for (machine, log) in machines.iter_mut().zip(&mut logs) {
            machine.step([Pad(0); 2]).expect("it runs");
            let lines = machine.take_log().into_iter();
            log.extend(lines.map(|line| line.parse::<i32>().expect("a number")));
        }
        if frame % 64 == 60 {
            let [pc, console, nintendo] =
                machines.each_ref().map(|m| m.picture().as_chunks::<4>().0);
            looks_like(pc, nintendo, 40, &format!("{frame} rooms"));
            let wrong = difference(pc, console).len();
            // As many as in the fog of `meshes.rs`.
            assert!(wrong <= 700, "{wrong} pixels differ at {frame}");
        }
    }
    let [pc, console, nintendo] = logs;
    let long = pc.len().min(console.len()).min(nintendo.len());
    assert_eq!(pc[..long], console[..long]);
    assert_eq!(pc[..long], nintendo[..long]);
    // The gem of the second room is on the other side, and turned with it.
    assert_eq!(pc[..4], [5000, -512, 32768 - 5000, -384]);
    let places: Vec<&[i32]> = pc[4..long].chunks(3).collect();
    let farthest = places.iter().map(|place| place[2]).max();
    // The doors are at 4 units, and nobody comes nearer than 0.6 to one that is shut.
    let (inside, held) = (5 * 256, (4.6 * 256.0) as i32);
    assert!(farthest > Some(inside), "{places:?}");
    let last = places[places.len() - 5..].iter();
    let last: Vec<i32> = last.map(|place| place[2]).collect();
    assert_eq!(last, [held; 5]);
}
