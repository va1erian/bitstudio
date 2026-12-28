//! One program on every machine, frame by frame.

use rivet_compiler::{Options, Source};
use rivet_machine::{Button, Machine, Pad};
use rivet_mir::Kind;
use rivet_project::{Game, Target};

use crate::model::{Script, key_buttons};

/// The frames a machine may take to say that it listens. The Super Nintendo
/// needs the most, as it sends its samples to the sound processor first.
const PATIENCE: u32 = 240;

/// The frames for which Start is held. A program sees it go down once.
const HELD: u64 = 3;

/// A machine that waits for Start or plays, and its sound of the last frame.
struct Player {
    target: Target,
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

/// The pads that begin a piece.
fn begin(frame: u64) -> [Pad; 2] {
    let start = if frame < HELD {
        Button::Start as u16
    } else {
        0
    };
    [Pad(start), Pad(0)]
}

/// The pads that say which key is held.
fn hold(kind: Kind, key: Option<u8>) -> [Pad; 2] {
    let mut pads = [Pad(0); 2];
    let mut number = key.map_or(0, |key| key + 1);
    for &(pad, button, weight) in key_buttons(kind).iter().rev() {
        if number >= weight {
            number -= weight;
            pads[pad].0 |= button as u16;
        }
    }
    pads
}

/// All machines, playing the same program from the same frame on.
pub struct Machines {
    kind: Kind,
    /// Whether the program plays the keys of a keyboard.
    keys: bool,
    /// In the order of [`Kind::targets`].
    players: Vec<Player>,
    frame: u64,
}

impl Machines {
    /// Builds the program of a [`Script`] for every
    /// machine and runs each until it listens. A machine that cannot play it
    /// stays silent.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn ready(script: &Script) -> Machines {
        let kind = script.project;
        let players = std::thread::scope(|scope| {
            let begun = |target| (target, scope.spawn(move || listening(script, target)));
            let threads: Vec<_> = kind.targets().iter().copied().map(begun).collect();
            let done = threads.into_iter().map(|(target, thread)| Player {
                target,
                // The emulators contain their own panics; this is for the rest.
                machine: (thread.join()).unwrap_or_else(|_| Err("the build crashed".into())),
                sound: Vec::new(),
            });
            done.collect()
        });
        Machines::of(script, players)
    }

    fn of(script: &Script, players: Vec<Player>) -> Machines {
        Machines {
            kind: script.project,
            keys: script.keys,
            players,
            frame: 0,
        }
    }

    /// The machines, in the order in which tools list them.
    pub fn targets(&self) -> &'static [Target] {
        self.kind.targets()
    }

    /// Runs one frame everywhere; the first one presses Start. A program of
    /// [`Book::keyboard`](crate::Book::keyboard) plays `key`, counted from 0.
    pub fn step(&mut self, key: Option<u8>) {
        let pads = match self.keys {
            true => hold(self.kind, key),
            false => begin(self.frame),
        };
        for player in &mut self.players {
            player.step(pads);
        }
        self.frame += 1;
    }

    /// Runs `count` frames as fast as it can.
    #[cfg(target_arch = "wasm32")]
    pub fn skip(&mut self, count: u64) {
        let keys = self.keys;
        for _ in 0..count {
            let pads = if keys { [Pad(0); 2] } else { begin(self.frame) };
            self.players.iter_mut().for_each(|player| player.step(pads));
            self.frame += 1;
        }
    }

    /// Runs `count` frames as fast as it can.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn skip(&mut self, count: u64) {
        let (first, keys) = (self.frame, self.keys);
        std::thread::scope(|scope| {
            for player in &mut self.players {
                scope.spawn(move || {
                    for frame in first..first + count {
                        player.step(if keys { [Pad(0); 2] } else { begin(frame) });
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
        let player = self.players.iter().find(|player| player.target == target);
        player.map_or(&[], |player| &player.sound)
    }

    /// The machines that cannot play, and why.
    pub fn problems(&self) -> Vec<(Target, String)> {
        let problem = |player: &Player| {
            let reason = player.machine.as_ref().err()?;
            Some((player.target, reason.clone()))
        };
        self.players.iter().filter_map(problem).collect()
    }

    /// Whether no machine can play.
    pub fn silent(&self) -> bool {
        self.players.iter().all(|player| player.machine.is_err())
    }
}

/// The machines of a script being got ready: with a thread for each on a PC, and so all
/// at once.
#[cfg(not(target_arch = "wasm32"))]
pub(super) struct Readying;

#[cfg(not(target_arch = "wasm32"))]
impl Readying {
    pub fn new(_: &Script) -> Readying {
        Readying
    }

    /// Gets them ready.
    pub fn go_on(&mut self, script: &Script) -> Option<Machines> {
        Some(Machines::ready(script))
    }
}

/// The machines of a script being got ready, a little at a time.
#[cfg(target_arch = "wasm32")]
pub(super) struct Readying {
    /// Those to come, the next one last.
    targets: Vec<Target>,
    starting: Option<(Target, Starting)>,
    players: Vec<Player>,
}

#[cfg(target_arch = "wasm32")]
impl Readying {
    pub fn new(script: &Script) -> Readying {
        Readying {
            targets: script.project.targets().iter().rev().copied().collect(),
            starting: None,
            players: Vec::new(),
        }
    }

    /// Goes on, and returns the machines once all are ready.
    pub fn go_on(&mut self, script: &Script) -> Option<Machines> {
        let (target, machine) = match self.starting.take() {
            Some((target, starting)) => match starting.step() {
                Ok(Began::Starts(starting)) => {
                    self.starting = Some((target, starting));
                    return None;
                }
                Ok(Began::Listens(machine)) => (target, Ok(machine)),
                Err(problem) => (target, Err(problem)),
            },
            None => {
                let Some(target) = self.targets.pop() else {
                    return Some(Machines::of(script, std::mem::take(&mut self.players)));
                };
                match Starting::new(script, target) {
                    Ok(starting) => {
                        self.starting = Some((target, starting));
                        return None;
                    }
                    Err(problem) => (target, Err(problem)),
                }
            }
        };
        self.players.push(Player {
            target,
            machine,
            sound: Vec::new(),
        });
        None
    }
}

/// A machine whose program does not listen yet.
struct Starting {
    machine: Box<dyn Machine>,
    frames: u32,
}

/// What a frame has made of a [`Starting`].
enum Began {
    Starts(Starting),
    Listens(Box<dyn Machine>),
}

impl Starting {
    fn new(script: &Script, target: Target) -> Result<Starting, String> {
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
            rate: Default::default(),
            pack_pictures: false,
        };
        let program = rivet_compiler::compile(&sources, &script.recordings, &options);
        let program = program.map_err(|problems| {
            problems
                .first()
                .map_or(String::new(), |p| p.message.clone())
        })?;
        let game = Game::build(&program).map_err(|problem| problem.to_string())?;
        let machine = game.machine().map_err(|error| error.to_string())?;
        Ok(Starting { machine, frames: 0 })
    }

    /// Runs a frame.
    fn step(mut self) -> Result<Began, String> {
        if self.frames == PATIENCE {
            return Err("the program did not start".into());
        }
        self.frames += 1;
        let stepped = self.machine.step([Pad(0); 2]);
        stepped.map_err(|error| error.to_string())?;
        if listens(self.machine.picture()) {
            self.machine.take_audio(&mut Vec::new());
            return Ok(Began::Listens(self.machine));
        }
        Ok(Began::Starts(self))
    }
}

/// A machine whose program waits for Start.
#[cfg(not(target_arch = "wasm32"))]
fn listening(script: &Script, target: Target) -> Result<Box<dyn Machine>, String> {
    let mut starting = Starting::new(script, target)?;
    loop {
        match starting.step()? {
            Began::Starts(on) => starting = on,
            Began::Listens(machine) => return Ok(machine),
        }
    }
}

/// Whether the backdrop is green. The machines have different shades of it.
fn listens(picture: &[u8]) -> bool {
    matches!(picture, [0..=60, 200..=255, 0..=60, ..])
}
