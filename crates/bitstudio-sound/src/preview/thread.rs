//! A thread that plays.

use super::{Ask, Builder, Command, Player, Shared};
use rivet_project::Target;
use std::sync::mpsc::{self, Sender};
use std::thread::JoinHandle;

/// What the window has of the thread. Dropping it waits for the end of the sound.
pub(super) struct Link {
    commands: Sender<Command>,
    thread: Option<JoinHandle<()>>,
}

impl Link {
    pub fn start(heard: Target, shared: Shared, notify: Box<dyn Fn() + Send>) -> Link {
        let (commands, inbox) = mpsc::channel();
        let done = commands.clone();
        let thread = std::thread::spawn(move || {
            let builder = Builder::new(done);
            Player::new(inbox, builder, shared, notify, heard).run();
        });
        Link {
            commands,
            thread: Some(thread),
        }
    }

    pub fn send(&self, ask: Ask) {
        // The thread only ends early if `notify` panics.
        let _ = self.commands.send(Command::Asked(ask));
    }
}

impl Drop for Link {
    fn drop(&mut self) {
        let _ = self.commands.send(Command::Quit);
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}
