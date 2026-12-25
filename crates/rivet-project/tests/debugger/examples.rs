//! A debugged game does exactly what the built one does.

use rivet_machine::{Button, Pad};
use rivet_pc::debug::{Debugger, Go, Outcome, Reason};
use rivet_project::{Project, Target};

/// Some presses of the buttons that get a game past its title and moving.
fn pads(frame: u32) -> [Pad; 2] {
    let held = match frame % 40 {
        5..8 => Button::Start as u16,
        15..25 => Button::Right as u16 | Button::A as u16,
        25..30 => Button::Down as u16,
        30..32 => Button::B as u16,
        _ => 0,
    };
    [Pad(held), Pad(0)]
}

/// Runs one frame, stopping at every statement if `single` asks for it.
fn debugged_frame(debugger: &mut Debugger, frame: u32, single: bool, stops: &mut u32) {
    loop {
        if single {
            debugger.go(Go::Into);
        }
        match debugger.run(pads(frame)) {
            Outcome::Frame => return,
            Outcome::Stopped(Reason::Step) if single => {
                *stops += 1;
                // Looking at a program must not change it either.
                if stops.is_multiple_of(97) {
                    look(debugger);
                }
            }
            other => panic!("frame {frame}: {other:?}"),
        }
    }
}

fn look(debugger: &Debugger) {
    let stack = debugger.stack();
    let innermost = stack.first().expect("a statement is in a function");
    assert!(
        innermost.line > 0 && innermost.file.starts_with("src/"),
        "{innermost:?}"
    );
    for frame in 0..stack.len() {
        debugger.locals(frame);
    }
    debugger.globals();
    debugger.entities();
    debugger.systems();
}

/// Compares `frames` frames of the example `name`, of which the first
/// `stepped` are run a statement at a time.
fn same(name: &str, frames: u32, stepped: u32) {
    let root = format!("{}/../../examples/{name}", env!("CARGO_MANIFEST_DIR"));
    let project = Project::open(root).expect("an example");
    let game = project.build(Target::Pc).expect("it builds");
    let mut machine = game.machine().expect("it loads");
    let image = project.build_debug().expect("it builds for debugging");
    let mut debugger = Debugger::new(image);
    let (mut sound, mut debugged_sound) = (Vec::new(), Vec::new());
    let mut stops = 0;
    for frame in 0..frames {
        machine.step(pads(frame)).expect("it runs");
        debugged_frame(&mut debugger, frame, frame < stepped, &mut stops);
        let same_picture = machine.picture() == debugger.picture();
        assert!(same_picture, "{name}: the pictures differ in frame {frame}");
        assert_eq!(
            machine.take_log(),
            debugger.take_log(),
            "{name}: frame {frame}"
        );
        machine.take_audio(&mut sound);
        debugger.take_audio(&mut debugged_sound);
        assert!(
            sound == debugged_sound,
            "{name}: the sound differs in frame {frame}"
        );
        sound.clear();
        debugged_sound.clear();
    }
    assert!(
        stepped == 0 || stops > stepped,
        "{name} stopped {stops} times"
    );
}

macro_rules! examples {
    ($($name:ident $stepped:ident),*) => {$(
        #[test]
        fn $name() {
            same(stringify!($name), 120, 0);
        }

        #[test]
        fn $stepped() {
            same(stringify!($name), 60, 60);
        }
    )*};
}

examples!(
    bricks bricks_stepped,
    chess chess_stepped,
    copper copper_stepped,
    emberfall emberfall_stepped,
    rally rally_stepped,
    shapes shapes_stepped
);
