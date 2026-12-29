//! The stick of a pad, as a 3D project sees it on every machine it runs on.

mod common;

use common::machine;
use rivet_machine::{Button, Machine, Pad, Stick};
use rivet_project::{MANIFEST, Target, Unsaved};

/// What a turn sees of a pad: the stick in 1000ths, `x` and `z`, and the directions held and
/// just pressed. A fraction below 0 counts as one more.
type Turn = [i32; 4];

/// Begins what a turn tells, as a frame may end in the middle of that.
const BEGIN: i32 = 99_999;

const TELLS: &str = "system tell {
    let way = pad.stick; log(99999);
    log((way.x * 1000.0) as i32); log((way.z * 1000.0) as i32);
    log(pad.up as i32 | (pad.down as i32 << 1) | (pad.left as i32 << 2) | (pad.right as i32 << 3));
    log(pad.pressed.up as i32 | (pad.pressed.right as i32 << 3));
}";

fn started(target: Target) -> Box<dyn Machine> {
    let files = Unsaved::from([(MANIFEST.into(), "title = \"Test\"\nkind = \"3d\"\n".into())]);
    let mut machine = machine(TELLS, &files, target);
    for _ in 0..90 {
        machine.step([Pad::default(); 2]).expect("it runs");
    }
    machine
}

/// The turns of some frames with this pad held.
fn turns(machine: &mut dyn Machine, pad: Pad, frames: u32) -> Vec<Turn> {
    machine.take_log();
    for _ in 0..frames {
        machine.step([pad, Pad::default()]).expect("it runs");
    }
    let log = machine.take_log();
    let log: Vec<i32> = log
        .iter()
        .map(|line| line.parse().expect("a number"))
        .collect();
    let whole = log.split(|told| *told == BEGIN).skip(1);
    whole.filter_map(|turn| turn.try_into().ok()).collect()
}

/// What a machine sees of a pad once it has it.
fn seen(machine: &mut dyn Machine, pad: Pad) -> Turn {
    *turns(machine, pad, 8).last().expect("turns")
}

fn at(x: i8, up: i8) -> Pad {
    Pad::default().with_stick(Stick { x, up })
}

#[test]
fn a_stick_is_the_same_on_all_machines() {
    let places = [-127, -108, -75, -64, -48, -47, -9, 0, 20, 33, 63, 90, 127];
    let mut pads: Vec<Pad> = places
        .iter()
        .flat_map(|x| places.map(|up| at(*x, up)))
        .collect();
    pads.push(at(5, 5) | Pad(Button::Up as u32));
    let [pc, consoles @ ..] = Target::SPACE.map(|target| {
        let mut machine = started(target);
        pads.iter()
            .map(|pad| seen(machine.as_mut(), *pad))
            .collect::<Vec<Turn>>()
    });
    for (at, (pad, pc)) in pads.iter().zip(&pc).enumerate() {
        for (console, target) in consoles.iter().zip(&Target::SPACE[1..]) {
            // A stick of a Nintendo 64 goes 90 steps to each side and not 127, which can be
            // on the other side of where a direction begins to be held.
            let rough = *target == Target::Nintendo64;
            let step = if rough { 16 } else { 0 };
            let console = console[at];
            let near = (0..2).all(|part| pc[part].abs_diff(console[part]) <= step);
            let Stick { x, up } = pad.stick();
            let between = [x, up].iter().any(|part| [63, 64].contains(&part.abs()));
            let same = near && (rough && between || pc[2..] == console[2..]);
            assert!(same, "{:?}: {pc:?} and {console:?}", pad.stick());
        }
        let far = f64::from(pc[0]).hypot(f64::from(pc[1]));
        assert!(far <= 1002.0, "{:?} is {far} long", pad.stick());
    }
}

#[test]
fn a_stick_goes_where_it_is_pushed_and_rests_near_the_middle() {
    let mut machine = started(Target::Pc3d);
    let mut seen = |pad| seen(machine.as_mut(), pad);
    let held = |button: Button| button as i32;
    // All the way before its end.
    assert_eq!(seen(at(0, 108)), [0, 1000, held(Button::Up), 0]);
    assert_eq!(seen(at(-127, 0)), [-1000, 0, held(Button::Left), 0]);
    // Slowly, too slowly for a direction.
    let [x, z, directions, _] = seen(at(0, -63));
    assert_eq!((x, directions), (0, 0));
    assert!((-260..=-240).contains(&z), "{z}");
    // The farthest off that psx-spx has of a stick nobody touches (`docs/ps1-hardware.md`).
    assert_eq!(seen(at(16, -44)), [0; 4]);
    // One long when pushed aslant, too.
    let [x, z, directions, _] = seen(at(127, 127));
    assert_eq!(directions, held(Button::Up) | held(Button::Right));
    assert!((706..=707).contains(&x) && x == z, "{x}, {z}");
}

#[test]
fn directions_are_a_stick_too() {
    for target in Target::SPACE {
        let mut machine = started(target);
        let mut seen = |buttons: &[Button]| {
            let buttons = buttons.iter().fold(0, |all, button| all | *button as u32);
            let [x, z, ..] = seen(machine.as_mut(), Pad(buttons));
            [x, z]
        };
        assert_eq!(seen(&[]), [0, 0]);
        assert_eq!(seen(&[Button::Up]), [0, 1000]);
        assert_eq!(seen(&[Button::Left]), [-1000, 0]);
        let [x, z] = seen(&[Button::Down, Button::Right]);
        assert_eq!([x, z], [707, -708]);
        assert_eq!(seen(&[Button::Up, Button::Down]), [0, 0]);
        // Two that undo each other do not slow a third one.
        let three = [Button::Up, Button::Down, Button::Left];
        assert_eq!(seen(&three), [-1000, 0]);
    }
}

#[test]
fn a_direction_of_the_stick_is_pressed_once() {
    for target in Target::SPACE {
        let mut machine = started(target);
        let turns = turns(machine.as_mut(), at(100, 0), 12);
        let pressed = turns.iter().filter(|turn| turn[3] == 8).count();
        assert_eq!(pressed, 1, "{target:?}: {turns:?}");
    }
}
