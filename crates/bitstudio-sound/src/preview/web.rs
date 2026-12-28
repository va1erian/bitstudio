//! A web worker that plays.

use super::{Ask, Builder, Command, News, Player, Shared, lock, tell};
use bitstudio_page::{Heard, Role, Worker, say, wire};
use rivet_project::Target;
use std::rc::Rc;
use std::sync::mpsc::{self, Sender};
use std::time::Duration;

/// What a page calls the worker.
pub const ROLE: &str = "sound";

/// What the window has of the worker.
pub(super) struct Link(Option<Worker>);

impl Link {
    pub fn start(heard: Target, shared: Shared, notify: Box<dyn Fn() + Send>) -> Link {
        let worker = Worker::start(ROLE, move |heard| {
            let news = match heard {
                Heard::Said(bytes) => wire::decode::<News>(&bytes),
                Heard::Died(why) => Err(why),
            };
            let news = news.unwrap_or_else(|why| broken(&shared, why));
            tell(&shared, news, &*notify);
        });
        let link = Link(Some(worker));
        link.send(Ask::Hear(heard));
        link
    }

    pub fn send(&self, ask: Ask) {
        if let Some(worker) = &self.0 {
            worker.send(&ask);
        }
    }
}

impl Drop for Link {
    fn drop(&mut self) {
        // It fades out first.
        if let Some(worker) = self.0.take() {
            worker.finish();
        }
    }
}

/// The news that nothing plays any more because of `why`.
fn broken(shared: &Shared, why: String) -> News {
    let before = lock(shared).0.clone();
    News {
        run: before.run,
        progress: super::Progress::Over,
        problems: vec![(Target::Pc, why)],
        ..News::default()
    }
}

/// The worker's side.
struct Playing {
    /// Nothing once it has ended, which closes its way to the speakers.
    player: Option<Player>,
    commands: Sender<Command>,
}

/// What the worker of [`ROLE`] does.
pub fn role() -> Box<dyn Role> {
    let (commands, inbox) = mpsc::channel();
    let builder = Builder::new(commands.clone());
    let shared = Shared::default();
    let newest = Rc::new(shared.clone());
    let notify = Box::new(move || {
        let news = {
            let mut shared = lock(&newest);
            shared.1 = false;
            shared.0.clone()
        };
        say(&news);
    });
    let player = Player::new(inbox, builder, shared, notify, Target::Pc);
    Box::new(Playing {
        player: Some(player),
        commands,
    })
}

impl Role for Playing {
    fn asked(&mut self, message: &[u8]) -> Result<(), String> {
        let ask = wire::decode::<Ask>(message)?;
        let _ = self.commands.send(Command::Asked(ask));
        Ok(())
    }

    fn turn(&mut self) -> Option<Duration> {
        self.player.as_mut()?.turn()
    }

    fn end(&mut self) {
        if let Some(mut player) = self.player.take() {
            player.obey(Command::Quit);
        }
    }
}
