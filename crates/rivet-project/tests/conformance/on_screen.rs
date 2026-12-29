//! A program finds the pixel where a place is seen.

use rivet_machine::Pad;
use rivet_project::{MANIFEST, Target, Unsaved};

use crate::ALIKE;
use crate::common::machine;

/// A sheet that has a corner at its place and is seen from everywhere before it.
const FLAG: &str = "point a 0 0 0\npoint b -0.5 0.5 0\npoint c 0.5 0.5 0\nface a b c\nface a c b";

/// What a program logs, and its picture then.
fn run(source: &str, target: Target) -> (Vec<i32>, Vec<[u8; 4]>) {
    let files = Unsaved::from([
        (
            MANIFEST.into(),
            "title = \"Test\"\nkind = \"3d\"\nrate = 30\n".into(),
        ),
        ("flag.mesh".into(), FLAG.into()),
    ]);
    let mut machine = machine(source, &files, target);
    let mut lines = Vec::new();
    for _ in 0..24 {
        machine.step([Pad(0); 2]).expect("it runs");
        lines.extend(machine.take_log());
    }
    let numbers = lines.iter().map(|line| line.parse().expect("a number"));
    let picture = machine.picture().as_chunks::<4>().0.to_vec();
    (numbers.collect(), picture)
}

#[test]
fn the_pixel_of_a_place_is_the_one_where_it_is_drawn() {
    for (at, yaw, pitch, lens) in [
        ("0.0, 0.0, 6.0", 0, 0, 256),
        ("2.0, -1.5, 5.0", 2000, 1000, 256),
        ("-3.5, 1.0, 9.0", 64_000, 63_500, 300),
        ("-90.0, 20.0, 40.0", 53_000, 64_000, 700),
    ] {
        let source = format!(
            "let FLAG = mesh(\"flag.mesh\");
             on start {{
                 camera.yaw = {yaw}; camera.pitch = {pitch}; space.lens({lens});
                 let seen = space.on_screen(vec({at}));
                 log(seen.x as i32); log(seen.y as i32); log((seen.z * 100.0) as i32);
             }}
             system show {{ space.draw(FLAG, vec({at}), {yaw}, 0, 0, color(255, 255, 255)); }}"
        );
        let [pc, console] = ALIKE.map(|target| run(&source, target));
        assert_eq!(pc.0, console.0, "{at}");
        let [x, y, depth] = pc.0[..] else {
            panic!("{:?}", pc.0);
        };
        assert!(depth > 500, "{at}: {depth}");
        for (_, picture) in [pc, console] {
            // The lowest pixel that is lit is the tip, on which three edges leave nothing.
            let lit = (0..picture.len()).rfind(|n| picture[*n][0] > 100);
            let lit = lit.expect("it is seen") as i32;
            let off = [lit % 320 - x, lit / 320 - y];
            assert!(
                (-2..=2).contains(&off[0]) && (-3..=0).contains(&off[1]),
                "{at}: {off:?}"
            );
        }
    }
}

#[test]
fn a_place_that_is_not_seen_is_told_from_others() {
    let place = |at: &str| {
        format!(
            "seen = space.on_screen(vec({at}));
             log(seen.x as i32); log(seen.y as i32); log(seen.z as i32);"
        )
    };
    let places = [
        // Behind the camera, at it, and too far away.
        "1.0, 1.0, -3.0",
        "0.0, 0.0, 0.0",
        "0.0, 0.0, 256.0",
        // Beside the picture, and so far beside it that it no longer counts.
        "-9.0, 0.0, 8.0",
        "30.0, -30.0, 1.0",
        "1.0, 0.0, 0.0001",
    ];
    let source = format!(
        "on start {{ let mut seen = vec(0.0, 0.0, 0.0); {} }}",
        places.map(place).concat()
    );
    for target in Target::SPACE {
        let (found, _) = run(&source, target);
        let wanted = [
            [0; 3],
            [0; 3],
            [0; 3],
            [-128, 120, 8],
            [800, 600, 1],
            [800, 120, 0],
        ];
        assert_eq!(found, wanted.concat(), "on {}", target.title());
    }
}
