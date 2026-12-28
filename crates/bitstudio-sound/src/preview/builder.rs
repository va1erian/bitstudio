//! Getting programs ready to play beside what is playing, which goes on.

use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};

#[cfg(target_arch = "wasm32")]
mod slices;
#[cfg(not(target_arch = "wasm32"))]
mod thread;

#[cfg(target_arch = "wasm32")]
pub(super) use slices::Builder;
#[cfg(not(target_arch = "wasm32"))]
pub(super) use thread::Builder;

use std::sync::mpsc::Sender;

use super::fade::level;
use super::machines::Readying;
use super::{Command, Machines};
use crate::model::Script;

/// How far ahead of what is playing a program is brought: the frames that pass
/// while it is handed over.
const AHEAD: u32 = 2;
/// The frames to run before looking for a newer job, or at what is playing.
const STRETCH: u64 = if cfg!(target_arch = "wasm32") { 1 } else { 30 };
/// The frames for which the loudness of a note is measured, without its start.
const MEASURED: std::ops::Range<u32> = 3..40;

/// How loud a note is on each machine of a kind of project, in the order in which tools list
/// them: the root mean square of its samples. `None` for a machine that cannot play it.
pub type Levels = Vec<Option<f32>>;

/// A program to get ready.
pub(super) struct Job {
    pub run: u64,
    pub script: Script,
    /// The frame of the piece to bring it to.
    pub to: u32,
    /// The frame that is playing, if it is to take over from that.
    pub follow: Option<Arc<AtomicU32>>,
    /// The key whose loudness is to be measured when there is nothing else to
    /// do.
    pub measure: Option<u8>,
}

impl Job {
    /// The frames that `machines` still has to come on before they are handed over.
    fn missing(&self, machines: &Machines) -> u64 {
        if self.script.keys {
            return 0;
        }
        let playing = self.follow.as_ref();
        let playing = playing.map(|frame| frame.load(Ordering::Acquire) + AHEAD);
        let wanted = playing.unwrap_or(self.to).saturating_sub(self.script.start);
        u64::from(wanted).saturating_sub(machines.frame())
    }
}

/// A job that is being done, in steps.
struct Work {
    job: Job,
    /// Nothing once it is done.
    stage: Option<Stage>,
    /// Whether the program was handed over, so that it is now only measured.
    handed: bool,
}

enum Stage {
    Ready(Readying),
    /// To the frame at which it is to be heard.
    Bring(Machines),
    Measure(Measuring),
}

impl Work {
    fn new(job: Job) -> Work {
        Work {
            stage: Some(Stage::Ready(Readying::new(&job.script))),
            job,
            handed: false,
        }
    }

    /// Does the next bit, and gives to `done` what is ready. Whether there is more.
    fn step(&mut self, done: &Sender<Command>) -> bool {
        self.stage = self.stage.take().and_then(|stage| self.after(stage, done));
        self.stage.is_some()
    }

    fn after(&mut self, stage: Stage, done: &Sender<Command>) -> Option<Stage> {
        let script = &self.job.script;
        match stage {
            Stage::Ready(mut readying) => Some(match (readying.go_on(script), self.job.measure) {
                (None, _) => Stage::Ready(readying),
                (Some(machines), Some(key)) if self.handed => {
                    Stage::Measure(Measuring::new(machines, key))
                }
                (Some(machines), _) => Stage::Bring(machines),
            }),
            Stage::Bring(mut machines) => {
                let missing = self.job.missing(&machines);
                if missing > 0 {
                    machines.skip(missing.min(STRETCH));
                    return Some(Stage::Bring(machines));
                }
                let _ = done.send(Command::Ready(self.job.run, Box::new(machines)));
                self.handed = true;
                let again = Stage::Ready(Readying::new(script));
                self.job.measure.map(|_| again)
            }
            Stage::Measure(mut measuring) => {
                if measuring.step() {
                    return Some(Stage::Measure(measuring));
                }
                let _ = done.send(Command::Measured(self.job.run, measuring.levels()));
                None
            }
        }
    }
}

/// Playing a key where it is not heard.
struct Measuring {
    machines: Machines,
    key: u8,
    frame: u32,
    /// What each machine played.
    sounds: Vec<Vec<[f32; 2]>>,
}

impl Measuring {
    fn new(machines: Machines, key: u8) -> Measuring {
        Measuring {
            sounds: vec![Vec::new(); machines.targets().len()],
            machines,
            key,
            frame: 0,
        }
    }

    /// Plays a frame. Whether there are more to come.
    fn step(&mut self) -> bool {
        self.machines.step(Some(self.key));
        if MEASURED.contains(&self.frame) {
            for (&target, sound) in self.machines.targets().iter().zip(&mut self.sounds) {
                sound.extend_from_slice(self.machines.sound(target));
            }
        }
        self.frame += 1;
        self.frame < MEASURED.end
    }

    fn levels(&self) -> Levels {
        let silent = self.machines.problems();
        let heard = self.machines.targets().iter().zip(&self.sounds);
        let heard = heard.map(|(target, sound)| {
            let plays = silent.iter().all(|(other, _)| other != target);
            plays.then(|| level(sound))
        });
        heard.collect()
    }
}
