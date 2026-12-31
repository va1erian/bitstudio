//! Figures and models of another size: the same on both machines, and lit as others are.

use crate::all;
use crate::levels;
use crate::meshes::difference;
use crate::nintendo::looks_like;
use rivet_machine::Pad;

type Picture = Vec<[u8; 4]>;

/// A box around its middle whose faces have colours of their own.
pub const BOX: &str = "smooth 0
point a -0.3 -0.4 -0.2\npoint b 0.3 -0.4 -0.2\npoint c 0.3 0.4 -0.2\npoint d -0.3 0.4 -0.2
point e -0.3 -0.4 0.2\npoint f 0.3 -0.4 0.2\npoint g 0.3 0.4 0.2\npoint h -0.3 0.4 0.2
face d c b a #f0f0f0\nface g h e f #f0c080\nface h d a e #80f0c0\nface c g f b #80c0f0
face h g c d #f08080\nface a b f e #808080
";

/// Something that hangs from its middle.
pub const LIMB: &str = "point a -0.1 0 0\npoint b 0.1 0 0\npoint c 0 0 0.15\npoint d 0 -0.8 0
face a c b #ffffff\nface b d a #c0c0ff\nface c d b #ffc0c0\nface a d c #c0ffc0
";

const DANCER: &str = "
part body  box.mesh  0 1.2 0
part head  box.mesh  0 0.7 0      on=body
part left  limb.mesh -0.4 0.3 0   on=body
part right limb.mesh 0.4 0.3 0    on=body
part hand  0 -0.8 0  on=right
move stand
pose 10
move dance
pose 7  body=20,0,5  left=0,60,0,0,0.1,0  right=0,-60,30
pose 9  body=-20,10,0,0,0.2,0  head=40,0,10  left=0,0,-80  right=0,0,80
pose 5  body=0,-15,0  head=off  right=90,45,0
";

/// Two frames of a game on both machines, which are the same but for so many pixels.
fn compared(source: &str, most: usize) -> [Picture; 2] {
    let mut files = levels::files();
    let texts = [
        ("box.mesh", BOX),
        ("limb.mesh", LIMB),
        ("dancer.figure", DANCER),
    ];
    files.extend(texts.map(|(name, text)| (name.into(), text.into())));
    let mut machines = all(source, &files);
    // The console shows a picture three frames later, and no pose begins in those.
    [12, 30].map(|frames| {
        let [pc, console, nintendo, own] = machines.each_mut().map(|machine| {
            for _ in 0..frames {
                machine.step([Pad(0); 2]).expect("it runs");
            }
            machine.picture().as_chunks::<4>().0.to_vec()
        });
        looks_like(&own, &nintendo, 30, source);
        let wrong = difference(&pc, &console).len();
        assert!(wrong <= most, "{wrong} differ after {frames}: {source}");
        assert!(pc.iter().any(|pixel| *pixel != pc[0]), "nothing is there");
        pc
    })
}

fn game(start: &str, each: &str) -> String {
    format!(
        "let DANCER = figure(\"dancer.figure\"); let BOX = mesh(\"box.mesh\");
         on start {{
             space.light(vec(0.8, -0.6, 0.5), color(200, 190, 180), color(40, 48, 72));
             camera.at = vec(0.0, 1.0, -4.0);
             {start}
         }}
         system each {{ {each} }}"
    )
}

const DANCING: &str = "figure: DANCER, plays: movement(\"dance\")";

#[test]
fn a_figure_moves_alike_on_both_machines() {
    let start = format!(
        "spawn(Pos {{ at: vec(-1.0, 0.0, 0.0) }}, Figure {{ {DANCING} }});
         spawn(Pos {{ at: vec(1.0, 0.0, 0.0) }}, Turn {{ yaw: 9000, pitch: 3000 }},
             Figure {{ {DANCING}, tick: 14, tint: color(255, 200, 160) }});"
    );
    let [first, later] = compared(&game(&start, ""), 200);
    assert!(difference(&first, &later).len() > 3000, "nobody dances");
    let lamp = "space.lamp(vec(0.0, 1.5, -1.5), 4.0, color(255, 120, 60));";
    compared(&game(&start, lamp), 200);
}

#[test]
fn changed_parts_are_alike_on_both_machines() {
    let start = |changes: &str| {
        format!(
            "let who = spawn(Pos {{ at: vec(-1.2, 0.0, 0.0) }}, Turn {{ yaw: 5000 }},
                 Figure {{ {DANCING}, tint: color(255, 220, 200) }});
             spawn(Pos {{ at: vec(1.6, 0.0, 0.0) }}, Figure {{ {DANCING} }});
             {changes}"
        )
    };
    let changes = "space.hide_part(who, \"left\");
        space.swap_part(who, \"hand\", BOX);
        space.tint_part(who, \"body\", color(90, 255, 120));";
    let lamp = "space.lamp(vec(0.0, 1.5, -1.5), 4.0, color(255, 120, 60));";
    for each in ["", lamp] {
        let [usual, _] = compared(&game(&start(""), each), 200);
        let [changed, _] = compared(&game(&start(changes), each), 200);
        let different = difference(&usual, &changed);
        assert!(different.len() > 1000, "only {} changed", different.len());
        // The other one is as it was.
        let right = different.iter().filter(|at| *at % 320 > 190).count();
        assert_eq!(right, 0);
    }
}

#[test]
fn sizes_are_alike_on_both_machines() {
    let start = format!(
        "spawn(Pos {{ at: vec(-1.2, 0.0, 0.0) }}, Turn {{ yaw: 60000 }},
             Figure {{ {DANCING}, size: vec(1.5, 0.6, 1.2) }});
         spawn(Pos {{ at: vec(0.8, 0.0, 0.0) }}, Turn {{ yaw: 9000, pitch: 2000, roll: 3000 }},
             Model {{ mesh: BOX, size: vec(4.0, 0.25, 1.0) }});
         spawn(Pos {{ at: vec(0.8, 1.5, 0.0) }},
             Model {{ mesh: BOX, size: vec(0.25, 2.0, 0.5) }});"
    );
    compared(&game(&start, ""), 200);
    let lamp = "space.lamp(vec(0.0, 1.5, -1.5), 4.0, color(255, 120, 60));";
    compared(&game(&start, lamp), 200);
}

#[test]
fn a_figure_glides_alike_on_both_machines() {
    // Held where it is on its way, as a console shows each picture later.
    let halfway = |glide: u8| {
        let start = format!(
            "spawn(Pos {{ at: vec(-1.0, 0.0, 0.0) }}, Figure {{ {DANCING}, tick: 4, still: true, glide: {glide} }});
             spawn(Pos {{ at: vec(1.0, 0.0, 0.0) }}, Figure {{ figure: DANCER, glide: {glide} }}, Later);"
        );
        let each = "for (figure: mut Figure, Later) {
            if screen.ticks == 2 { figure.plays = movement(\"dance\"); }
            if screen.ticks == 6 { figure.still = true; }
        }";
        let source = format!("struct Later;\n{}", game(&start, each));
        let [_, later] = compared(&source, 200);
        later
    };
    let (snaps, glides) = (halfway(0), halfway(9));
    for half in [0..160, 160..320] {
        let moved = difference(&snaps, &glides);
        let moved = moved.iter().filter(|at| half.contains(&(*at % 320)));
        assert!(moved.count() > 500, "nothing glides in {half:?}");
    }
}

/// The colours in a picture that are not the backdrop, brightest channel first.
fn colors(picture: &Picture) -> Vec<[u8; 4]> {
    let mut colors: Vec<[u8; 4]> = picture
        .iter()
        .filter(|p| **p != picture[0])
        .copied()
        .collect();
    colors.sort_unstable();
    colors.dedup();
    colors
}

#[test]
fn a_size_changes_no_light() {
    // Two boxes that fill the middle of the picture show the same faces in the same colours.
    let scene = |size: &str, lamp: &str| {
        let start = format!(
            "spawn(Pos {{ at: vec(0.0, 1.0, 0.0) }}, Turn {{ yaw: 7000, pitch: 5000 }},
                 Model {{ mesh: BOX, size: {size} }});"
        );
        let [_, later] = compared(&game(&start, lamp), 100);
        colors(&later)
    };
    for lamp in [
        "",
        "space.lamp(vec(1.0, 2.0, -1.5), 5.0, color(200, 120, 60));",
    ] {
        let usual = scene("vec(1.0, 1.0, 1.0)", lamp);
        assert!(usual.len() >= 3, "{usual:?}");
        for size in [
            "vec(1.6, 1.6, 1.6)",
            "vec(0.5, 0.5, 0.5)",
            "vec(1.5, 0.75, 2.0)",
        ] {
            let sized = scene(size, lamp);
            let near = |a: &[u8; 4], b: &[u8; 4]| (0..3).all(|n| a[n].abs_diff(b[n]) <= 8);
            for color in &sized {
                let known = usual.iter().any(|usual| near(usual, color));
                assert!(known, "{color:?} is not among {usual:?}: {size} {lamp}");
            }
        }
    }
}
