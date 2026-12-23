//! The sound device.

use super::queue::Queue;
use super::resample::{Resampler, TARGET};
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{FromSample, SampleFormat, SizedSample};
use std::sync::Arc;

/// An open output stream and the queue that feeds it.
pub(super) struct Audio {
    queue: Arc<Queue>,
    /// Sound stops when this is dropped.
    _stream: cpal::Stream,
}

impl Audio {
    /// Opens the default device, or `None` when there is no usable one.
    pub(super) fn open() -> Option<Audio> {
        let device = cpal::default_host().default_output_device()?;
        let config = device.default_output_config().ok()?;
        let queue = Arc::new(Queue::new(TARGET * 4));
        queue.push(&[[0.0; 2]; TARGET]);
        let resampler = Resampler::new(queue.clone(), config.sample_rate());
        let stream = match config.sample_format() {
            SampleFormat::F32 => stream::<f32>(&device, config.config(), resampler),
            SampleFormat::I16 => stream::<i16>(&device, config.config(), resampler),
            SampleFormat::I32 => stream::<i32>(&device, config.config(), resampler),
            SampleFormat::U16 => stream::<u16>(&device, config.config(), resampler),
            _ => None,
        }?;
        stream.play().ok()?;
        Some(Audio {
            queue,
            _stream: stream,
        })
    }

    /// Queues samples for playing; never waits.
    pub(super) fn push(&self, samples: &[[f32; 2]]) {
        self.queue.push(samples);
    }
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
