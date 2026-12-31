//! A level is the same place on both machines: what is drawn, what stands in it and where
//! one can go.

use std::path::Path;

use crate::all;
use crate::meshes::difference;
use crate::nintendo::looks_like;
use rivet_machine::Pad;
use rivet_project::{MANIFEST, Unsaved};

/// Lines of the level `yard.level`.
const LEVEL: &str = "light 0.5 -0.8 0.4 #ffd6aa #605c80
fog 6 22
backdrop #585070
near 9
mesh ground models/ground.mesh
mesh walls models/walls.mesh
mesh crate models/crate.mesh beyond 6 models/ramp.mesh
mesh terrace models/terrace.mesh
mesh ramp models/ramp.mesh
put ground 0 0 0 behind=3
put walls 0 0 0
put crate -3.5 0 4 yaw=3000 tint=#ff8080
put crate 3 1.5 6.5 yaw=5000 pitch=2000 roll=800 ghost
put terrace 0 0 9
put ramp 0 0 5
thing gem -2 0.8 1
thing gem 2 0.8 -8.5 phase=7
";

/// Somebody who goes up the ramp and then round and round, and says where they are.
const WALK: &str = "let YARD = level(\"yard.level\"); let GEM = mesh(\"models/gem.obj\");
    let mut feet: vec = vec(0.4, 0.0, 0.0);
    let mut way: vec = vec(0.0, 0.0, 0.11);
    struct Gem { phase: u16 }
    @place(GEM) fn gem(at: vec, phase: u16 = 3) -> Entity {
        log(phase as i32);
        spawn(Pos { at: at }, Model { mesh: GEM }, Gem { phase: phase })
    }
    on start { space.open(YARD); }
    system walk {
        // Both show the same while one stands still.
        if screen.ticks & 127 > 96 { return; }
        if screen.ticks > 70 { way = way.turned(400); }
        let next = space.slide(feet + vec(0.0, 0.4, 0.0), way, 0.7, 1.2);
        feet = vec(next.x, (feet.y - 0.1).max(space.floor(next)), next.z);
        camera.at = feet + vec(0.0, 1.5, 0.0);
        camera.yaw = way.yaw();
        camera.pitch = 1500;
        if screen.ticks & 7 == 0 {
            log((feet.x * 256.0) as i32); log((feet.y * 256.0) as i32);
            log((feet.z * 256.0) as i32);
        }
    }";

pub fn files() -> Unsaved {
    let yard = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/yard");
    let mut files = Unsaved::from([
        (MANIFEST.into(), "title = \"Test\"\nkind = \"3d\"\n".into()),
        ("yard.level".into(), LEVEL.into()),
    ]);
    for folder in ["models", "gfx"] {
        for file in std::fs::read_dir(yard.join(folder)).expect("the example") {
            let path = file.expect("a file").path();
            let name = path.file_name().expect("a name").to_string_lossy();
            let bytes = std::fs::read(&path).expect("it is there");
            files.insert(format!("{folder}/{name}"), bytes);
        }
    }
    files
}

#[test]
fn one_walks_through_a_level_as_on_the_other_machine() {
    let files = files();
    let mut machines = all(WALK, &files);
    let mut logs = [const { Vec::new() }; 4];
    for frame in 0..900 {
        for (machine, log) in machines.iter_mut().zip(&mut logs) {
            machine.step([Pad(0); 2]).expect("it runs");
            let lines = machine.take_log().into_iter();
            log.extend(lines.map(|line| line.parse::<i32>().expect("a number")));
        }
        if frame % 128 == 120 {
            let [pc, console, nintendo, own] =
                machines.each_ref().map(|m| m.picture().as_chunks::<4>().0);
            looks_like(own, nintendo, 15, &format!("{frame} levels"));
            let wrong = difference(pc, console).len();
            // As many as in the fog of `meshes.rs`.
            assert!(wrong <= 700, "{wrong} pixels differ at {frame}");
        }
    }
    let [pc, console, nintendo, own] = logs;
    assert_eq!(pc, own);
    let long = pc.len().min(console.len()).min(nintendo.len());
    assert_eq!(pc[..long], console[..long]);
    assert_eq!(pc[..long], nintendo[..long]);
    // The first gem is there at once and the other when one comes back to it.
    let gems = [pc[0], *pc.iter().find(|n| **n == 7).expect("the other gem")];
    assert_eq!(gems, [3, 7]);
    // One was on the terrace, which is 1.5 units high, and went on for long.
    assert!(pc.contains(&384) && long > 230, "{pc:?}");
}
