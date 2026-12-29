//! Textures near the camera. The drawing chip knows nothing of depth, so that they are not
//! where they belong on a face that goes away. How far off they are is seen in a picture.

use crate::common::machine;
use rivet_machine::{Pad, encode_png};
use rivet_project::{MANIFEST, Target, Unsaved};

/// How large the faces of the wall are, and how many texels are on them.
const FACE: f64 = 3.0;
const TEXELS: f64 = 32.0;
/// From how deep on the wall begins, and how many faces long it is.
const FIRST: i32 = -3;
const FACES: i32 = 8;
const LENS: f64 = 200.0;
/// The height of the camera, half way up the wall.
const EYES: f64 = 1.5;

/// After so many texels to the right and down, the colours of the texture begin again.
const PERIODS: [i32; 2] = [16, 15];

/// A texture that tells in red and green which texel one sees.
fn texture() -> Vec<u8> {
    let part = |texel: i32, axis: usize| ((texel % PERIODS[axis]) * 16 + 8) as u8;
    let side = 0..TEXELS as i32;
    let texel = |y: i32, x: i32| [part(x, 0), part(y, 1), 128, 255];
    let pixels: Vec<_> = side
        .clone()
        .flat_map(|y| side.clone().map(move |x| texel(y, x)))
        .collect();
    encode_png(TEXELS as u32, TEXELS as u32, pixels.as_flattened()).expect("a picture")
}

/// A wall on the right of the camera, along the way it looks.
fn wall() -> String {
    let mut text = String::from("texture t t.png\n");
    for n in 0..=FACES {
        let z = FIRST + n * FACE as i32;
        text += &format!("point top{n} 0 {FACE} {z}\npoint foot{n} 0 0 {z}\n");
    }
    for n in 0..FACES {
        let far = n + 1;
        text += &format!("face top{far}:0,0 top{n}:32,0 foot{n}:32,32 foot{far}:0,32 texture=t\n");
    }
    text
}

/// The texel that belongs at a pixel, if the wall is `beside` the camera.
fn texel_at(x: i32, y: i32, beside: f64) -> [f64; 2] {
    let depth = LENS * beside / f64::from(x - 160);
    let below_top = FACE - EYES + f64::from(y - 120) * depth / LENS;
    let along = (f64::from(FIRST) - depth).rem_euclid(FACE);
    [along, below_top].map(|at| at / FACE * TEXELS)
}

/// How many texels the picture of the wall is off at most, and how many pixels it has.
fn worst(target: Target, beside: f64) -> (f64, usize) {
    let source = format!(
        "let WALL = mesh(\"wall.mesh\");
         on start {{
             camera.at = vec(0.0, {EYES:?}, 0.0);
             space.lens({LENS});
             space.light(vec(0.0, -1.0, 0.0), color(0, 0, 0), color(255, 255, 255));
         }}
         system show {{ space.draw(WALL, vec({beside:?}, 0.0, 0.0), 0, 0, 0, color(255, 255, 255)); }}"
    );
    let mut files = Unsaved::from([
        (
            MANIFEST.into(),
            b"title = \"Test\"\nkind = \"3d\"\nrate = 30\n".to_vec(),
        ),
        ("wall.mesh".into(), wall().into_bytes()),
    ]);
    files.insert("t.png".into(), texture());
    let mut machine = machine(&source, &files, target);
    for _ in 0..24 {
        machine.step([Pad(0); 2]).expect("it runs");
    }
    let (mut worst, mut count) = (0f64, 0);
    let pixels = machine.picture().as_chunks::<4>().0;
    for (at, pixel) in pixels.iter().enumerate().filter(|(_, p)| p[2] != 0) {
        let [x, y] = [at % 320, at / 320].map(|n| n as i32);
        let right = texel_at(x, y, beside);
        let beside_it = texel_at(x - 1, y, beside);
        for axis in 0..2 {
            let shown = f64::from(pixel[axis]) / 16.0;
            // What is far away has several texels in a pixel, any of which is right.
            let in_pixel = apart(right[axis], beside_it[axis], TEXELS);
            let off = apart(shown, right[axis], PERIODS[axis].into());
            worst = worst.max(off - in_pixel);
        }
        count += 1;
    }
    (worst, count)
}

/// How far two places are from each other, if everything begins again after `period`.
fn apart(a: f64, b: f64, period: f64) -> f64 {
    let there = (a - b).rem_euclid(period);
    there.min(period - there)
}

/// By how much a texture may bend on a console that knows nothing of depth, and what is not known about it: a colour tells which texel
/// it is and not where on it, and the console's shades are a quarter of a step off.
const BENT: f64 = 2.0 + 0.5 + 0.25;
/// The same where it does not bend: half a texel, since the first and the last of a face are
/// only half as wide as the others, what a colour does not tell, and as much for corners on
/// whole pixels.
const STRAIGHT: f64 = 0.5 + 0.5 + 0.5;

#[test]
fn no_texel_is_far_from_where_it_belongs() {
    for target in Target::SPACE {
        for beside in [0.5, 1.0, 2.0] {
            let (worst, count) = worst(target, beside);
            let what = format!("{} and a wall at {beside}", target.title());
            assert!(count > 15_000, "{what}: only {count} pixels");
            let most = match target {
                Target::Pc3d => STRAIGHT,
                _ => BENT,
            };
            assert!(worst <= most, "{what}: {worst:.2} texels");
        }
    }
}
