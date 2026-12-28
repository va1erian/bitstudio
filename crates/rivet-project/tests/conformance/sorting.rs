//! Faces with three and with four corners are sorted alike, also far away.

use rivet_machine::Pad;
use rivet_project::{MANIFEST, Target, Unsaved};

use crate::common::machine;

/// Two faces that both cover the middle of the picture.
const POINTS: &str = "point a -4 4 0\npoint b 4 4 0\npoint c 4 -4 0\npoint d -4 -4 0\n";

/// The pixel in the middle of a picture with a blue triangle and a red square, at these
/// distances.
fn middle(triangle: f32, square: f32, fog: &str, target: Target) -> [u8; 4] {
    let files = Unsaved::from([
        (MANIFEST.into(), b"title = \"T\"\nkind = \"3d\"\n".to_vec()),
        (
            "three.mesh".into(),
            format!("{POINTS}point e 0 -8 0\nface a b e #0000ff").into_bytes(),
        ),
        (
            "four.mesh".into(),
            format!("{POINTS}face a b c d #ff0000").into_bytes(),
        ),
    ]);
    let source = format!(
        "let THREE = mesh(\"three.mesh\"); let FOUR = mesh(\"four.mesh\");
         on start {{
             {fog}
             spawn(Pos {{ at: vec(0.0, 0.0, {triangle:?}) }}, Model {{ mesh: THREE }});
             spawn(Pos {{ at: vec(0.0, 0.0, {square:?}) }}, Model {{ mesh: FOUR }});
         }}"
    );
    let mut machine = machine(&source, &files, target);
    for _ in 0..12 {
        machine.step([Pad(0); 2]).expect("it runs");
    }
    machine.picture().as_chunks::<4>().0[120 * 320 + 160]
}

#[test]
fn a_triangle_is_not_nearer_than_it_is() {
    // Faces in the fog take another way through the console's program.
    for fog in ["", "space.fog(20.0, 200.0);"] {
        for target in Target::SPACE {
            for far in [10.0, 30.0, 60.0, 90.0] {
                let [red, _, blue, _] = middle(far + 0.5, far, fog, target);
                assert!(red > blue, "{target:?} {far} {fog}: the square is hidden");
                let [red, _, blue, _] = middle(far, far + 0.5, fog, target);
                assert!(blue > red, "{target:?} {far} {fog}: the triangle is hidden");
            }
        }
    }
}
