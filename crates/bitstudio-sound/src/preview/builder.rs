//! Getting programs ready to play, on a thread of its own, so that what is
//! playing goes on.

use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::mpsc::{self, Receiver, Sender, TryRecvError};
use std::thread::JoinHandle;

use rivet_project::Target;

use super::fade::level;
use super::{Command, Machines};
use crate::model::Script;

/// How far ahead of what is playing a program is brought: the frames that pass
/// while it is handed over.
const AHEAD: u32 = 2;
/// The frames to run before looking for a newer job.
const STRETCH: u64 = 30;
/// The frames for which the loudness of a note is measured, without its start.
const MEASURED: std::ops::Range<u32> = 3..40;

/// How loud a note is on each machine, in the order of [`Target::ALL`]: the
/// root mean square of its samples. `None` for a machine that cannot play it.
pub type Levels = [Option<f32>; Target::ALL.len()];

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

/// The thread. Dropping it waits until it is done with its job.
pub(super) struct Builder {
    jobs: Option<Sender<Job>>,
    thread: Option<JoinHandle<()>>,
}

impl Builder {
    /// Its results go to `done`.
    pub fn new(done: Sender<Command>) -> Builder {
        let (jobs, inbox) = mpsc::channel();
        let thread = std::thread::spawn(move || {
            let mut work = Work { inbox, next: None };
            while let Some(job) = work.wait() {
                work.finish(&job, &done);
            }
        });
        Builder {
            jobs: Some(jobs),
            thread: Some(thread),
        }
    }

    /// Does `job` next, instead of any that is not done.
    pub fn start(&self, job: Job) {
        if let Some(jobs) = &self.jobs {
            // The thread only ends when this is dropped.
            let _ = jobs.send(job);
        }
    }
}

impl Drop for Builder {
    fn drop(&mut self) {
        self.jobs = None;
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

struct Work {
    inbox: Receiver<Job>,
    next: Option<Job>,
}

impl Work {
    /// The newest job, or `None` when there will be no more.
    fn wait(&mut self) -> Option<Job> {
        if !self.stale() {
            return self.inbox.recv().ok();
        }
        self.next.take()
    }

    /// Whether there is a newer job, or no need for any.
    fn stale(&mut self) -> bool {
        loop {
            match self.inbox.try_recv() {
                Ok(job) => self.next = Some(job),
                Err(TryRecvError::Empty) => return self.next.is_some(),
                Err(TryRecvError::Disconnected) => return true,
            }
        }
    }

    fn finish(&mut self, job: &Job, done: &Sender<Command>) {
        let mut machines = Machines::ready(&job.script.text);
        loop {
            if self.stale() {
                return;
            }
            let playing = job
                .follow
                .as_ref()
                .map(|f| f.load(Ordering::Acquire) + AHEAD);
            let wanted = playing.unwrap_or(job.to).saturating_sub(job.script.start);
            let missing = u64::from(wanted).saturating_sub(machines.frame());
            if missing == 0 || job.script.keys {
                break;
            }
            machines.skip(missing.min(STRETCH));
        }
        let _ = done.send(Command::Ready(job.run, Box::new(machines)));
        if let Some(key) = job.measure
            && let Some(levels) = self.measured(&job.script, key)
        {
            let _ = done.send(Command::Measured(job.run, levels));
        }
    }

    /// Plays `key` where it is not heard. `None` if something else has to be
    /// done meanwhile.
    fn measured(&mut self, script: &Script, key: u8) -> Option<Levels> {
        let mut machines = Machines::ready(&script.text);
        let mut sounds = [const { Vec::new() }; Target::ALL.len()];
        for frame in 0..MEASURED.end {
            if self.stale() {
                return None;
            }
            machines.step(Some(key));
            for (target, sound) in Target::ALL.into_iter().zip(&mut sounds) {
                if MEASURED.contains(&frame) {
                    sound.extend_from_slice(machines.sound(target));
                }
            }
        }
        let silent = machines.problems();
        let mut levels = sounds.map(|sound| Some(level(&sound)));
        for (target, found) in Target::ALL.into_iter().zip(&mut levels) {
            if silent.iter().any(|(other, _)| *other == target) {
                *found = None;
            }
        }
        Some(levels)
    }
}
