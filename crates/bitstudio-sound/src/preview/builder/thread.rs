//! A thread that builds.

use super::super::Command;
use super::{Job, Work};
use std::sync::mpsc::{self, Receiver, Sender, TryRecvError};
use std::thread::JoinHandle;

/// The thread. Dropping it waits until it is done with its job.
pub(in super::super) struct Builder {
    jobs: Option<Sender<Job>>,
    thread: Option<JoinHandle<()>>,
}

impl Builder {
    /// Its results go to `done`.
    pub fn new(done: Sender<Command>) -> Builder {
        let (jobs, inbox) = mpsc::channel();
        let thread = std::thread::spawn(move || {
            let mut waiting = Waiting { inbox, next: None };
            while let Some(job) = waiting.wait() {
                let mut work = Work::new(job);
                while !waiting.stale() && work.step(&done) {}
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

struct Waiting {
    inbox: Receiver<Job>,
    next: Option<Job>,
}

impl Waiting {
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
}
