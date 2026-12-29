//! Smooth light on models: the same on both machines, and rounder than flat faces.

use crate::common::machine;
use crate::levels;
use crate::meshes::difference;
use crate::nintendo::looks_like;
use rivet_machine::Pad;
use rivet_project::Target;
use std::fmt::Write as _;

/// How many sides a ball has around, and how many rows of points.
type Size = (usize, usize);
const USUAL: Size = (10, 6);
/// One whose points do not fit in the fast memory of the console.
const LARGE: Size = (20, 12);

/// A ball of one unit, with a colour for each corner on one half of it and a texture on some
/// of the other. A lid that is not round lies on top.
fn ball(first: &str, (around, rows): Size) -> String {
    let mut text = format!("texture stone gfx/wall.png\n{first}\npoint top 0 1 0\n");
    let turn = std::f64::consts::TAU / around as f64;
    for row in 1..=rows {
        let down = std::f64::consts::PI * row as f64 / (rows + 1) as f64;
        for side in 0..around {
            let (x, z) = (side as f64 * turn).sin_cos();
            let (wide, y) = down.sin_cos();
            let _ = writeln!(text, "point p{row}_{side} {} {y} {}", x * wide, z * wide);
        }
    }
    for side in 0..around {
        let next = (side + 1) % around;
        let _ = writeln!(text, "face top p1_{next} p1_{side} #ffe0c0");
        for row in 1..rows {
            let below = row + 1;
            let [a, b] = [row, below].map(|row| format!("p{row}_{next}"));
            let [d, c] = [row, below].map(|row| format!("p{row}_{side}"));
            let _ = match (side % 5, row) {
                (0, _) => writeln!(
                    text,
                    "face {a}:0,0 {b}:0,16 {c}:16,16 {d}:16,0 texture=stone"
                ),
                (_, 3) => writeln!(text, "face {a}:#ff8080 {b}:#80ff80 {c}:#8080ff {d}"),
                _ => writeln!(text, "face {a} {b} {c} {d} #e0e0f0"),
            };
        }
    }
    text
}

/// Turns a ball in front of the camera, comes near to it, and puts one into a level too.
fn scene(more: &str) -> String {
    format!(
        "let BALL = mesh(\"ball.mesh\"); let CELL = level(\"cell.level\");
         on start {{
             space.open(CELL);
             space.light(vec(0.8, -0.6, 0.5), color(220, 200, 180), color(40, 48, 72)); {more}
         }}
         system turn {{
             let step = screen.ticks / 32;
             camera.at = vec(0.0, 0.3, (step as fix) * 0.4 - 4.0);
             {}
             space.draw(BALL, vec(-0.6, 0.0, 0.0), step * 5000, step * 3000, step * 900,
                 color(255, 240, 220));
         }}",
        if more.contains("fog") {
            ""
        } else {
            "if step > 2 { space.lamp(vec(0.6, 1.5, -1.0), 5.0, color(255, 120, 60)); }"
        }
    )
}

fn compared(first: &str, size: Size, more: &str) -> Vec<Vec<[u8; 4]>> {
    let mut files = levels::files();
    let level = "mesh ball ball.mesh\nput ball 1.3 0.2 0.8 yaw=9000 pitch=4000\n";
    let texts = [
        ("ball.mesh", ball(first, size)),
        ("cell.level", level.into()),
    ];
    files.extend(texts.map(|(name, text)| (name.into(), text.into())));
    let mut machines = Target::SPACE.map(|target| machine(&scene(more), &files, target));
    let mut stops = Vec::new();
    for frame in 0..6 * 32 {
        for machine in &mut machines {
            machine.step([Pad(0); 2]).expect("it runs");
        }
        if frame % 32 == 28 {
            let [pc, console, nintendo] =
                machines.each_ref().map(|m| m.picture().as_chunks::<4>().0);
            looks_like(pc, nintendo, 30, &format!("{frame} {first} {more}"));
            let wrong = difference(pc, console).len();
            assert!(wrong <= 500, "{wrong} differ at {frame}: {first} {more}");
            stops.push(pc.to_vec());
        }
    }
    stops
}

#[test]
fn a_ball_is_round_on_both_machines() {
    let flat = compared("", USUAL, "");
    let smooth = compared("smooth 80", USUAL, "");
    for (flat, smooth) in flat.iter().zip(&smooth) {
        let changed = difference(flat, smooth).len();
        assert!(
            changed > 2500,
            "light falls as before but for {changed} pixels"
        );
    }
}

#[test]
fn a_ball_is_round_in_the_fog() {
    compared(
        "smooth 80",
        USUAL,
        "space.fog(1.0, 6.0); screen.backdrop(color(32, 48, 64));",
    );
}

#[test]
fn a_large_ball_is_round_on_both_machines() {
    compared("smooth 80", LARGE, "");
}
