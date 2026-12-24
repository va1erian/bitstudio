//! The sound device.

mod queue;
mod resample;

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{FromSample, SampleFormat, SizedSample};
use queue::Queue;
use resample::Resampler;
use std::sync::Arc;
use std::time::Duration;

use crate::SAMPLE_RATE;

/// How much sound waits in the queue of a game.
const USUAL: Duration = Duration::from_millis(50);
/// The most that can be asked to wait.
const LONGEST: Duration = Duration::from_millis(200);

/// An open output stream and the queue that feeds it.
pub struct Audio {
    queue: Arc<Queue>,
    /// Sound stops when this is dropped.
    _stream: cpal::Stream,
}

impl Audio {
    /// Opens the default device, or `None` when there is no usable one.
    pub fn open() -> Option<Audio> {
        Audio::with_queue(USUAL)
    }

    /// The same, with so much sound waiting to be played. Less is heard sooner,
    /// but the queue runs dry when it is not longer than what the device takes at
    /// a time; [`Audio::missing`] tells.
    pub fn with_queue(length: Duration) -> Option<Audio> {
        let device = cpal::default_host().default_output_device()?;
        let config = device.default_output_config().ok()?;
        // Room for frames that arrive late and then all at once.
        let queue = Arc::new(Queue::new(samples(LONGEST) * 2, samples(length)));
        let resampler = Resampler::new(queue.clone(), config.sample_rate());
        let stream = match config.sample_format() {
            SampleFormat::F32 => stream::<f32>(&device, config.config(), resampler),
            SampleFormat::I16 => stream::<i16>(&device, config.config(), resampler),
            SampleFormat::I32 => stream::<i32>(&device, config.config(), resampler),
            SampleFormat::U16 => stream::<u16>(&device, config.config(), resampler),
            _ => None,
        }?;
        stream.play().ok()?;
        let audio = Audio {
            queue,
            _stream: stream,
        };
        audio.fill();
        Some(audio)
    }

    /// Lets so much sound wait from now on.
    pub fn set_queue(&self, length: Duration) {
        self.queue.set_target(samples(length));
        self.fill();
    }

    /// Adds the silence that is missing for the queue to be as long as it should,
    /// as after a pause.
    pub fn fill(&self) {
        let missing = self.queue.target().saturating_sub(self.queue.len());
        self.queue.push(&vec![[0.0; 2]; missing]);
    }

    /// The samples that the device wanted while the queue was empty.
    pub fn missing(&self) -> usize {
        self.queue.missing()
    }

    /// Queues samples for playing; never waits.
    pub fn push(&self, samples: &[[f32; 2]]) {
        self.queue.push(samples);
    }
}

fn samples(length: Duration) -> usize {
    (length.min(LONGEST).as_secs_f64() * f64::from(SAMPLE_RATE)) as usize
}

fn stream<T: SizedSample + FromSample<f32>>(
    device: &cpal::Device,
    config: cpal::StreamConfig,
    mut resampler: Resampler,
) -> Option<cpal::Stream> {
    let channels = usize::from(config.channels).max(1);
    let fill = move |data: &mut [T], _: &cpal::OutputCallbackInfo| {
        for frame in data.chunks_mut(channels) {
            let [left, right] = resampler.next_sample();
            if let [mono] = frame {
                *mono = T::from_sample((left + right) / 2.0);
                continue;
            }
            for (channel, out) in frame.iter_mut().enumerate() {
                let value = [left, right].get(channel).copied().unwrap_or(0.0);
                *out = T::from_sample(value);
            }
        }
    };
    let report = |error: cpal::Error| eprintln!("audio: {error}");
    device.build_output_stream(config, fill, report, None).ok()
}
