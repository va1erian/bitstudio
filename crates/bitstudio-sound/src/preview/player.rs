//! What plays, sixty times a second.

use rivet_files::time::{Duration, Instant};
use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::mpsc::Receiver;

use rivet_machine::audio::Audio;
use rivet_machine::pace::Pacer;
use rivet_project::Target;

use super::builder::{Builder, Job, Levels};
use super::fade::{faded, level};
use super::keys::Keys;
use super::{Ask, Command, Machines, News, Progress, Request, Shared, lock, tell};

/// The frames an effect may go on sounding after its last step.
const TAIL: u32 = 60;

/// Longer than sound waits in the queue of the speakers. Closing them earlier
/// would cut off the end, which is heard as a click.
const DRAIN: Duration = Duration::from_millis(100);

/// How much sound waits in the queue: enough for any computer while a piece
/// plays, and as little as devices usually allow while keys are played.
const STEADY: Duration = Duration::from_millis(50);
const QUICK: Duration = Duration::from_millis(30);
/// The missing samples after which the queue is made longer.
const PATIENCE: usize = 48;

/// Something that plays.
struct Playing {
    request: Request,
    machines: Machines,
    /// The frame of the piece, for the builder to follow.
    clock: Arc<AtomicU32>,
    pacer: Pacer,
    /// Why the program that was to take over cannot.
    refused: Vec<(Target, String)>,
}

impl Playing {
    fn frame(&self) -> u32 {
        self.request.script.start + self.machines.frame() as u32
    }

    fn over(&self) -> bool {
        let end = self.request.script.end.map(|end| end + TAIL);
        end.is_some_and(|end| self.frame() >= end)
    }
}

pub(super) struct Player {
    pub inbox: Receiver<Command>,
    pub builder: Builder,
    pub shared: Shared,
    pub notify: Box<dyn Fn()>,
    pub heard: Target,
    playing: Option<Playing>,
    /// What the builder works on.
    wanted: Option<Request>,
    /// What takes over once `playing` has come as far.
    next: Option<(Request, Machines)>,
    /// What was heard until now, if that has just changed.
    before: Option<Vec<[f32; 2]>>,
    keys: Keys,
    /// Opening it takes about 10 ms. It is closed after each preview, so that
    /// the next goes to the device that is the default by then.
    audio: Option<Audio>,
    queue: Duration,
    missing: usize,
    closing: Option<Instant>,
    /// When the next frame is due.
    #[cfg(target_arch = "wasm32")]
    due: Instant,
}

impl Player {
    pub fn new(
        inbox: Receiver<Command>,
        builder: Builder,
        shared: Shared,
        notify: Box<dyn Fn()>,
        heard: Target,
    ) -> Player {
        Player {
            inbox,
            builder,
            shared,
            notify,
            heard,
            playing: None,
            wanted: None,
            next: None,
            before: None,
            keys: Keys::new(0),
            audio: None,
            queue: QUICK,
            missing: 0,
            closing: None,
            #[cfg(target_arch = "wasm32")]
            due: Instant::now(),
        }
    }

    /// Plays until it is told to quit.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn run(mut self) {
        loop {
            match self.command() {
                Some(Command::Quit) => break,
                Some(command) => self.obey(command),
                None => std::thread::sleep(self.frame()),
            }
        }
        self.obey(Command::Quit);
        if self.audio.is_some() {
            std::thread::sleep(DRAIN);
        }
    }

    /// The next command, or `None` when it is time for a frame. Without senders
    /// it would be time to quit, but the builder has one.
    #[cfg(not(target_arch = "wasm32"))]
    fn command(&mut self) -> Option<Command> {
        if self.playing.is_some() {
            return self.inbox.try_recv().ok();
        }
        if let Some(closing) = self.closing {
            let left = closing.saturating_duration_since(Instant::now());
            if let Ok(command) = self.inbox.recv_timeout(left) {
                return Some(command);
            }
            (self.audio, self.closing) = (None, None);
        }
        Some(self.inbox.recv().unwrap_or(Command::Quit))
    }

    /// Does what is due and then builds for a while. Says after how long to go on, if
    /// there is more to do before the next command.
    #[cfg(target_arch = "wasm32")]
    pub fn turn(&mut self) -> Option<Duration> {
        /// For how long to build when nothing plays: a command waits as long.
        const SLICE: Duration = Duration::from_millis(12);
        self.obey_all();
        let now = Instant::now();
        if self.playing.is_some() && self.due <= now {
            self.due = now + self.frame();
        }
        if self.closing.is_some_and(|closing| closing <= now) {
            (self.audio, self.closing) = (None, None);
        }
        let until = self.playing.as_ref().map_or(now + SLICE, |_| self.due);
        let busy = self.builder.work(until);
        // What was built by now is to be played.
        self.obey_all();
        let left = |at: Instant| at.saturating_duration_since(Instant::now());
        match () {
            () if self.playing.is_some() => Some(left(self.due)),
            () if busy => Some(Duration::ZERO),
            () => self.closing.map(left),
        }
    }

    #[cfg(target_arch = "wasm32")]
    fn obey_all(&mut self) {
        while let Ok(command) = self.inbox.try_recv() {
            self.obey(command);
        }
    }

    pub fn obey(&mut self, command: Command) {
        match command {
            Command::Asked(ask) => self.asked(ask),
            Command::Ready(run, machines) => self.ready(run, *machines),
            Command::Measured(run, levels) => self.measured(run, levels),
            Command::Quit => self.halt(),
        }
    }

    fn asked(&mut self, ask: Ask) {
        match ask {
            Ask::Play(request) => {
                self.halt();
                self.keys = Keys::new(request.key);
                self.tell(&request, Progress::Preparing, Vec::new());
                self.build(request, None);
            }
            Ask::Change(request) => self.change(request),
            Ask::Key(key) => self.keys.press(key),
            Ask::Hear(target) => {
                if let Some(playing) = &self.playing {
                    self.before = Some(playing.machines.sound(self.heard).to_vec());
                }
                self.heard = target;
            }
            Ask::Stop => {
                self.wanted = None;
                self.halt();
            }
        }
    }

    fn build(&mut self, request: Request, follow: Option<Arc<AtomicU32>>) {
        self.builder.start(Job {
            run: request.run,
            script: request.script.clone(),
            to: request.from,
            follow,
            measure: request.script.keys.then_some(request.key),
        });
        self.wanted = Some(request);
    }

    fn change(&mut self, request: Request) {
        let clock = self.playing.as_ref().map(|playing| playing.clock.clone());
        if clock.is_none() && self.wanted.is_none() {
            // It has ended meanwhile.
            self.asked(Ask::Play(request));
            self.keys.changed();
            return;
        }
        self.next = None;
        self.build(request, clock);
    }

    fn ready(&mut self, run: u64, machines: Machines) {
        let Some(request) = self.wanted.take_if(|wanted| wanted.run == run) else {
            return;
        };
        let problems = machines.problems();
        if machines.silent() {
            match &mut self.playing {
                // It plays on, and says why it is not what was asked for.
                Some(playing) => (playing.request.run, playing.refused) = (run, problems),
                None => self.tell(&request, Progress::Over, problems),
            }
            return;
        }
        if self.playing.is_some() {
            self.next = Some((request, machines));
            return;
        }
        self.open(&request);
        self.begin(request, machines);
    }

    fn open(&mut self, request: &Request) {
        self.queue = if request.script.keys { QUICK } else { STEADY };
        self.closing = None;
        if !request.aloud {
            self.audio = None;
        } else if let Some(audio) = &self.audio {
            audio.set_queue(self.queue);
        } else {
            self.audio = Audio::with_queue(self.queue);
        }
        self.missing = self.audio.as_ref().map_or(0, Audio::missing);
    }

    fn begin(&mut self, request: Request, machines: Machines) {
        #[cfg(target_arch = "wasm32")]
        {
            self.due = Instant::now();
        }
        let clock = Arc::new(AtomicU32::new(0));
        self.playing = Some(Playing {
            request,
            machines,
            clock,
            pacer: Pacer::new(Instant::now()),
            refused: Vec::new(),
        });
        // From silence, as it may begin in the middle of a note.
        self.before.get_or_insert_default();
    }

    /// Plays a frame, and says after how long the next one is due.
    fn frame(&mut self) -> Duration {
        self.take_over();
        let Some(playing) = &mut self.playing else {
            return Duration::ZERO;
        };
        let keys = playing.request.script.keys;
        let key = if keys { self.keys.next() } else { None };
        playing.machines.step(key);
        playing.clock.store(playing.frame(), Ordering::Release);
        self.sound(1.0);
        self.lengthen();
        let Some(playing) = &self.playing else {
            return Duration::ZERO;
        };
        let mut problems = playing.machines.problems();
        let silent = playing.machines.silent();
        let idle = keys && self.keys.idle();
        if silent || playing.over() || idle && self.next.is_none() && self.wanted.is_none() {
            self.tell(&playing.request, Progress::Over, problems);
            self.halt();
            return Duration::ZERO;
        }
        problems.extend_from_slice(&playing.refused);
        let progress = Progress::Playing(playing.frame());
        self.tell(&playing.request, progress, problems);
        let playing = self.playing.as_mut();
        playing.map_or(Duration::ZERO, |playing| playing.pacer.wait(Instant::now()))
    }

    /// Lets the changed program take over if it has come exactly as far.
    fn take_over(&mut self) {
        let (Some((request, mut machines)), Some(playing)) = (self.next.take(), &mut self.playing)
        else {
            return;
        };
        let start = request.script.start;
        let frame = start + machines.frame() as u32;
        if !request.script.keys {
            if frame > playing.frame() {
                self.next = Some((request, machines));
                return;
            }
            machines.skip(u64::from(playing.frame() - frame));
        }
        let key = self.keys.next();
        // The old one goes on for the frame in which it fades out.
        playing.machines.step(key);
        self.before = Some(playing.machines.sound(self.heard).to_vec());
        self.keys.changed();
        playing.request = request;
        playing.machines = machines;
        playing.refused.clear();
    }

    /// Queues the last frame. `volume` is how loud its end is.
    fn sound(&mut self, volume: f32) {
        let before = self.before.take();
        let (Some(playing), Some(audio)) = (&self.playing, &self.audio) else {
            return;
        };
        let to = playing.machines.sound(self.heard);
        let from = before.as_deref().unwrap_or(to);
        audio.push(&faded(from, to, volume));
    }

    /// Lets more sound wait if the queue has run dry: the device takes more at a
    /// time than usual, or the computer is slow.
    fn lengthen(&mut self) {
        let Some(audio) = &self.audio else {
            return;
        };
        let missing = audio.missing();
        if missing > self.missing + PATIENCE && self.queue < STEADY {
            self.queue = STEADY;
            audio.set_queue(STEADY);
        }
        if self.queue == STEADY {
            self.missing = missing;
        }
    }

    /// Fades out what is playing.
    fn halt(&mut self) {
        self.next = None;
        if let Some(playing) = &mut self.playing {
            playing.machines.step(None);
            self.sound(0.0);
        }
        self.playing = None;
        self.before = None;
        if self.audio.is_some() {
            self.closing = Some(Instant::now() + DRAIN);
        }
    }

    fn measured(&mut self, run: u64, levels: Levels) {
        let mut news = lock(&self.shared).0.clone();
        if news.run == run {
            news.balance = Some(levels);
            tell(&self.shared, news, &*self.notify);
        }
    }

    fn tell(&self, request: &Request, progress: Progress, problems: Vec<(Target, String)>) {
        let sounds = self.playing.as_ref().map(|playing| &playing.machines);
        let sound = |target| sounds.map_or(&[][..], |machines| machines.sound(target));
        let targets = request.script.project.targets().iter();
        let mono = |[left, right]: &[f32; 2]| (left + right) / 2.0;
        let balance = lock(&self.shared).0.balance.clone();
        let news = News {
            run: request.run,
            progress,
            problems,
            no_device: request.aloud && progress != Progress::Preparing && self.audio.is_none(),
            levels: targets.map(|target| level(sound(*target))).collect(),
            wave: sound(self.heard).iter().map(mono).collect(),
            balance: balance.filter(|_| progress != Progress::Preparing),
        };
        tell(&self.shared, news, &*self.notify);
    }
}
