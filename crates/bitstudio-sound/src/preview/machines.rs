//! One program on every machine, frame by frame.

use rivet_compiler::{Files, Options, Source};
use rivet_machine::{Button, Machine, Pad};
use rivet_project::{Game, Target};

use crate::model::{KEY_BITS, Script};

/// The frames a machine may take to say that it listens. The Super Nintendo
/// needs the most, as it sends its samples to the sound processor first.
const PATIENCE: u32 = 240;

/// The frames for which Start is held. A program sees it go down once.
const HELD: u64 = 3;

/// How many machines there are.
const COUNT: usize = Target::ALL.len();

/// A machine that waits for Start or plays, and its sound of the last frame.
struct Player {
    /// Or why it cannot play.
    machine: Result<Box<dyn Machine>, String>,
    sound: Vec<[f32; 2]>,
}

impl Player {
    fn step(&mut self, pads: [Pad; 2]) {
        self.sound.clear();
        let Ok(machine) = &mut self.machine else {
            return;
        };
        match machine.step(pads) {
            Ok(()) => machine.take_audio(&mut self.sound),
            Err(error) => self.machine = Err(error.to_string()),
        }
    }
}

/// The pad and the button that say a bit of a key's number, in the order of
/// [`KEY_BITS`](crate::model::KEY_BITS).
const KEY_BUTTONS: [(usize, Button); KEY_BITS.len()] = [
    (0, Button::A),
    (0, Button::B),
    (0, Button::C),
    (1, Button::A),
    (1, Button::B),
    (1, Button::C),
    (0, Button::Up),
];

fn pads(frame: u64, key: Option<u8>) -> [Pad; 2] {
    let mut pads = [Pad(0); 2];
    if frame < HELD {
        pads[0].0 |= Button::Start as u16;
    }
    let number = key.map_or(0, |key| key + 1);
    for (bit, (pad, button)) in KEY_BUTTONS.into_iter().enumerate() {
        if number >> bit & 1 == 1 {
            pads[pad].0 |= button as u16;
        }
    }
    pads
}

/// All machines, playing the same program from the same frame on.
pub struct Machines {
    /// In the order of [`Target::ALL`].
    players: [Player; COUNT],
    frame: u64,
}

impl Machines {
    /// Builds the program of a [`Script`] for every
    /// machine and runs each until it listens. A machine that cannot play it
    /// stays silent.
    pub fn ready(script: &Script) -> Machines {
        let machines = std::thread::scope(|scope| {
            let threads = Target::ALL.map(|target| scope.spawn(move || listening(script, target)));
            threads.map(|thread| {
                // The emulators contain their own panics; this is for the rest.
                let crashed = |_| Err("the build crashed".to_owned());
                thread.join().unwrap_or_else(crashed)
            })
        });
        Machines {
            players: machines.map(|machine| Player {
                machine,
                sound: Vec::new(),
            }),
            frame: 0,
        }
    }

    /// Runs one frame everywhere; the first one presses Start. A program of
    /// [`Book::keyboard`](crate::Book::keyboard) plays `key`, counted from 0.
    pub fn step(&mut self, key: Option<u8>) {
        let pads = pads(self.frame, key);
        for player in &mut self.players {
            player.step(pads);
        }
        self.frame += 1;
    }

    /// Runs `count` frames as fast as it can.
    pub fn skip(&mut self, count: u64) {
        let first = self.frame;
        std::thread::scope(|scope| {
            for player in &mut self.players {
                scope.spawn(move || {
                    for frame in first..first + count {
                        player.step(pads(frame, None));
                    }
                });
            }
        });
        self.frame += count;
    }

    /// The frames run since Start was pressed.
    pub fn frame(&self) -> u64 {
        self.frame
    }

    /// What `target` played in the last frame; nothing if it cannot.
    pub fn sound(&self, target: Target) -> &[[f32; 2]] {
        &self.players[place(target)].sound
    }

    /// The machines that cannot play, and why.
    pub fn problems(&self) -> Vec<(Target, String)> {
        let players = Target::ALL.into_iter().zip(&self.players);
        let problem = |(target, player): (Target, &Player)| {
            let reason = player.machine.as_ref().err()?;
            Some((target, reason.clone()))
        };
        players.filter_map(problem).collect()
    }
}

fn place(target: Target) -> usize {
    let found = Target::ALL.iter().position(|other| *other == target);
    found.unwrap_or(0)
}

/// Preview programs name no files.
struct NoFiles;

impl Files for NoFiles {
    fn read(&self, _path: &str) -> Result<Vec<u8>, String> {
        Err("a preview has no files".into())
    }
}

/// A machine whose program waits for Start.
fn listening(script: &Script, target: Target) -> Result<Box<dyn Machine>, String> {
    let source = |name: &str, text: &String| Source {
        name: name.into(),
        text: text.clone(),
    };
    let sources = [
        source("preview.rv", &script.code),
        source("preview.snd", &script.sounds),
    ];
    let options = Options {
        target,
        title: "Preview".into(),
        entities: 1,
        font: Default::default(),
        canvas: None,
    };
    let program = rivet_compiler::compile(&sources, &NoFiles, &options).map_err(|problems| {
        problems
            .first()
            .map_or(String::new(), |p| p.message.clone())
    })?;
    let game = Game::build(&program).map_err(|problem| problem.to_string())?;
    let mut machine = game.machine().map_err(|error| error.to_string())?;
    for _ in 0..PATIENCE {
        machine.step([Pad(0); 2]).map_err(|e| e.to_string())?;
        if listens(machine.picture()) {
            machine.take_audio(&mut Vec::new());
            return Ok(machine);
        }
    }
    Err("the program did not start".into())
}

/// Whether the backdrop is green. The machines have different shades of it.
fn listens(picture: &[u8]) -> bool {
    matches!(picture, [0..=60, 200..=255, 0..=60, ..])
}
