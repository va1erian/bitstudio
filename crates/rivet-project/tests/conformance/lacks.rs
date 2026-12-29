//! What a program asks for beyond what there is: both machines leave the same out, and the
//! PC says so.

use crate::common::machine;
use crate::figures::{BOX, LIMB};
use crate::levels;
use crate::meshes::difference;
use rivet_machine::{Lacks, Pad};
use rivet_project::{Target, Unsaved};

const WALKER: &str = "part body box.mesh 0 0.4 0\npart arm limb.mesh 0.5 0.3 0 on=body
move stand\npose 5 arm=0,0,40\nmove walk\npose 5 arm=0,80,0\n";
const GUARD: &str = "part body box.mesh 0 0.4 0\nmove guard\npose 5\n";

fn files() -> Unsaved {
    let mut files = levels::files();
    let texts = [
        ("box.mesh", BOX),
        ("limb.mesh", LIMB),
        ("walker.figure", WALKER),
        ("guard.figure", GUARD),
    ];
    files.extend(texts.map(|(name, text)| (name.into(), text.into())));
    files
}

/// The picture of the PC and what it says that it lacks, once a game has done `each` for a
/// while. The console has the same picture.
fn shown(each: &str, rate: u16) -> (Vec<[u8; 4]>, Lacks) {
    let source = format!(
        "let WALKER = figure(\"walker.figure\"); let GUARD = figure(\"guard.figure\");
         let mut hero: Entity = none;
         on start {{
             camera.at = vec(0.0, 1.0, -4.0);
             space.light(vec(0.8, -0.6, 0.5), color(60, 60, 60), color(20, 20, 20));
             hero = spawn(Pos {{ }}, Figure {{ figure: WALKER }});
         }}
         system each {{ {each} }}"
    );
    let mut files = files();
    let manifest = format!("title = \"Test\"\nkind = \"3d\"\nrate = {rate}\n");
    files.insert("rivet.toml".into(), manifest.into());
    let [pc, console] = Target::SPACE.map(|target| {
        let mut machine = machine(&source, &files, target);
        for _ in 0..20 {
            machine.step([Pad(0); 2]).expect("it runs");
        }
        let picture = machine.picture().as_chunks::<4>().0.to_vec();
        (picture, machine.lacks())
    });
    let wrong = difference(&pc.0, &console.0).len();
    assert!(wrong <= 100, "{wrong} differ: {each}");
    assert_eq!(console.1, Lacks::default(), "it cannot tell");
    pc
}

#[test]
fn a_fifth_lamp_is_left_out_and_told() {
    let lamp = |x: f64| format!("space.lamp(vec({x}, 1.0, -1.0), 4.0, color(90, 60, 30));");
    let four: String = [-1.0, 0.0, 1.0, 2.0].map(lamp).concat();
    let fifth = "space.lamp(vec(0.0, 0.5, -1.0), 6.0, color(0, 0, 255));";
    let lamps = Lacks {
        lamps: true,
        ..Lacks::default()
    };
    // At 30 pictures a second, only every other round has lamps.
    for rate in [30, 60] {
        let (lit, nothing) = shown(&four, rate);
        assert_eq!(nothing, Lacks::default());
        assert_eq!(shown(&format!("{four} {fifth}"), rate), (lit, lamps));
    }
}

#[test]
fn a_movement_that_is_lacking_is_the_first_one_and_told() {
    let movement = Lacks {
        movement: true,
        ..Lacks::default()
    };
    for rate in [30, 60] {
        let plays = |name| format!("hero[Figure].plays = movement(\"{name}\");");
        let (stands, nothing) = shown(&plays("stand"), rate);
        assert_eq!(nothing, Lacks::default());
        assert_eq!(shown(&plays("guard"), rate), (stands.clone(), movement));
        // It is said of a picture, and not of all that follow.
        let once = format!(
            "if screen.ticks < 6 {{ {} }} else {{ {} }}",
            plays("guard"),
            plays("walk")
        );
        let (walks, nothing) = shown(&once, rate);
        assert!(nothing == Lacks::default() && walks != stands);
    }
}
