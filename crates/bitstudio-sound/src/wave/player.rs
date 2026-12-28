//! Giving a recording to the speakers a little at a time, and telling how far it has
//! come.

use rivet_files::time::{Duration, Instant};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, PoisonError};

use rivet_machine::SAMPLE_RATE;
use rivet_machine::audio::Audio;

use super::Clip;
use crate::preview::faded;

/// How much sound waits for the device.
const QUEUE: Duration = Duration::from_millis(60);
/// How often more is given to it.
const STEP: Duration = Duration::from_millis(10);
/// Samples of the device in a [`STEP`].
const CHUNK: usize = SAMPLE_RATE as usize / 100;

/// How far a recording has been heard.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Position {
    /// The sample of the recording that is heard now.
    pub sample: usize,
    /// Whether it is over.
    pub over: bool,
    /// Whether it was to be heard but there is no usable sound device.
    pub no_device: bool,
}

#[derive(Default)]
struct Shared {
    stop: AtomicBool,
    sample: AtomicUsize,
    over: AtomicBool,
    no_device: AtomicBool,
    /// Whether the host was told of news that it has not asked for.
    told: Mutex<bool>,
}

impl Shared {
    fn tell(&self, notify: &dyn Fn()) {
        let mut told = self.told.lock().unwrap_or_else(PoisonError::into_inner);
        if !std::mem::replace(&mut *told, true) {
            notify();
        }
    }
}

/// A recording that is being played. Dropping it ends the sound.
pub struct Playback {
    shared: Arc<Shared>,
}

impl Playback {
    /// Plays `clip` from the sample `from`, through the speakers if `aloud`.
    /// Calls `notify` when [`Playback::position`] has something new, and then
    /// not again until it is asked for.
    pub fn start(
        clip: &Clip,
        from: usize,
        aloud: bool,
        notify: impl Fn() + Send + 'static,
    ) -> Playback {
        let shared = Arc::new(Shared::default());
        shared.sample.store(from, Ordering::Release);
        let (theirs, clip) = (shared.clone(), clip.clone());
        let play = move || {
            let source = Source::new(&clip, from);
            Playing::new(source, aloud, theirs, Box::new(notify))
        };
        // Not waited for: it fades out on its own after it is told to stop.
        go_on(play);
        Playback { shared }
    }

    /// The newest news.
    pub fn position(&self) -> Position {
        let shared = &self.shared;
        *shared.told.lock().unwrap_or_else(PoisonError::into_inner) = false;
        Position {
            sample: shared.sample.load(Ordering::Acquire),
            over: shared.over.load(Ordering::Acquire),
            no_device: shared.no_device.load(Ordering::Acquire),
        }
    }
}

impl Drop for Playback {
    fn drop(&mut self) {
        self.shared.stop.store(true, Ordering::Release);
    }
}

/// Plays on a thread until it is over.
#[cfg(not(target_arch = "wasm32"))]
fn go_on(play: impl FnOnce() -> Playing + Send + 'static) {
    std::thread::spawn(move || {
        let mut playing = play();
        while let Some(wait) = playing.turn() {
            std::thread::sleep(wait);
        }
    });
}

/// Plays in the page itself until it is over: a turn takes no time worth a worker.
#[cfg(target_arch = "wasm32")]
fn go_on(play: impl FnOnce() -> Playing + Send + 'static) {
    use std::cell::RefCell;
    thread_local! {
        /// The newest one, and the one before, which may still fade out.
        static PLAYING: RefCell<[Option<bitstudio_page::Pump>; 2]> = const {
            RefCell::new([None, None])
        };
    }
    let mut playing = play();
    let pump = bitstudio_page::Pump::start(move || playing.turn());
    PLAYING.with_borrow_mut(|all| {
        all.swap(0, 1);
        all[0] = Some(pump);
    });
}

/// A recording at the rate of the device, made as it is needed.
struct Source {
    samples: Vec<f64>,
    /// Samples of the recording for one of the device.
    ratio: f64,
    from: usize,
    /// Samples of the device in what is left of it.
    length: usize,
}

impl Source {
    fn new(clip: &Clip, from: usize) -> Source {
        let samples: Vec<f64> = (clip.0.samples.iter())
            .map(|&s| f64::from(s) / 32768.0)
            .collect();
        let ratio = f64::from(clip.0.rate) / f64::from(SAMPLE_RATE);
        let from = from.min(samples.len());
        let length = ((samples.len() - from) as f64 / ratio).ceil() as usize;
        Source {
            samples,
            ratio,
            from,
            length,
        }
    }

    /// The samples `at..at + count` of the device, fewer at the end.
    fn chunk(&self, at: usize, count: usize) -> Vec<[f32; 2]> {
        let end = (at + count).min(self.length);
        let sample = |i: usize| {
            let place = self.from as f64 + i as f64 * self.ratio;
            let value = rivet_sample::at(&self.samples, place, self.ratio) as f32;
            [value; 2]
        };
        (at..end).map(sample).collect()
    }

    /// The sample of the recording that the device's sample `at` comes from.
    fn place(&self, at: usize) -> usize {
        let place = self.from + (at.min(self.length) as f64 * self.ratio) as usize;
        place.min(self.samples.len())
    }
}

/// A recording on its way to the speakers.
struct Playing {
    source: Source,
    audio: Option<Audio>,
    shared: Arc<Shared>,
    notify: Box<dyn Fn()>,
    start: Instant,
    /// The samples given to the device.
    given: usize,
    stage: Stage,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Stage {
    Plays,
    /// The device still gets through what it was given.
    Ends,
    Stopped,
}

impl Playing {
    fn new(source: Source, aloud: bool, shared: Arc<Shared>, notify: Box<dyn Fn()>) -> Playing {
        let audio = aloud.then(|| Audio::with_queue(QUEUE)).flatten();
        let no_device = aloud && audio.is_none();
        shared.no_device.store(no_device, Ordering::Release);
        Playing {
            source,
            audio,
            shared,
            notify,
            start: Instant::now(),
            given: 0,
            stage: Stage::Plays,
        }
    }

    /// Gives what is due to the device. Says after how long to go on, until it is over.
    fn turn(&mut self) -> Option<Duration> {
        if self.stage == Stage::Plays && self.shared.stop.load(Ordering::Acquire) {
            self.stage = Stage::Stopped;
            return self.fade();
        }
        match self.stage {
            Stage::Plays => {}
            Stage::Stopped => return None,
            Stage::Ends => {
                self.shared.over.store(true, Ordering::Release);
                self.shared.tell(&*self.notify);
                return None;
            }
        }
        let passed = self.start.elapsed();
        self.give(samples(passed) + CHUNK);
        // The device first gets through the silence that the queue starts with.
        let delay = self.audio.as_ref().map_or(Duration::ZERO, |_| QUEUE);
        let heard = samples(passed.saturating_sub(delay));
        let place = self.source.place(heard);
        self.shared.sample.store(place, Ordering::Release);
        if heard >= self.source.length {
            self.stage = Stage::Ends;
            return Some(QUEUE);
        }
        self.shared.tell(&*self.notify);
        Some(STEP)
    }

    fn give(&mut self, due: usize) {
        let Some(audio) = &self.audio else {
            return;
        };
        while self.given < due.min(self.source.length) {
            let mut chunk = self.source.chunk(self.given, CHUNK);
            // From silence: it may begin in the middle of a wave.
            if self.given == 0 {
                chunk = faded(&[], &chunk, 1.0);
            }
            self.given += chunk.len();
            audio.push(&chunk);
        }
    }

    /// Lets what waits be played and fade into silence.
    fn fade(&self) -> Option<Duration> {
        let audio = self.audio.as_ref()?;
        let next = self.source.chunk(self.given, CHUNK);
        audio.push(&faded(&next, &next, 0.0));
        let handed = self.given + next.len();
        Some(until_heard(handed).saturating_sub(self.start.elapsed()))
    }
}

fn samples(time: Duration) -> usize {
    (time.as_secs_f64() * f64::from(SAMPLE_RATE)) as usize
}

/// When, counted from the start, the device is through with the first `handed`
/// samples: they come after the silence that the queue starts with. A [`STEP`]
/// more, as the device takes them in blocks.
fn until_heard(handed: usize) -> Duration {
    Duration::from_secs_f64(handed as f64 / f64::from(SAMPLE_RATE)) + QUEUE + STEP
}

#[cfg(test)]
mod tests {
    use super::*;
    use rivet_sample::Wave;

    fn clip(rate: u32, count: usize) -> Clip {
        let wave = Wave {
            rate,
            samples: vec![16384; count],
            root: None,
            repeat: None,
        };
        Clip::parse(&wave.to_bytes()).unwrap()
    }

    #[test]
    fn the_device_gets_as_long_a_sound_at_its_own_rate() {
        for (rate, count, length) in [(8000, 800, 4800), (96_000, 960, 480), (44_100, 441, 480)] {
            let source = Source::new(&clip(rate, count), 0);
            assert_eq!(source.length, length, "{rate}");
            assert_eq!(source.chunk(0, 1 << 20).len(), length);
            assert_eq!(source.place(length), count);
        }
    }

    #[test]
    fn it_can_begin_in_the_middle_and_past_the_end() {
        let clip = clip(48_000, 100);
        let source = Source::new(&clip, 60);
        assert_eq!((source.length, source.place(0)), (40, 60));
        assert!((source.chunk(20, 1)[0][0] - 0.5).abs() < 0.01);
        assert_eq!(Source::new(&clip, 500).length, 0);
    }

    #[test]
    fn the_stream_outlasts_what_it_was_handed() {
        // What is ahead of the listener when it is stopped after half a second.
        let handed = SAMPLE_RATE as usize / 2 + 2 * CHUNK;
        let left = until_heard(handed) - Duration::from_millis(500);
        assert!(left >= QUEUE + 2 * STEP, "{left:?}");
    }

    #[test]
    fn a_silent_playback_runs_to_its_end() {
        let (sender, news) = std::sync::mpsc::channel();
        let playback = Playback::start(&clip(8000, 400), 0, false, move || {
            let _ = sender.send(());
        });
        loop {
            news.recv_timeout(Duration::from_secs(10)).expect("news");
            let position = playback.position();
            if position.over {
                assert_eq!((position.sample, position.no_device), (400, false));
                break;
            }
        }
    }
}
